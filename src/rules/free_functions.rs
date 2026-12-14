//! Rule: `purist::free_functions`
//!
//! # What This Rule Does
//! Detects stateless empty braced (`struct Foo {}`) or empty tuple (`struct Foo()`) structs that
//! are used solely as namespaces for associated functions and implement no traits.
//!
//! Idiomatic unit structs (`struct Foo;`) are permitted so they can be used intentionally for
//! API grouping, discoverable namespaces (e.g. `ConfigInitializer::init_project_config()`), and
//! factory methods without triggering false positives.
//!
//! # Why This Rule Exists
//! In Rust, modules are first-class language constructs designed for namespacing and privacy boundaries,
//! and unit structs (`struct Foo;`) are the idiomatic zero-sized marker construct when type-level grouping
//! is desired. Creating empty braced structs (`struct Foo {}`) or empty tuple structs (`struct Foo()`)
//! with only associated functions (and no instance methods taking `&self` or `self`, and no trait
//! implementations) is an unidiomatic pattern carried over from languages like Java or C# where all
//! functions must belong to a class block.
//!
//! # Non-Compliant Example
//! ```rust,ignore
//! pub struct StringParser {} // Empty braced struct used as a Java-style static class
//!
//! impl StringParser {
//!     pub fn parse_int(s: &str) -> Result<i32, ParseIntError> {
//!         s.parse()
//!     }
//! }
//! ```
//!
//! # Compliant Example
//! ```rust,ignore
//! // Option 1: Idiomatic module-level free function in parser.rs:
//! pub fn parse_int(s: &str) -> Result<i32, ParseIntError> {
//!     s.parse()
//! }
//!
//! // Option 2: Idiomatic unit struct for intentional API grouping / factory methods:
//! pub struct ConfigInitializer;
//!
//! impl ConfigInitializer {
//!     pub fn init_project_config() -> Result<(), ConfigError> {
//!         Ok(())
//!     }
//! }
//! ```

use super::common::extract_type_ident;
use crate::diagnostics::Span;
use crate::engine::LintContext;
use crate::scopes::{TypeScope, WithTypeScope};
use std::collections::{HashMap, HashSet};
use syn::Fields;
use syn::visit::{self, Visit};

/// Rule detecting stateless empty braced/tuple structs used solely as static namespaces.
pub(crate) struct FreeFunctionsRule;

impl FreeFunctionsRule {
    pub(crate) fn check_file(
        &self,
        ctx: &LintContext<'_>,
        file: &syn::File,
    ) -> Vec<FreeFunctionsDiagnostic> {
        // 1. Identify all non-unit empty structs (braced `{}` or tuple `()`) in the file
        let empty_structs = collect_empty_structs(file);
        if empty_structs.is_empty() {
            return Vec::new();
        }

        // 2. Analyze implementations: traits, instance methods, and static functions
        let impl_analysis = analyze_struct_implementations(file, &empty_structs);

        // 3. Generate findings for structs that have static functions but no instance methods or traits
        let empty_structs_owned = empty_structs.clone();
        build_free_function_diagnostics(ctx, empty_structs_owned, impl_analysis)
    }
}

/// Stores implementation metrics for empty structs.
#[derive(WithTypeScope)]
struct StructImplAnalysis<'a> {
    empty_structs: &'a HashMap<String, proc_macro2::Span>,
    type_scope: TypeScope,
    implemented_traits: HashSet<String>,
    structs_with_instance_methods: HashSet<String>,
    structs_with_static_functions: HashMap<String, usize>,
}

/// Identifies all empty braced (`struct Foo {}`) or empty tuple (`struct Foo()`) structs defined in the file.
/// Unit structs (`struct Foo;`, `Fields::Unit`) are intentionally permitted for API grouping and namespacing.
fn collect_empty_structs(file: &syn::File) -> HashMap<String, proc_macro2::Span> {
    let mut empty_structs = HashMap::new();
    for item in &file.items {
        if let syn::Item::Struct(item_struct) = item {
            let is_empty = match &item_struct.fields {
                Fields::Unit => false,
                Fields::Named(f) => f.named.is_empty(),
                Fields::Unnamed(f) => f.unnamed.is_empty(),
            };
            if is_empty {
                empty_structs.insert(item_struct.ident.to_string(), item_struct.ident.span());
            }
        }
    }
    empty_structs
}

/// Analyzes impl blocks for empty structs, recording instance methods, static methods, and trait implementations.
fn analyze_struct_implementations<'a>(
    file: &syn::File,
    empty_structs: &'a HashMap<String, proc_macro2::Span>,
) -> StructImplAnalysis<'a> {
    let mut analysis = StructImplAnalysis {
        empty_structs,
        type_scope: TypeScope::new(),
        implemented_traits: HashSet::new(),
        structs_with_instance_methods: HashSet::new(),
        structs_with_static_functions: HashMap::new(),
    };
    analysis.visit_file(file);
    analysis
}

impl<'ast> Visit<'ast> for StructImplAnalysis<'_> {
    fn visit_item_impl(&mut self, item_impl: &'ast syn::ItemImpl) {
        let Some(ident) = extract_type_ident(&item_impl.self_ty) else {
            visit::visit_item_impl(self, item_impl);
            return;
        };
        let struct_name = ident.to_string();
        if !self.empty_structs.contains_key(&struct_name) {
            visit::visit_item_impl(self, item_impl);
            return;
        }
        if item_impl.trait_.is_some() {
            self.implemented_traits.insert(struct_name);
            return;
        }
        self.with_type_impl(struct_name, |this| {
            visit::visit_item_impl(this, item_impl);
        });
    }

    fn visit_impl_item_fn(&mut self, fn_item: &'ast syn::ImplItemFn) {
        if let Some(struct_name) = self.type_scope.current_impl_name() {
            if fn_item.sig.receiver().is_some() {
                self.structs_with_instance_methods
                    .insert(struct_name.to_string());
            } else {
                *self
                    .structs_with_static_functions
                    .entry(struct_name.to_string())
                    .or_insert(0) += 1;
            }
        }
        visit::visit_impl_item_fn(self, fn_item);
    }
}

/// Produces diagnostics for empty braced/tuple structs that act strictly as function namespaces.
fn build_free_function_diagnostics(
    ctx: &LintContext<'_>,
    empty_structs: HashMap<String, proc_macro2::Span>,
    analysis: StructImplAnalysis<'_>,
) -> Vec<FreeFunctionsDiagnostic> {
    let mut diagnostics = Vec::new();

    for (struct_name, span) in empty_structs {
        let static_fn_count = analysis
            .structs_with_static_functions
            .get(&struct_name)
            .copied()
            .unwrap_or(0);
        let has_instance_methods = analysis
            .structs_with_instance_methods
            .contains(&struct_name);
        let implements_traits = analysis.implemented_traits.contains(&struct_name);

        if static_fn_count > 0 && !has_instance_methods && !implements_traits {
            diagnostics.push(FreeFunctionsDiagnostic {
                struct_name,
                span: ctx.to_span(span),
            });
        }
    }

    diagnostics.sort_by_key(|d| d.span().start_line);
    diagnostics
}

/// Diagnostic emitted by `purist::free_functions`.
#[purist_derive::rule_diagnostic]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
#[error(
    "Struct '{struct_name}' is stateless and used solely as a namespace for functions. Replace with idiomatic free functions in the module or a unit struct ('struct {struct_name};')."
)]
#[diagnostic(help(
    "Remove struct '{struct_name}' and export its functions as top-level free functions, or convert it to a unit struct 'struct {struct_name};'."
))]
pub struct FreeFunctionsDiagnostic {
    pub struct_name: String,
    pub span: Span,
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use miette::Diagnostic;
    use std::path::Path;

    #[googletest::test]
    fn empty_braced_namespace_struct_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub struct Parser {}

impl Parser {
    pub fn parse(input: &str) -> usize {
        input.len()
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/parser.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = FreeFunctionsRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::free_functions")
        );
        assert_that!(
            diag.to_string(),
            contains_substring("Struct 'Parser' is stateless")
        );
        Ok(())
    }

    #[googletest::test]
    fn empty_tuple_namespace_struct_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub struct Parser();

impl Parser {
    pub fn parse(input: &str) -> usize {
        input.len()
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/parser.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = FreeFunctionsRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::free_functions")
        );
        Ok(())
    }

    #[googletest::test]
    fn unit_struct_namespace_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub struct ConfigInitializer;

impl ConfigInitializer {
    pub fn init_project_config() -> usize {
        42
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/config.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = FreeFunctionsRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn struct_with_receiver_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub struct Service {}

impl Service {
    pub fn start(&self) {}
}
"#;
        let ctx = LintContext::new(Path::new("src/service.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = FreeFunctionsRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn struct_implementing_trait_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub struct Visitor {}

pub trait Visit {
    fn visit(&self);
}

impl Visit for Visitor {
    fn visit(&self) {}
}

impl Visitor {
    pub fn create() -> Self { Visitor {} }
}
"#;
        let ctx = LintContext::new(Path::new("src/visitor.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = FreeFunctionsRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn struct_with_fields_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub struct Config {
    pub timeout: u64,
}

impl Config {
    pub fn default_config() -> Self {
        Self { timeout: 10 }
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/config.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = FreeFunctionsRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }
}
