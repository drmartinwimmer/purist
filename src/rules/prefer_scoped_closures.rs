//! # Rule: purist::prefer_scoped_closures
//!
//! ## What This Rule Does
//! Forbids manual paired lifecycle calls (such as `.push(...)` followed later by `.pop()`, or `.enter()`
//! followed by `.exit()`) within the same lexical block or function.
//!
//! ## Why This Rule Exists
//! Manual state cleanup pairs are vulnerable to state leakage when an intermediate operation returns
//! early via `?`, `return`, or panics. Using scoped closures (`with_*(..., |v| ...)`) or RAII guards
//! guarantees that the active scope or state is cleanly and deterministically restored upon exiting
//! the scope.
//!
//! Test code (`#[test]`, `#[cfg(test)]`) is exempt to allow unit testing of state collection primitives.
//!
//! ## Non-Compliant Example
//! ```rust,ignore
//! self.scope.push(item);
//! self.process_item(item)?; // If this returns early, scope is never popped!
//! self.scope.pop();
//! ```
//!
//! ## Compliant Example
//! ```rust,ignore
//! self.with_scope(item, |this| {
//!     this.process_item(item)
//! })?;
//! ```

use super::common::{TestScope, WithTestScope, has_suppression_attribute};
use crate::diagnostics::Span;
use crate::engine::LintContext;
use crate::scopes::{SuppressionScope, WithSuppressionScope};
use quote::ToTokens;
use std::collections::HashMap;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Block, Expr, ExprMethodCall, ImplItemFn, ItemFn, Stmt, UnOp};

/// Rule enforcing scoped closures over manual paired lifecycle calls.
pub(crate) struct PreferScopedClosuresRule;

impl PreferScopedClosuresRule {
    pub(crate) fn check_file(
        &self,
        ctx: &LintContext<'_>,
        file: &syn::File,
    ) -> Vec<PreferScopedClosuresDiagnostic> {
        let mut visitor = LifecycleVisitor {
            ctx,
            diagnostics: Vec::new(),
            test_scope: TestScope::new(ctx.is_test_file()),
            suppression_scope: SuppressionScope::new(),
        };

        visitor.visit_file(file);
        visitor.diagnostics
    }
}

/// Visitor that inspects function blocks for manual push/pop lifecycle pairs.
#[derive(WithTestScope, WithSuppressionScope)]
struct LifecycleVisitor<'a> {
    ctx: &'a LintContext<'a>,
    diagnostics: Vec<PreferScopedClosuresDiagnostic>,
    test_scope: TestScope,
    suppression_scope: SuppressionScope,
}

impl<'ast> Visit<'ast> for LifecycleVisitor<'_> {
    fn visit_item_mod(&mut self, item_mod: &'ast syn::ItemMod) {
        let suppressed = has_suppression_attribute(&item_mod.attrs, "prefer_scoped_closures");
        self.with_test_mod(&item_mod.attrs, |this| {
            this.with_suppression(suppressed, |this| {
                visit::visit_item_mod(this, item_mod);
            });
        });
    }

    fn visit_item_fn(&mut self, item_fn: &'ast ItemFn) {
        let suppressed = has_suppression_attribute(&item_fn.attrs, "prefer_scoped_closures");
        self.with_test_fn(&item_fn.attrs, |this| {
            this.with_suppression(suppressed, |this| {
                visit::visit_item_fn(this, item_fn);
            });
        });
    }

    fn visit_impl_item_fn(&mut self, impl_fn: &'ast ImplItemFn) {
        let suppressed = has_suppression_attribute(&impl_fn.attrs, "prefer_scoped_closures");
        self.with_test_fn(&impl_fn.attrs, |this| {
            this.with_suppression(suppressed, |this| {
                visit::visit_impl_item_fn(this, impl_fn);
            });
        });
    }

    fn visit_block(&mut self, block: &'ast Block) {
        if !self.test_scope.is_in_test() && !self.suppression_scope.is_suppressed() {
            self.inspect_block(block);
        }
        visit::visit_block(self, block);
    }
}

impl LifecycleVisitor<'_> {
    fn inspect_block(&mut self, block: &Block) {
        let mut active_pushes: HashMap<String, (&ExprMethodCall, String)> = HashMap::new();

        for stmt in &block.stmts {
            let Stmt::Expr(expr, _) = stmt else {
                continue;
            };

            match expr {
                Expr::MethodCall(call) => {
                    if has_suppression_attribute(&call.attrs, "prefer_scoped_closures") {
                        continue;
                    }
                    let method_name = call.method.to_string();
                    let receiver_key = call.receiver.to_token_stream().to_string();

                    if is_enter_lifecycle_method(&method_name) {
                        active_pushes.insert(receiver_key, (call, method_name));
                    } else if is_exit_lifecycle_method(&method_name)
                        && active_pushes
                            .get(&receiver_key)
                            .is_some_and(|(_, enter_name)| {
                                is_matching_lifecycle_pair(enter_name, &method_name)
                            })
                        && let Some((enter_call, enter_name)) = active_pushes.remove(&receiver_key)
                    {
                        let span = self.ctx.to_span(enter_call.span());
                        self.diagnostics.push(PreferScopedClosuresDiagnostic {
                            enter_name,
                            exit_name: method_name,
                            receiver_key,
                            span,
                        });
                    }
                }
                Expr::If(expr_if)
                    if expr_if.else_branch.is_none()
                        && !has_suppression_attribute(&expr_if.attrs, "prefer_scoped_closures")
                        && block_diverges(&expr_if.then_branch) =>
                {
                    if let Some(call) = extract_guard_method_call(&expr_if.cond) {
                        let method_name = call.method.to_string();
                        if is_enter_lifecycle_method(&method_name) {
                            let receiver_key = call.receiver.to_token_stream().to_string();
                            active_pushes.insert(receiver_key, (call, method_name));
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// Extracts a method call from an `if` guard condition such as `!receiver.insert(...)` or `receiver.enter(...)`.
fn extract_guard_method_call(expr: &Expr) -> Option<&ExprMethodCall> {
    match expr {
        Expr::MethodCall(call) => Some(call),
        Expr::Unary(unary) if matches!(unary.op, UnOp::Not(_)) => {
            extract_guard_method_call(&unary.expr)
        }
        Expr::Paren(paren) => extract_guard_method_call(&paren.expr),
        Expr::Group(group) => extract_guard_method_call(&group.expr),
        _ => None,
    }
}

/// Returns true if a block diverges unconditionally via `return`, `continue`, or `break`.
fn block_diverges(block: &Block) -> bool {
    block.stmts.iter().any(|stmt| {
        matches!(
            stmt,
            Stmt::Expr(Expr::Return(_) | Expr::Continue(_) | Expr::Break(_), _)
        )
    })
}

/// Returns true if a method name represents entering a lifecycle state.
fn is_enter_lifecycle_method(name: &str) -> bool {
    name == "push"
        || name == "enter"
        || name == "acquire"
        || name == "insert"
        || name.starts_with("push_")
        || name.starts_with("enter_")
}

/// Returns true if a method name represents exiting a lifecycle state.
fn is_exit_lifecycle_method(name: &str) -> bool {
    name == "pop"
        || name == "exit"
        || name == "release"
        || name == "remove"
        || name.starts_with("pop_")
        || name.starts_with("exit_")
}

/// Returns true if the enter and exit method names form a matching lifecycle pair.
fn is_matching_lifecycle_pair(enter: &str, exit: &str) -> bool {
    ((enter == "push" || enter.starts_with("push_")) && (exit == "pop" || exit.starts_with("pop_")))
        || ((enter == "enter" || enter.starts_with("enter_"))
            && (exit == "exit" || exit.starts_with("exit_")))
        || (enter == "acquire" && exit == "release")
        || (enter == "insert" && exit == "remove")
}

/// Diagnostic emitted by `purist::prefer_scoped_closures`.
#[purist_derive::rule_diagnostic]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
#[error(
    "Manual paired lifecycle calls ('{enter_name}' / '{exit_name}') on '{receiver_key}'. Use a scoped closure ('with_...') or RAII guard to guarantee state restoration on error or early return."
)]
#[diagnostic(help("Replace manual push/pop with a scoped closure or RAII guard."))]
pub struct PreferScopedClosuresDiagnostic {
    pub enter_name: String,
    pub exit_name: String,
    pub receiver_key: String,
    pub span: Span,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::Severity;
    use googletest::prelude::*;
    use miette::Diagnostic;
    use std::path::Path;

    #[googletest::test]
    fn manual_push_pop_pair_in_block_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn inspect(&mut self, item: syn::Item) {
        self.scope.push(item);
        self.do_something();
        self.scope.pop();
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::prefer_scoped_closures")
        );
        assert_that!(
            diag.severity().unwrap_or(Severity::Warning),
            eq(Severity::Warning)
        );
        assert_that!(
            diag.to_string(),
            contains_substring("Manual paired lifecycle calls ('push' / 'pop') on 'self . scope'")
        );
        Ok(())
    }

    #[googletest::test]
    fn manual_enter_exit_pair_in_block_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn inspect(&mut self) {
        self.depth.enter();
        self.do_work();
        self.depth.exit();
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        Ok(())
    }

    #[googletest::test]
    fn scoped_closure_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn inspect(&mut self) {
        self.with_scope(item, |this| {
            this.do_work();
        });
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn push_pop_in_test_context_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[cfg(test)]
mod tests {
    #[test]
    fn test_stack_push_pop() {
        let mut stack = Vec::new();
        stack.push(42);
        stack.pop();
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn suppressed_push_pop_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    #[expect(purist::prefer_scoped_closures, reason = "Legacy imperative lifecycle requirement")]
    fn inspect(&mut self, item: syn::Item) {
        self.scope.push(item);
        self.do_something();
        self.scope.pop();
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn flag_insert_remove_guard_with_return() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn visit_type(&mut self, struct_name: String) {
        if !self.visited.insert(struct_name.clone()) {
            return;
        }
        self.process(&struct_name);
        self.visited.remove(&struct_name);
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.to_string(),
            contains_substring(
                "Manual paired lifecycle calls ('insert' / 'remove') on 'self . visited'"
            )
        );
        Ok(())
    }

    #[googletest::test]
    fn flag_insert_remove_guard_with_continue_in_loop() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn walk(&mut self, items: &[String]) {
        for name in items {
            if !self.visited.insert(name.clone()) {
                continue;
            }
            self.process(name);
            self.visited.remove(name);
        }
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        Ok(())
    }

    #[googletest::test]
    fn flag_insert_remove_guard_with_break_in_loop() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn walk(&mut self, items: &[String]) {
        for name in items {
            if !self.visited.insert(name.clone()) {
                break;
            }
            self.process(name);
            self.visited.remove(name);
        }
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        Ok(())
    }

    #[googletest::test]
    fn flag_non_negated_enter_guard_with_return() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn visit_node(&mut self) {
        if self.scope.enter() {
            return;
        }
        self.process();
        self.scope.exit();
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        Ok(())
    }

    #[googletest::test]
    fn flag_sequential_insert_remove_pair() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn visit_node(&mut self, key: String) {
        self.active.insert(key.clone());
        self.process(&key);
        self.active.remove(&key);
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        Ok(())
    }

    #[googletest::test]
    fn permit_insert_guard_without_diverging_branch() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn visit_node(&mut self, key: String) {
        if !self.active.insert(key.clone()) {
            self.log_duplicate(&key);
        }
        self.active.remove(&key);
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn permit_mismatched_push_and_remove_calls() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl Queue {
    fn step(&mut self, item: i32) {
        self.items.push(item);
        self.items.remove(0);
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }
}
