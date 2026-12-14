//! Rule: `purist::clap_struct_encapsulation`
//!
//! # What This Rule Does
//! Enforces encapsulation standards on CLI command structs that derive Clap traits (`clap::Args`, `clap::Parser`):
//! 1. Command argument fields must remain private (unless marked with `#[command(flatten)]` or `#[arg(flatten)]`).
//! 2. Top-level CLI parsers (`#[derive(clap::Parser)]`) and command structs (`<Subject>Command`, `<Subject>Args`, or `<Subject>Subcommand`, but not shared options/flags) must define an associated `run` or `execute` method.
//!
//! # Why This Rule Exists
//! Exposing raw CLI arguments as public struct fields encourages external modules to reach into command
//! representations, breaking encapsulation and coupling caller code to CLI argument shapes. Furthermore,
//! requiring an associated `run` or `execute` method ensures commands are self-contained executable units
//! rather than passive data containers whose execution logic is scattered across large match statements.
//!
//! # Non-Compliant Example
//! ```rust,ignore
//! #[derive(clap::Args)]
//! pub struct BuildCommand {
//!     pub release: bool, // Public argument field leaks CLI representation
//! }
//! // Lacks an associated run/execute method
//! ```
//!
//! # Compliant Example
//! ```rust,ignore
//! #[derive(clap::Args)]
//! pub struct BuildCommand {
//!     release: bool, // Encapsulated private field
//! }
//!
//! impl BuildCommand {
//!     pub fn run(self) -> Result<(), BuildError> {
//!         // Execution logic encapsulated within the command
//!         Ok(())
//!     }
//! }
//! ```

use crate::diagnostics::Span;
use crate::engine::LintContext;
use crate::scopes::{
    ClapScope, TestScope, TypeScope, WithClapScope, WithTestScope, WithTypeScope,
    is_command_execution_fn_name, is_command_struct_name, is_flattened_field,
};
use std::collections::HashSet;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

/// Rule enforcing encapsulation for Clap CLI models (private fields and associated `run` method).
pub(crate) struct ClapStructEncapsulationRule;

impl ClapStructEncapsulationRule {
    pub(crate) fn check_file(
        &self,
        ctx: &LintContext<'_>,
        file: &syn::File,
    ) -> Vec<ClapStructEncapsulationDiagnostic> {
        if ctx.is_test_file() {
            return Vec::new();
        }

        let mut collector = RunMethodCollector::default();
        collector.visit_file(file);

        let mut visitor = ClapEncapsulationVisitor {
            ctx,
            diagnostics: Vec::new(),
            test_scope: TestScope::new(ctx.is_test_file()),
            clap_scope: ClapScope::new(),
            struct_has_run_method: collector.struct_has_run_method,
        };

        visitor.visit_file(file);
        visitor.diagnostics
    }
}

/// Visitor that collects all struct names that define an associated `run` or `execute` method.
#[derive(Default, WithTypeScope)]
struct RunMethodCollector {
    type_scope: TypeScope,
    struct_has_run_method: HashSet<String>,
}

impl<'ast> Visit<'ast> for RunMethodCollector {
    fn visit_item_impl(&mut self, item_impl: &'ast syn::ItemImpl) {
        if let syn::Type::Path(type_path) = &*item_impl.self_ty
            && let Some(ident) = type_path.path.get_ident()
        {
            self.with_type_impl(ident.to_string(), |this| {
                visit::visit_item_impl(this, item_impl);
            });
        } else {
            visit::visit_item_impl(self, item_impl);
        }
    }

    fn visit_impl_item_fn(&mut self, impl_fn: &'ast syn::ImplItemFn) {
        if let Some(struct_name) = self.type_scope.current_impl_name() {
            let method_name = impl_fn.sig.ident.to_string();
            if is_command_execution_fn_name(&method_name) {
                self.struct_has_run_method.insert(struct_name.to_string());
            }
        }
        visit::visit_impl_item_fn(self, impl_fn);
    }
}

/// Visitor that inspects Clap structs and their fields using RAII scope tracking.
#[derive(WithTestScope, WithClapScope)]
struct ClapEncapsulationVisitor<'a> {
    ctx: &'a LintContext<'a>,
    diagnostics: Vec<ClapStructEncapsulationDiagnostic>,
    test_scope: TestScope,
    clap_scope: ClapScope,
    struct_has_run_method: HashSet<String>,
}

impl<'ast> Visit<'ast> for ClapEncapsulationVisitor<'_> {
    fn visit_item_mod(&mut self, item_mod: &'ast syn::ItemMod) {
        self.with_test_mod(&item_mod.attrs, |this| {
            visit::visit_item_mod(this, item_mod);
        });
    }

    fn visit_item_struct(&mut self, item_struct: &'ast syn::ItemStruct) {
        self.with_clap_struct(item_struct, |this| {
            if !this.test_scope.is_in_test() && this.clap_scope.is_in_clap_struct() {
                this.check_clap_struct_missing_run_method(item_struct);
            }

            visit::visit_item_struct(this, item_struct);
        });
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        if !self.test_scope.is_in_test() && self.clap_scope.is_in_clap_struct() {
            self.check_clap_field_public_visibility(field);
        }

        visit::visit_field(self, field);
    }
}

impl ClapEncapsulationVisitor<'_> {
    fn check_clap_struct_missing_run_method(&mut self, item_struct: &syn::ItemStruct) {
        let struct_name = item_struct.ident.to_string();
        let derives_parser = self
            .clap_scope
            .current_struct()
            .is_some_and(|s| s.derives_parser);
        let requires_run_method = is_command_struct_name(&struct_name) || derives_parser;
        if requires_run_method && !self.struct_has_run_method.contains(&struct_name) {
            let span = self.ctx.to_span(item_struct.ident.span());
            self.diagnostics
                .push(ClapStructEncapsulationDiagnostic::MissingRunMethod { struct_name, span });
        }
    }

    fn check_clap_field_public_visibility(&mut self, field: &syn::Field) {
        if matches!(field.vis, syn::Visibility::Public(_)) && !is_flattened_field(field) {
            let struct_name = self
                .clap_scope
                .current_struct_name()
                .unwrap_or("unknown")
                .to_string();
            let field_name = field
                .ident
                .as_ref()
                .map(|i| i.to_string())
                .unwrap_or_else(|| "unnamed".to_string());
            let span = self.ctx.to_span(field.vis.span());
            self.diagnostics
                .push(ClapStructEncapsulationDiagnostic::PublicField {
                    field_name,
                    struct_name,
                    span,
                });
        }
    }
}

/// Diagnostics emitted by `purist::clap_struct_encapsulation`.
#[purist_derive::rule_diagnostic]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
pub enum ClapStructEncapsulationDiagnostic {
    #[error(
        "Clap command struct '{struct_name}' lacks an associated 'run' or 'execute' method. Encapsulate execution inside an associated method."
    )]
    #[diagnostic(help("Implement 'pub fn run(self, ...)' for this command struct."))]
    MissingRunMethod { struct_name: String, span: Span },

    #[error(
        "Field '{field_name}' in Clap struct '{struct_name}' is declared public. Clap argument fields should remain private to encapsulate command execution."
    )]
    #[diagnostic(help("Make field private and encapsulate logic within struct methods."))]
    PublicField {
        field_name: String,
        struct_name: String,
        span: Span,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use miette::Diagnostic;
    use std::path::Path;

    #[googletest::test]
    fn public_clap_field_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[derive(clap::Args)]
pub struct LintCommand {
    pub fix: bool,
}

impl LintCommand {
    pub fn run(&self) {}
}
"#;
        let ctx = LintContext::new(Path::new("src/commands/lint.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = ClapStructEncapsulationRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::clap_struct_encapsulation")
        );
        assert_that!(
            diag.to_string(),
            contains_substring("Field 'fix' in Clap struct 'LintCommand' is declared public")
        );
        Ok(())
    }

    #[googletest::test]
    fn command_struct_without_run_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[derive(clap::Args)]
pub struct CheckCommand {
    path: String,
}
"#;
        let ctx = LintContext::new(Path::new("src/commands/check.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = ClapStructEncapsulationRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::clap_struct_encapsulation")
        );
        assert_that!(
            diag.to_string(),
            contains_substring("lacks an associated 'run' or 'execute' method")
        );
        Ok(())
    }

    #[googletest::test]
    fn encapsulated_command_with_run_method_is_permitted() -> Result<(), Box<dyn std::error::Error>>
    {
        let source = r#"
#[derive(clap::Args)]
pub struct FormatCommand {
    check_only: bool,
}

impl FormatCommand {
    pub fn run(&self) -> Result<(), String> {
        Ok(())
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/commands/format.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = ClapStructEncapsulationRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn flattened_field_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[derive(clap::Args)]
pub struct RunCommand {
    #[command(flatten)]
    pub options: CommonOptions,
}

impl RunCommand {
    pub fn run(&self) {}
}
"#;
        let ctx = LintContext::new(Path::new("src/commands/run.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = ClapStructEncapsulationRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn args_and_subcommand_structs_without_run_are_flagged()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[derive(clap::Args)]
pub struct ConfigInitArgs {
    global: bool,
}

#[derive(clap::Args)]
pub struct WorkspaceSubcommand {
    force: bool,
}
"#;
        let ctx = LintContext::new(Path::new("src/commands/workspace.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = ClapStructEncapsulationRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(2));
        Ok(())
    }

    #[googletest::test]
    fn parser_struct_without_run_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[derive(clap::Parser)]
pub struct Cli {
    verbose: bool,
}
"#;
        let ctx = LintContext::new(Path::new("src/cli.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = ClapStructEncapsulationRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::clap_struct_encapsulation")
        );
        assert_that!(
            diag.to_string(),
            contains_substring(
                "Clap command struct 'Cli' lacks an associated 'run' or 'execute' method"
            )
        );
        Ok(())
    }
}
