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
//! Scoped-closure helper implementations (functions taking a closure parameter whose body between
//! enter and exit only invokes that closure without `?` or diverging control flow) are also permitted.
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

use super::common::{TestScope, WithTestScope, has_suppression_attribute, path_ends_with_ident};
use crate::diagnostics::Span;
use crate::engine::LintContext;
use crate::scopes::guard::run_with_scope;
use crate::scopes::{SuppressionScope, WithSuppressionScope};
use quote::ToTokens;
use std::collections::{HashMap, HashSet};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Block, Expr, ExprCall, ExprMethodCall, FnArg, GenericArgument, GenericParam, Generics,
    ImplItemFn, ItemFn, Pat, PathArguments, Signature, Stmt, TraitItemFn, Type, TypeParamBound,
    UnOp, WherePredicate,
};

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
            closure_params: ClosureParamScope::new(),
        };

        visitor.visit_file(file);
        visitor.diagnostics
    }
}

/// Tracks closure parameter names of enclosing functions via a stack.
#[derive(Default)]
struct ClosureParamScope {
    stack: Vec<HashSet<String>>,
}

impl ClosureParamScope {
    fn new() -> Self {
        Self::default()
    }

    fn is_closure_param(&self, name: &str) -> bool {
        self.stack
            .last()
            .is_some_and(|params| params.contains(name))
    }

    fn push(&mut self, params: HashSet<String>) {
        self.stack.push(params);
    }

    fn pop(&mut self) {
        self.stack.pop();
    }
}

/// Visitor that inspects function blocks for manual push/pop lifecycle pairs.
#[derive(WithTestScope, WithSuppressionScope)]
struct LifecycleVisitor<'a> {
    ctx: &'a LintContext<'a>,
    diagnostics: Vec<PreferScopedClosuresDiagnostic>,
    test_scope: TestScope,
    suppression_scope: SuppressionScope,
    closure_params: ClosureParamScope,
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
                this.with_closure_params(&item_fn.sig, |this| {
                    visit::visit_item_fn(this, item_fn);
                });
            });
        });
    }

    fn visit_impl_item_fn(&mut self, impl_fn: &'ast ImplItemFn) {
        let suppressed = has_suppression_attribute(&impl_fn.attrs, "prefer_scoped_closures");
        self.with_test_fn(&impl_fn.attrs, |this| {
            this.with_suppression(suppressed, |this| {
                this.with_closure_params(&impl_fn.sig, |this| {
                    visit::visit_impl_item_fn(this, impl_fn);
                });
            });
        });
    }

    fn visit_trait_item_fn(&mut self, trait_fn: &'ast TraitItemFn) {
        let suppressed = has_suppression_attribute(&trait_fn.attrs, "prefer_scoped_closures");
        self.with_test_fn(&trait_fn.attrs, |this| {
            this.with_suppression(suppressed, |this| {
                this.with_closure_params(&trait_fn.sig, |this| {
                    visit::visit_trait_item_fn(this, trait_fn);
                });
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

struct ActiveEnter<'a> {
    stmt_idx: usize,
    call: &'a ExprMethodCall,
    method_name: String,
}

impl LifecycleVisitor<'_> {
    fn with_closure_params<R>(&mut self, sig: &Signature, f: impl FnOnce(&mut Self) -> R) -> R {
        let params = extract_closure_param_names(sig);
        run_with_scope(
            self,
            |v| v.closure_params.push(params),
            |v| v.closure_params.pop(),
            f,
        )
    }

    fn inspect_block(&mut self, block: &Block) {
        let mut active_pushes: HashMap<String, ActiveEnter<'_>> = HashMap::new();

        for (stmt_idx, stmt) in block.stmts.iter().enumerate() {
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
                        active_pushes.insert(
                            receiver_key,
                            ActiveEnter {
                                stmt_idx,
                                call,
                                method_name,
                            },
                        );
                    } else if is_exit_lifecycle_method(&method_name)
                        && active_pushes.get(&receiver_key).is_some_and(|enter| {
                            is_matching_lifecycle_pair(&enter.method_name, &method_name)
                        })
                        && let Some(enter) = active_pushes.remove(&receiver_key)
                    {
                        let middle_stmts = block
                            .stmts
                            .get(enter.stmt_idx + 1..stmt_idx)
                            .unwrap_or_default();
                        if self.is_scoped_closure_delegation(middle_stmts) {
                            continue;
                        }
                        let span = self.ctx.to_span(enter.call.span());
                        self.diagnostics.push(PreferScopedClosuresDiagnostic {
                            enter_name: enter.method_name,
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
                            active_pushes.insert(
                                receiver_key,
                                ActiveEnter {
                                    stmt_idx,
                                    call,
                                    method_name,
                                },
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn is_scoped_closure_delegation(&self, stmts: &[Stmt]) -> bool {
        !stmts.is_empty()
            && stmts
                .iter()
                .all(|stmt| self.is_safe_closure_param_call_stmt(stmt))
    }

    fn is_safe_closure_param_call_stmt(&self, stmt: &Stmt) -> bool {
        let expr = match stmt {
            Stmt::Expr(expr, _) => expr,
            Stmt::Local(local) => {
                let Some(init) = &local.init else {
                    return false;
                };
                if init.diverge.is_some() {
                    return false;
                }
                &init.expr
            }
            _ => return false,
        };

        let Some(call) = unwrap_call_expr(expr) else {
            return false;
        };
        let Some(callee_name) = extract_callee_ident(&call.func) else {
            return false;
        };
        self.closure_params.is_closure_param(&callee_name) && !expr_contains_try_or_diverging(expr)
    }
}

/// Extracts parameter names whose types are closures (`impl Fn*`, generic `F: Fn*`, `dyn Fn*`, or `fn`).
fn extract_closure_param_names(sig: &Signature) -> HashSet<String> {
    let fn_generic_params = collect_fn_generic_params(&sig.generics);
    let mut names = HashSet::new();

    for input in &sig.inputs {
        if let FnArg::Typed(pat_type) = input
            && is_closure_type(&pat_type.ty, &fn_generic_params)
            && let Some(name) = extract_pat_ident(&pat_type.pat)
        {
            names.insert(name);
        }
    }

    names
}

/// Collects generic type parameter names bounded by `FnOnce`, `FnMut`, or `Fn` in generics or `where` clauses.
fn collect_fn_generic_params(generics: &Generics) -> HashSet<String> {
    let mut names = HashSet::new();

    for param in &generics.params {
        if let GenericParam::Type(type_param) = param
            && type_param.bounds.iter().any(is_fn_trait_bound)
        {
            names.insert(type_param.ident.to_string());
        }
    }

    if let Some(where_clause) = &generics.where_clause {
        for predicate in &where_clause.predicates {
            if let WherePredicate::Type(pred_type) = predicate
                && pred_type.bounds.iter().any(is_fn_trait_bound)
                && let Type::Path(type_path) = &pred_type.bounded_ty
                && type_path.qself.is_none()
                && let Some(ident) = type_path.path.get_ident()
            {
                names.insert(ident.to_string());
            }
        }
    }

    names
}

/// Returns true if a trait bound refers to `FnOnce`, `FnMut`, or `Fn`.
fn is_fn_trait_bound(bound: &TypeParamBound) -> bool {
    let TypeParamBound::Trait(trait_bound) = bound else {
        return false;
    };
    trait_bound
        .path
        .segments
        .last()
        .is_some_and(|seg| seg.ident == "FnOnce" || seg.ident == "FnMut" || seg.ident == "Fn")
}

/// Returns true if a parameter type represents a callable closure or function pointer.
fn is_closure_type(ty: &Type, fn_generic_params: &HashSet<String>) -> bool {
    match ty {
        Type::ImplTrait(impl_trait) => impl_trait.bounds.iter().any(is_fn_trait_bound),
        Type::TraitObject(trait_obj) => trait_obj.bounds.iter().any(is_fn_trait_bound),
        Type::FnPtr(_) => true,
        Type::Reference(type_ref) => is_closure_type(&type_ref.elem, fn_generic_params),
        Type::Paren(type_paren) => is_closure_type(&type_paren.elem, fn_generic_params),
        Type::Group(type_group) => is_closure_type(&type_group.elem, fn_generic_params),
        Type::Path(type_path) if type_path.qself.is_none() => {
            if type_path
                .path
                .get_ident()
                .is_some_and(|ident| fn_generic_params.contains(&ident.to_string()))
            {
                return true;
            }
            if path_ends_with_ident(&type_path.path, "Box")
                && let Some(seg) = type_path.path.segments.last()
                && let PathArguments::AngleBracketed(args) = &seg.arguments
                && let Some(GenericArgument::Type(inner_ty)) = args.args.first()
            {
                return is_closure_type(inner_ty, fn_generic_params);
            }
            false
        }
        _ => false,
    }
}

/// Extracts the simple identifier bound by a parameter pattern.
fn extract_pat_ident(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(pat_ident) => Some(pat_ident.ident.to_string()),
        Pat::Paren(pat_paren) => extract_pat_ident(&pat_paren.pat),
        Pat::Type(pat_type) => extract_pat_ident(&pat_type.pat),
        _ => None,
    }
}

/// Unwraps parentheses/groups around a direct function call expression.
fn unwrap_call_expr(expr: &Expr) -> Option<&ExprCall> {
    match expr {
        Expr::Call(call) => Some(call),
        Expr::Paren(paren) => unwrap_call_expr(&paren.expr),
        Expr::Group(group) => unwrap_call_expr(&group.expr),
        _ => None,
    }
}

/// Extracts the identifier of a direct callee expression (e.g. `f` in `f(self)`).
fn extract_callee_ident(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(expr_path) if expr_path.qself.is_none() => {
            expr_path.path.get_ident().map(ToString::to_string)
        }
        Expr::Paren(paren) => extract_callee_ident(&paren.expr),
        Expr::Group(group) => extract_callee_ident(&group.expr),
        _ => None,
    }
}

/// Visitor that checks whether an expression contains `?` or diverging control flow.
struct TryOrDivergingDetector {
    found: bool,
}

impl<'ast> Visit<'ast> for TryOrDivergingDetector {
    fn visit_expr_try(&mut self, _: &'ast syn::ExprTry) {
        self.found = true;
    }

    fn visit_expr_return(&mut self, _: &'ast syn::ExprReturn) {
        self.found = true;
    }

    fn visit_expr_break(&mut self, _: &'ast syn::ExprBreak) {
        self.found = true;
    }

    fn visit_expr_continue(&mut self, _: &'ast syn::ExprContinue) {
        self.found = true;
    }

    // Do not descend into nested closures, async blocks, or nested functions, as `?` or
    // diverging control flow inside them does not exit the enclosing block.
    fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {}

    fn visit_expr_async(&mut self, _: &'ast syn::ExprAsync) {}

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}

    fn visit_impl_item_fn(&mut self, _: &'ast ImplItemFn) {}

    fn visit_trait_item_fn(&mut self, _: &'ast TraitItemFn) {}
}

fn expr_contains_try_or_diverging(expr: &Expr) -> bool {
    let mut detector = TryOrDivergingDetector { found: false };
    detector.visit_expr(expr);
    detector.found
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

    #[googletest::test]
    fn permit_guarded_insert_remove_scoped_closure_helper() -> Result<(), Box<dyn std::error::Error>>
    {
        let source = r#"
impl ConfigSectionVisitor {
    fn with_visited(&mut self, name: String, f: impl FnOnce(&mut Self)) {
        if !self.visited.insert(name.clone()) {
            return;
        }
        f(self);
        self.visited.remove(&name);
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
    fn permit_push_pop_scoped_closure_helper_without_with_prefix()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn in_scope<R>(&mut self, item: syn::Item, f: impl FnOnce(&mut Self) -> R) -> R {
        self.scope.push(item);
        let res = f(self);
        self.scope.pop();
        res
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
    fn permit_generic_and_where_bounded_closure_helpers() -> Result<(), Box<dyn std::error::Error>>
    {
        let source = r#"
impl MyVisitor {
    fn inline_generic<F: FnOnce(&mut Self) -> R, R>(&mut self, item: i32, f: F) -> R {
        self.scope.push(item);
        let res = f(self);
        self.scope.pop();
        res
    }

    fn where_generic<F, R>(&mut self, item: i32, mut f: F) -> R
    where
        F: std::ops::FnMut(&mut Self) -> R,
    {
        self.scope.push(item);
        let res = f(self);
        self.scope.pop();
        res
    }

    fn dyn_closure(&mut self, item: i32, f: &mut dyn FnMut(&mut Self)) {
        self.scope.push(item);
        f(self);
        self.scope.pop();
    }

    fn boxed_closure(&mut self, item: i32, f: Box<dyn FnOnce(&mut Self)>) {
        self.scope.push(item);
        f(self);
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
    fn permit_free_fn_and_trait_default_scoped_closure_helpers()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
fn run_in_scope<R>(scope: &mut Vec<i32>, item: i32, f: impl FnOnce(&mut Vec<i32>) -> R) -> R {
    scope.push(item);
    let res = f(scope);
    scope.pop();
    res
}

trait ScopeExt {
    fn scope_mut(&mut self) -> &mut Vec<i32>;

    fn enter_scope<R>(&mut self, item: i32, f: impl FnOnce(&mut Self) -> R) -> R {
        self.scope_mut().push(item);
        let res = f(self);
        self.scope_mut().pop();
        res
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
    fn flag_scoped_closure_helper_with_try_operator() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn with_visited(&mut self, name: String, f: impl FnOnce(&mut Self) -> Result<(), Error>) -> Result<(), Error> {
        if !self.visited.insert(name.clone()) {
            return Ok(());
        }
        f(self)?;
        self.visited.remove(&name);
        Ok(())
    }

    fn with_scope_try_arg(&mut self, item: i32, f: impl FnOnce(&mut Self, i32)) -> Result<(), Error> {
        self.scope.push(item);
        f(self, self.compute()?);
        self.scope.pop();
        Ok(())
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(2));
        Ok(())
    }

    #[googletest::test]
    fn flag_scoped_closure_helper_with_diverging_control_flow()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn with_return(&mut self, item: i32, f: impl FnOnce(&mut Self)) {
        self.scope.push(item);
        return f(self);
        self.scope.pop();
    }

    fn with_let_else(&mut self, item: i32, f: impl FnOnce(&mut Self) -> Option<i32>) -> Option<i32> {
        self.scope.push(item);
        let Some(res) = f(self) else {
            return None;
        };
        self.scope.pop();
        Some(res)
    }

    fn with_break_in_loop(&mut self, items: &[i32], mut f: impl FnMut(&mut Self)) {
        for &item in items {
            self.scope.push(item);
            if item == 0 {
                break;
            }
            f(self);
            self.scope.pop();
        }
    }

    fn with_continue_in_loop(&mut self, items: &[i32], mut f: impl FnMut(&mut Self)) {
        for &item in items {
            self.scope.push(item);
            if item == 0 {
                continue;
            }
            f(self);
            self.scope.pop();
        }
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(4));
        Ok(())
    }

    #[googletest::test]
    fn flag_method_with_unrelated_closure_doing_non_delegating_work()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn filter_visit(&mut self, item: i32, pred: impl Fn(i32) -> bool) {
        self.scope.push(item);
        if pred(item) {
            self.process();
        }
        self.scope.pop();
    }

    fn empty_between_enter_and_exit(&mut self, item: i32, f: impl FnOnce(&mut Self)) {
        self.scope.push(item);
        self.scope.pop();
        f(self);
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(2));
        Ok(())
    }

    #[googletest::test]
    fn flag_nested_fn_inside_scoped_closure_helper() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
impl MyVisitor {
    fn with_scope(&mut self, item: i32, f: impl FnOnce(&mut Self)) {
        fn inner(v: &mut MyVisitor, item: i32) {
            v.scope.push(item);
            f(v);
            v.scope.pop();
        }
        self.scope.push(item);
        f(self);
        self.scope.pop();
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = PreferScopedClosuresRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        Ok(())
    }
}
