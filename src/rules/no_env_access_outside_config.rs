//! Rule: `purist::no_env_access_outside_config`
//!
//! # What This Rule Does
//! Flags direct invocations of `std::env::var`, `var_os`, `set_var`, or `remove_var` outside of
//! dedicated configuration, CLI, settings, manifest, metadata, secrets, or tool modules (such as files named
//! `config.rs`, `cli.rs`, `settings.rs`, `manifest.rs`, `metadata.rs`, `secrets.rs`, `tool.rs`, or modules located in
//! paths matching `*config*`, `*cli*`, `*settings*`, `*manifest*`, `*metadata*`, `*secret*`, `*env*`, or `*tool*`).
//!
//! # Why This Rule Exists
//! Reading or writing process environment variables throughout business logic creates hidden,
//! untracked global state dependencies. It makes components hard to test in parallel (due to race
//! conditions when mutating process environment), obscures what configuration a module actually
//! requires, and bypasses validation. All environment parameters should be loaded and validated once
//! in a dedicated configuration layer (`config.rs`) and passed down explicitly as strongly typed structs.
//!
//! # Non-Compliant Example
//! ```rust,ignore
//! // In src/database/pool.rs:
//! pub fn connect() -> Connection {
//!     // Direct environment lookup buried in database service
//!     let url = std::env::var("DATABASE_URL").expect("missing url");
//!     Connection::open(&url)
//! }
//! ```
//!
//! # Compliant Example
//! ```rust,ignore
//! // In src/config.rs:
//! pub struct DatabaseConfig {
//!     pub url: String,
//! }
//!
//! impl DatabaseConfig {
//!     pub fn from_env() -> Result<Self, ConfigError> {
//!         let url = std::env::var("DATABASE_URL").map_err(...)?;
//!         Ok(Self { url })
//!     }
//! }
//!
//! // In src/database/pool.rs:
//! pub fn connect(config: &DatabaseConfig) -> Connection {
//!     Connection::open(&config.url)
//! }
//! ```

use super::common::{TestScope, WithTestScope};
use crate::checkers::check_call_matches_path;
use crate::diagnostics::Span;
use crate::engine::LintContext;
use crate::scopes::{SuppressionScope, WithSuppressionScope};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

/// Rule flagging raw `std::env::var` / `set_var` calls outside dedicated config, CLI, secrets, or tool modules.
pub(crate) struct NoEnvAccessOutsideConfigRule;

impl NoEnvAccessOutsideConfigRule {
    pub(crate) fn check_file(
        &self,
        ctx: &LintContext<'_>,
        file: &syn::File,
    ) -> Vec<NoEnvAccessOutsideConfigDiagnostic> {
        if is_exempt_config_path(ctx) {
            return Vec::new();
        }

        let mut visitor = EnvAccessVisitor {
            ctx,
            diagnostics: Vec::new(),
            test_scope: TestScope::new(ctx.is_test_file()),
            exempt_mod_scope: SuppressionScope::new(),
        };

        visitor.visit_file(file);
        visitor.diagnostics
    }
}

/// Returns true if the file path is a recognized configuration, CLI, manifest, metadata, secrets, or tool module.
fn is_exempt_config_path(ctx: &LintContext<'_>) -> bool {
    if ctx.is_test_file() {
        return true;
    }

    let path_str = ctx.file_path().to_string_lossy().to_ascii_lowercase();
    path_str.contains("config")
        || path_str.contains("cli")
        || path_str.contains("settings")
        || path_str.contains("manifest")
        || path_str.contains("metadata")
        || path_str.contains("secret")
        || path_str.contains("env")
        || path_str.contains("tool")
}

/// Returns true if an inline module name represents an exempt configuration, CLI, secrets, or tool module.
fn is_exempt_config_mod_name(mod_name: &str) -> bool {
    matches!(
        mod_name,
        "config"
            | "configs"
            | "configuration"
            | "cli"
            | "settings"
            | "manifest"
            | "manifests"
            | "metadata"
            | "secret"
            | "secrets"
            | "env"
            | "tool"
            | "tools"
    ) || mod_name.ends_with("_config")
        || mod_name.ends_with("_settings")
        || mod_name.ends_with("_manifest")
        || mod_name.ends_with("_metadata")
        || mod_name.ends_with("_secret")
        || mod_name.ends_with("_secrets")
}

/// Visitor inspecting function call expressions for `std::env` access while tracking test scopes.
#[derive(WithTestScope, WithSuppressionScope)]
struct EnvAccessVisitor<'a> {
    /// Lint context containing file path and coordinate mapping helpers.
    ctx: &'a LintContext<'a>,
    /// Accumulated diagnostic findings.
    diagnostics: Vec<NoEnvAccessOutsideConfigDiagnostic>,
    /// Tracks active test scope across modules and test functions.
    test_scope: TestScope,
    /// Tracks whether traversal is inside an exempt inline configuration or secrets module.
    #[scope]
    exempt_mod_scope: SuppressionScope,
}

impl<'ast> Visit<'ast> for EnvAccessVisitor<'_> {
    /// Tracks module scope and marks test scope active if annotated with `#[cfg(test)]`.
    fn visit_item_mod(&mut self, item_mod: &'ast syn::ItemMod) {
        let mod_name = item_mod.ident.to_string().to_ascii_lowercase();
        let in_exempt_mod = is_exempt_config_mod_name(&mod_name);
        self.with_test_mod(&item_mod.attrs, |this| {
            this.with_suppression(in_exempt_mod, |this| {
                visit::visit_item_mod(this, item_mod);
            });
        });
    }

    /// Tracks function scope and marks test scope active if annotated with `#[test]` or `#[...::test]`.
    fn visit_item_fn(&mut self, item_fn: &'ast syn::ItemFn) {
        self.with_test_fn(&item_fn.attrs, |this| {
            visit::visit_item_fn(this, item_fn);
        });
    }

    /// Inspects function calls outside test scopes and flags direct `std::env` queries.
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if !self.test_scope.is_in_test() && !self.exempt_mod_scope.is_suppressed() {
            self.check_call_uncentralized_env_access(call);
        }

        visit::visit_expr_call(self, call);
    }
}

impl EnvAccessVisitor<'_> {
    /// Inspects a function call expression and records a diagnostic if it calls `std::env::var`, `var_os`, etc.
    fn check_call_uncentralized_env_access(&mut self, call: &syn::ExprCall) {
        const ENV_TARGETS: &[&[&str]] = &[
            &["env", "var"],
            &["env", "var_os"],
            &["env", "set_var"],
            &["env", "remove_var"],
        ];
        if !check_call_matches_path(call, ENV_TARGETS) {
            return;
        }

        let syn::Expr::Path(expr_path) = &*call.func else {
            return;
        };
        let func_name = expr_path
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_else(|| "env".to_string());
        let span = self.ctx.to_span(call.span());

        self.diagnostics
            .push(NoEnvAccessOutsideConfigDiagnostic { func_name, span });
    }
}

/// Diagnostic emitted by `purist::no_env_access_outside_config`.
#[purist_derive::rule_diagnostic]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
#[error(
    "Direct invocation of 'std::env::{func_name}' outside configuration/CLI/tool modules. Parse environment parameters in a dedicated configuration layer."
)]
#[diagnostic(help(
    "Parse environment variables in a centralized 'config.rs', 'manifest.rs', 'metadata.rs', 'secrets.rs', 'cli.rs', or 'tool' module and pass explicit parameters."
))]
pub struct NoEnvAccessOutsideConfigDiagnostic {
    pub func_name: String,
    pub span: Span,
}

#[cfg(test)]
mod tests {
    use super::*;
    use googletest::prelude::*;
    use miette::Diagnostic;
    use std::path::Path;

    #[googletest::test]
    fn env_var_in_domain_service_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub fn connect() {
    let _ = std::env::var("DATABASE_URL");
}
"#;
        let ctx = LintContext::new(Path::new("src/services/db.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);

        assert_that!(diags.len(), eq(1));
        let diag = diags.first().ok_or("expected diagnostic")?;
        assert_that!(
            diag.code().map(|c| c.to_string()).unwrap_or_default(),
            eq("purist::no_env_access_outside_config")
        );
        assert_that!(diag.to_string(), contains_substring("std::env::var"));
        Ok(())
    }

    #[googletest::test]
    fn env_var_in_config_file_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub fn load() {
    let _ = std::env::var("PORT");
}
"#;
        let ctx = LintContext::new(Path::new("src/config.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn env_var_in_manifest_and_metadata_files_is_permitted()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub fn load() {
    let _ = std::env::var("MANIFEST_DIR");
}
"#;
        for path in [Path::new("src/manifest.rs"), Path::new("src/metadata.rs")] {
            let ctx = LintContext::new(path, source);
            let ast = syn::parse_file(source)?;
            let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);
            assert_that!(diags.is_empty(), is_true());
        }
        Ok(())
    }

    #[googletest::test]
    fn env_var_in_tools_file_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub fn probe_system() {
    let _ = std::env::var("HERDR_AGENT");
}
"#;
        let ctx = LintContext::new(Path::new("src/tools/herdr.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn env_var_in_tool_file_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub fn probe_system() {
    let _ = std::env::var("CUSTOM_TOOL_ENV");
}
"#;
        let ctx = LintContext::new(Path::new("src/tool/scanner.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn env_var_in_test_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
#[test]
fn reads_env_key() {
    let _ = std::env::var("TEST_KEY");
}
"#;
        let ctx = LintContext::new(Path::new("src/services/db.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }

    #[googletest::test]
    fn permit_env_var_in_secrets_and_secret_files() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
pub fn load() {
    let _ = std::env::var("API_KEY");
}
"#;
        for path in [
            Path::new("src/secrets.rs"),
            Path::new("src/secret/mod.rs"),
            Path::new("src/app_secrets.rs"),
        ] {
            let ctx = LintContext::new(path, source);
            let ast = syn::parse_file(source)?;
            let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);
            assert_that!(diags.is_empty(), is_true());
        }
        Ok(())
    }

    #[googletest::test]
    fn permit_env_var_in_inline_secrets_module() -> Result<(), Box<dyn std::error::Error>> {
        let source = r#"
mod secrets {
    pub fn load() {
        let _ = std::env::var("API_KEY");
    }
}
"#;
        let ctx = LintContext::new(Path::new("src/lib.rs"), source);
        let ast = syn::parse_file(source)?;
        let diags = NoEnvAccessOutsideConfigRule.check_file(&ctx, &ast);

        assert_that!(diags.is_empty(), is_true());
        Ok(())
    }
}
