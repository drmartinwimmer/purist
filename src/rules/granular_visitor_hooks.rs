//! # Rule: purist::granular_visitor_hooks
//!
//! ## What This Rule Does
//! Forbids manual iteration over collections of child AST nodes (such as struct fields, enum variants,
//! match arms, impl/trait/module items, or multi-variant file item dispatch) inside `syn::visit::Visit`
//! / `VisitMut` implementations and standalone AST inspection functions.
//!
//! ## Why This Rule Exists
//! Iterating over child collections directly (such as `for field in &item_struct.fields` or
//! destructured `Fields::Named`) bypasses the visitor pattern's recursive traversal, misses nested
//! definitions, and breaks uniform attribute/scope handling. AST analyses should delegate to
//! specialized visitor hooks (`visit_field`, `visit_variant`, `visit_arm`, `visit_impl_item`, etc.).
//!
//! ## Non-Compliant Example
//! ```rust,ignore
//! impl<'ast> Visit<'ast> for MyVisitor {
//!     fn visit_item_struct(&mut self, item_struct: &'ast syn::ItemStruct) {
//!         for field in &item_struct.fields {
//!             self.check_field(field);
//!         }
//!     }
//! }
//! ```
//!
//! ## Compliant Example
//! ```rust,ignore
//! impl<'ast> Visit<'ast> for MyVisitor {
//!     fn visit_field(&mut self, field: &'ast syn::Field) {
//!         self.check_field(field);
//!         syn::visit::visit_field(self, field);
//!     }
//! }
//! ```

use super::common::{has_suppression_attribute, path_ends_with_ident};
use crate::diagnostics::Span;
use crate::engine::LintContext;
use std::collections::HashMap;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{
    Expr, ExprForLoop, ExprLet, ExprMatch, ExprMethodCall, FnArg, ImplItemFn, ItemFn, ItemImpl,
    Local, Pat, PatTupleStruct, Type, UnOp,
};

/// Rule enforcing granular visitor hooks over manual child collection iteration.
pub(crate) struct GranularVisitorHooksRule;

impl GranularVisitorHooksRule {
    pub(crate) fn check_file(
        &self,
        ctx: &LintContext<'_>,
        file: &syn::File,
    ) -> Vec<GranularVisitorHooksDiagnostic> {
        let mut visitor = AstHookScanner {
            ctx,
            diagnostics: Vec::new(),
            in_visitor_impl: false,
        };
        visitor.visit_file(file);
        visitor.diagnostics
    }
}

struct AstHookScanner<'a> {
    ctx: &'a LintContext<'a>,
    diagnostics: Vec<GranularVisitorHooksDiagnostic>,
    in_visitor_impl: bool,
}

impl<'ast> Visit<'ast> for AstHookScanner<'_> {
    fn visit_item_impl(&mut self, item_impl: &'ast ItemImpl) {
        if has_suppression_attribute(&item_impl.attrs, "granular_visitor_hooks") {
            return;
        }
        let prev = self.in_visitor_impl;
        self.in_visitor_impl = item_impl.trait_.as_ref().is_some_and(|(path, _)| {
            path_ends_with_ident(path, "Visit") || path_ends_with_ident(path, "VisitMut")
        });
        visit::visit_item_impl(self, item_impl);
        self.in_visitor_impl = prev;
    }

    fn visit_impl_item_fn(&mut self, impl_fn: &'ast ImplItemFn) {
        if !has_suppression_attribute(&impl_fn.attrs, "granular_visitor_hooks") {
            self.inspect_fn(&impl_fn.sig, &impl_fn.block, self.in_visitor_impl);
        }
        visit::visit_impl_item_fn(self, impl_fn);
    }

    fn visit_item_fn(&mut self, item_fn: &'ast ItemFn) {
        if !has_suppression_attribute(&item_fn.attrs, "granular_visitor_hooks") {
            self.inspect_fn(&item_fn.sig, &item_fn.block, false);
        }
        visit::visit_item_fn(self, item_fn);
    }
}

impl AstHookScanner<'_> {
    fn inspect_fn(&mut self, sig: &syn::Signature, block: &syn::Block, in_visitor: bool) {
        let fn_name = sig.ident.to_string();
        let mut checker = AstChildLoopChecker {
            bindings: collect_param_bindings(sig),
            in_visitor_file_hook: in_visitor && fn_name == "visit_file",
            found_violations: Vec::new(),
        };
        checker.visit_block(block);

        for (span, hook_name, description) in checker.found_violations {
            self.diagnostics.push(GranularVisitorHooksDiagnostic {
                description: description.to_string(),
                fn_name: fn_name.clone(),
                hook_name: hook_name.to_string(),
                span: self.ctx.to_span(span),
            });
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AstNodeKind {
    Struct,
    Enum,
    Match,
    File,
    Impl,
    Trait,
    Mod,
    FieldsNamed,
    FieldsUnnamed,
    FieldCollection,
    ModItems,
}

const PARAM_TYPE_KINDS: &[(&str, AstNodeKind)] = &[
    ("ItemStruct", AstNodeKind::Struct),
    ("ItemEnum", AstNodeKind::Enum),
    ("ExprMatch", AstNodeKind::Match),
    ("File", AstNodeKind::File),
    ("ItemImpl", AstNodeKind::Impl),
    ("ItemTrait", AstNodeKind::Trait),
    ("ItemMod", AstNodeKind::Mod),
    ("FieldsNamed", AstNodeKind::FieldsNamed),
    ("FieldsUnnamed", AstNodeKind::FieldsUnnamed),
];

const PAT_VARIANT_KINDS: &[(&str, &str, AstNodeKind)] = &[
    ("Item", "Struct", AstNodeKind::Struct),
    ("Item", "Enum", AstNodeKind::Enum),
    ("Item", "Impl", AstNodeKind::Impl),
    ("Item", "Trait", AstNodeKind::Trait),
    ("Item", "Mod", AstNodeKind::Mod),
    ("Expr", "Match", AstNodeKind::Match),
    ("Fields", "Named", AstNodeKind::FieldsNamed),
    ("Fields", "Unnamed", AstNodeKind::FieldsUnnamed),
];

struct AstChildLoopChecker {
    bindings: HashMap<String, AstNodeKind>,
    in_visitor_file_hook: bool,
    found_violations: Vec<(proc_macro2::Span, &'static str, &'static str)>,
}

impl AstChildLoopChecker {
    fn check_loop_ast_child_iteration(
        &mut self,
        expr: &Expr,
        span: proc_macro2::Span,
        multi_item_match: bool,
    ) {
        if let Some((receiver, field)) = extract_field_access(expr) {
            let kind = resolve_node_kind(&receiver, &self.bindings);
            let violation = match (field.as_str(), kind) {
                ("fields", Some(AstNodeKind::Struct))
                | ("named", Some(AstNodeKind::FieldsNamed))
                | ("unnamed", Some(AstNodeKind::FieldsUnnamed)) => {
                    Some(("visit_field", "struct fields"))
                }
                ("variants", Some(AstNodeKind::Enum)) => Some(("visit_variant", "enum variants")),
                ("arms", Some(AstNodeKind::Match)) => Some(("visit_arm", "match arms")),
                ("items", Some(AstNodeKind::Impl)) => Some(("visit_impl_item", "impl items")),
                ("items", Some(AstNodeKind::Trait)) => Some(("visit_trait_item", "trait items")),
                ("items", Some(AstNodeKind::File))
                    if self.in_visitor_file_hook
                        || (multi_item_match
                            && self.bindings.get(&receiver) == Some(&AstNodeKind::File)) =>
                {
                    Some(("visit_item", "file items"))
                }
                ("content", Some(AstNodeKind::Mod)) => {
                    Some(("visit_item_mod", "inline module items"))
                }
                _ => None,
            };
            if let Some((hook, desc)) = violation {
                self.found_violations.push((span, hook, desc));
            }
            return;
        }

        if let Some(root) = extract_root_ident(expr) {
            match self.bindings.get(&root) {
                Some(AstNodeKind::FieldCollection) => {
                    self.found_violations
                        .push((span, "visit_field", "struct fields"));
                }
                Some(AstNodeKind::ModItems) => {
                    self.found_violations
                        .push((span, "visit_item_mod", "inline module items"));
                }
                _ => {}
            }
        }
    }

    fn record_derived_binding(&mut self, pat: &Pat, init_expr: &Expr) {
        let Some((receiver, field)) = extract_field_access(init_expr) else {
            return;
        };
        let kind = resolve_node_kind(&receiver, &self.bindings);
        if field == "fields" && kind == Some(AstNodeKind::Struct) {
            if let Some(ident) = extract_pat_ident(pat) {
                self.bindings.insert(ident, AstNodeKind::FieldCollection);
            }
        } else if field == "content"
            && kind == Some(AstNodeKind::Mod)
            && let Some(ident) = extract_mod_items_ident(pat)
        {
            self.bindings.insert(ident, AstNodeKind::ModItems);
        }
    }
}

impl<'ast> Visit<'ast> for AstChildLoopChecker {
    fn visit_local(&mut self, local: &'ast Local) {
        if let Some(init) = &local.init {
            self.record_derived_binding(&local.pat, &init.expr);
        }
        visit::visit_local(self, local);
    }

    fn visit_expr_let(&mut self, expr_let: &'ast ExprLet) {
        self.record_derived_binding(&expr_let.pat, &expr_let.expr);
        visit::visit_expr_let(self, expr_let);
    }

    fn visit_pat_tuple_struct(&mut self, pat: &'ast PatTupleStruct) {
        if let Some(&(_, _, kind)) = PAT_VARIANT_KINDS.iter().find(|&&(enum_seg, var_seg, _)| {
            path_ends_with_ident(&pat.path, var_seg) && path_segment_contains(&pat.path, enum_seg)
        }) {
            for elem in &pat.elems {
                if let Some(ident) = extract_pat_ident(elem) {
                    self.bindings.insert(ident, kind);
                }
            }
        }
        visit::visit_pat_tuple_struct(self, pat);
    }

    fn visit_expr_for_loop(&mut self, for_loop: &'ast ExprForLoop) {
        if !has_suppression_attribute(&for_loop.attrs, "granular_visitor_hooks") {
            let multi_match = extract_pat_ident(&for_loop.pat)
                .is_some_and(|var| body_matches_multiple_items(&for_loop.body, &var));
            self.check_loop_ast_child_iteration(&for_loop.expr, for_loop.span(), multi_match);
        }
        visit::visit_expr_for_loop(self, for_loop);
    }

    fn visit_expr_method_call(&mut self, method_call: &'ast ExprMethodCall) {
        if method_call.method == "for_each"
            && !has_suppression_attribute(&method_call.attrs, "granular_visitor_hooks")
        {
            self.check_loop_ast_child_iteration(&method_call.receiver, method_call.span(), false);
        }
        visit::visit_expr_method_call(self, method_call);
    }
}

fn collect_param_bindings(sig: &syn::Signature) -> HashMap<String, AstNodeKind> {
    let mut bindings = HashMap::new();
    for input in &sig.inputs {
        if let FnArg::Typed(pat_type) = input
            && let Pat::Ident(pat_ident) = &*pat_type.pat
            && let Some(&(_, kind)) = PARAM_TYPE_KINDS
                .iter()
                .find(|&&(ty_name, _)| type_ends_with(&pat_type.ty, ty_name))
        {
            bindings.insert(pat_ident.ident.to_string(), kind);
        }
    }
    bindings
}

fn type_ends_with(ty: &Type, target: &str) -> bool {
    match ty {
        Type::Path(tp) => path_ends_with_ident(&tp.path, target),
        Type::Reference(tr) => type_ends_with(&tr.elem, target),
        _ => false,
    }
}

fn resolve_node_kind(
    receiver: &str,
    bindings: &HashMap<String, AstNodeKind>,
) -> Option<AstNodeKind> {
    if let Some(&kind) = bindings.get(receiver) {
        return Some(kind);
    }
    match receiver {
        "fields_named" | "named_fields" => Some(AstNodeKind::FieldsNamed),
        "fields_unnamed" | "unnamed_fields" => Some(AstNodeKind::FieldsUnnamed),
        "item_struct" | "struct_item" => Some(AstNodeKind::Struct),
        "item_enum" | "enum_item" => Some(AstNodeKind::Enum),
        "expr_match" | "match_expr" => Some(AstNodeKind::Match),
        "item_impl" | "impl_block" => Some(AstNodeKind::Impl),
        "item_trait" | "trait_def" => Some(AstNodeKind::Trait),
        "item_mod" => Some(AstNodeKind::Mod),
        "file" => Some(AstNodeKind::File),
        r if r.ends_with("_struct") || (r.ends_with("struct") && r != "instruct") => {
            Some(AstNodeKind::Struct)
        }
        r if r.ends_with("enum") => Some(AstNodeKind::Enum),
        r if r.ends_with("_match") || (r.ends_with("match") && r != "mismatch") => {
            Some(AstNodeKind::Match)
        }
        r if r.ends_with("_impl") => Some(AstNodeKind::Impl),
        r if r.ends_with("_trait") => Some(AstNodeKind::Trait),
        r if r.ends_with("_mod") => Some(AstNodeKind::Mod),
        r if r.ends_with("file") => Some(AstNodeKind::File),
        _ => None,
    }
}

fn path_segment_contains(path: &syn::Path, name: &str) -> bool {
    path.segments.iter().any(|seg| seg.ident == name)
}

fn extract_pat_ident(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Ident(pi) => Some(pi.ident.to_string()),
        Pat::Reference(pr) => extract_pat_ident(&pr.pat),
        Pat::Paren(pp) => extract_pat_ident(&pp.pat),
        _ => None,
    }
}

fn extract_mod_items_ident(pat: &Pat) -> Option<String> {
    match pat {
        Pat::Reference(pr) => extract_mod_items_ident(&pr.pat),
        Pat::Paren(pp) => extract_mod_items_ident(&pp.pat),
        Pat::TupleStruct(pts) if path_ends_with_ident(&pts.path, "Some") => {
            pts.elems.first().and_then(extract_mod_items_ident)
        }
        Pat::Tuple(pt) => pt.elems.iter().nth(1).and_then(extract_pat_ident),
        _ => None,
    }
}

fn extract_field_access(expr: &Expr) -> Option<(String, String)> {
    match expr {
        Expr::Field(f) => {
            let syn::Member::Named(id) = &f.member else {
                return None;
            };
            Some((extract_root_ident(&f.base)?, id.to_string()))
        }
        Expr::Reference(r) => extract_field_access(&r.expr),
        Expr::Paren(p) => extract_field_access(&p.expr),
        Expr::MethodCall(c)
            if matches!(
                c.method.to_string().as_str(),
                "iter" | "into_iter" | "as_ref" | "as_deref"
            ) =>
        {
            extract_field_access(&c.receiver)
        }
        _ => None,
    }
}

fn extract_root_ident(expr: &Expr) -> Option<String> {
    match expr {
        Expr::Path(p) => p.path.get_ident().map(ToString::to_string),
        Expr::Field(f) => match &f.member {
            syn::Member::Named(id) => Some(id.to_string()),
            syn::Member::Unnamed(_) => None,
        },
        Expr::Reference(r) => extract_root_ident(&r.expr),
        Expr::Unary(u) if matches!(u.op, UnOp::Deref(_)) => extract_root_ident(&u.expr),
        Expr::Paren(p) => extract_root_ident(&p.expr),
        Expr::MethodCall(c) if c.method == "iter" || c.method == "into_iter" => {
            extract_root_ident(&c.receiver)
        }
        _ => None,
    }
}

/// Returns true if `block` contains a `match <loop_var>` dispatching across 2+ `syn::Item::*` variants.
fn body_matches_multiple_items(block: &syn::Block, loop_var: &str) -> bool {
    struct MatchDetector<'a> {
        loop_var: &'a str,
        found: bool,
    }

    impl<'ast> Visit<'ast> for MatchDetector<'_> {
        fn visit_expr_match(&mut self, expr_match: &'ast ExprMatch) {
            if extract_root_ident(&expr_match.expr).as_deref() == Some(self.loop_var) {
                let mut count = 0usize;
                struct ArmCounter<'a>(&'a mut usize);
                impl<'ast> Visit<'ast> for ArmCounter<'_> {
                    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
                        *self.0 += count_item_variants(&arm.pat);
                    }
                }
                visit::visit_expr_match(&mut ArmCounter(&mut count), expr_match);
                if count >= 2 {
                    self.found = true;
                    return;
                }
            }
            if !self.found {
                visit::visit_expr_match(self, expr_match);
            }
        }
    }

    let mut detector = MatchDetector {
        loop_var,
        found: false,
    };
    detector.visit_block(block);
    detector.found
}

fn count_item_variants(pat: &Pat) -> usize {
    match pat {
        Pat::TupleStruct(p) if path_segment_contains(&p.path, "Item") => 1,
        Pat::Path(p) if path_segment_contains(&p.path, "Item") => 1,
        Pat::Struct(p) if path_segment_contains(&p.path, "Item") => 1,
        Pat::Or(p) => p.cases.iter().map(count_item_variants).sum(),
        Pat::Reference(p) => count_item_variants(&p.pat),
        Pat::Paren(p) => count_item_variants(&p.pat),
        _ => 0,
    }
}

/// Diagnostic emitted by `purist::granular_visitor_hooks`.
#[purist_derive::rule_diagnostic]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
#[error(
    "Manual iteration over {description} in '{fn_name}'. Implement and delegate to the specialized '{hook_name}' visitor hook instead to preserve recursive traversal and attribute scoping."
)]
#[diagnostic(help(
    "Implement the specialized 'fn {hook_name}(...)' visitor hook instead of manual iteration."
))]
pub struct GranularVisitorHooksDiagnostic {
    pub description: String,
    pub fn_name: String,
    pub hook_name: String,
    pub span: Span,
}

#[cfg(test)]
mod tests;
