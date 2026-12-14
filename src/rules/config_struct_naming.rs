//! Rule: `purist::config_struct_naming`
//!
//! # What This Rule Does
//! Enforces that structs representing application or module configuration, manifests, metadata, or secrets
//! follow the `<Subject>Config`, `<Subject>Manifest`, `<Subject>Metadata`, or `<Subject>Secrets` naming convention
//! (e.g. `UserConfig`, `ProjectConfig`, `CargoManifest`, `PackageMetadata`, `MarketfeedSecrets`),
//! while ensuring non-configuration structs that derive `serde::Serialize` or `serde::Deserialize`
//! (such as runtime state containers, cache entries, session tokens, or API payloads) are not flagged.
//!
//! # Why This Rule Exists
//! Configuration models are foundational boundary types across a workspace. Naming them
//! inconsistently (`*Settings`, `*Options`, `*Parameters`, `Configuration`, `Profile`, or bare
//! `Config`, `Manifest`, `Metadata`, `Secrets`) obscures which types represent configuration and degrades discoverability.
//! At the same time, because `Serialize` and `Deserialize` are derived ubiquitously on DTOs,
//! persistence records, and protocol messages, this rule scopes enforcement to configuration
//! modules (`config.rs`, `settings.rs`, `manifest.rs`, `metadata.rs`, `secrets.rs`, `*config*`, `*manifest*`, `*metadata*`, `*secret*`),
//! configuration attributes/loaders, and explicit configuration-synonym suffixes (`*Settings`, `*Configuration`).
//!
//! # Non-Compliant Example
//! ```rust,ignore
//! // In src/config.rs:
//! #[derive(serde::Deserialize)]
//! pub struct DatabaseSettings { // Should be 'DatabaseConfig'
//!     pub url: String,
//! }
//!
//! #[derive(serde::Deserialize)]
//! pub struct ServerOptions { // Should be 'ServerConfig'
//!     pub port: u16,
//! }
//! ```
//!
//! # Compliant Example
//! ```rust,ignore
//! // In src/config.rs:
//! #[derive(serde::Deserialize)]
//! pub struct DatabaseConfig {
//!     pub url: String,
//! }
//!
//! // In src/manifest.rs:
//! #[derive(serde::Deserialize)]
//! pub struct PackageManifest {
//!     pub name: String,
//! }
//!
//! // In src/api/models.rs (non-config context):
//! #[derive(serde::Serialize, serde::Deserialize)]
//! pub struct UserSession { // Permitted: non-config Serde model outside config context
//!     pub token: String,
//! }
//! ```

mod collectors;

use self::collectors::{ConfigLoaderCollector, NestedConfigSectionCollector};
use super::common::{
    TestScope, WithTestScope, derives_any, has_suppression_attribute, path_ends_with_ident,
};
use crate::diagnostics::Span;
use crate::engine::LintContext;
use crate::scopes::derives_clap;
use std::collections::HashSet;
use std::path::Path;
use syn::visit::{self, Visit};

/// Rule enforcing `<Subject>Config`, `<Subject>Manifest`, or `<Subject>Metadata` naming for configuration structs while permitting non-config Serde models.
pub(crate) struct ConfigStructNamingRule;

impl ConfigStructNamingRule {
    pub(crate) fn check_file(
        &self,
        ctx: &LintContext<'_>,
        file: &syn::File,
    ) -> Vec<ConfigStructNamingDiagnostic> {
        if ctx.is_test_file() {
            return Vec::new();
        }

        let in_config_file = is_config_module_path(ctx.file_path());
        let in_tool_file = is_tool_module_path(ctx.file_path());
        let loader_structs = ConfigLoaderCollector::collect_for_file(file, in_tool_file);
        let nested_config_structs =
            NestedConfigSectionCollector::collect_for_file(file, in_config_file, &loader_structs);

        let mut visitor = ConfigStructNamingVisitor {
            ctx,
            diagnostics: Vec::new(),
            test_scope: TestScope::new(ctx.is_test_file()),
            in_config_file,
            config_mod_depth: 0,
            loader_structs,
            nested_config_structs,
        };

        visitor.visit_file(file);
        visitor.diagnostics
    }
}

/// Returns true if the file path corresponds to a dedicated configuration, settings, manifest, metadata, or secrets module,
/// excluding linter rule implementation files under `rules/`.
fn is_config_module_path(path: &Path) -> bool {
    let components: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();

    if components.iter().any(|c| c == "rules") {
        return false;
    }

    if components.iter().any(|c| {
        matches!(
            c.as_str(),
            "config"
                | "configs"
                | "configuration"
                | "settings"
                | "manifest"
                | "manifests"
                | "metadata"
                | "secret"
                | "secrets"
        )
    }) {
        return true;
    }

    let Some(stem) = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
    else {
        return false;
    };

    matches!(
        stem.as_str(),
        "config"
            | "configs"
            | "configuration"
            | "settings"
            | "manifest"
            | "manifests"
            | "metadata"
            | "secret"
            | "secrets"
    ) || stem.starts_with("config_")
        || stem.ends_with("_config")
        || stem.ends_with("_configs")
        || stem.starts_with("settings_")
        || stem.ends_with("_settings")
        || stem.starts_with("manifest_")
        || stem.ends_with("_manifest")
        || stem.ends_with("_manifests")
        || stem.starts_with("metadata_")
        || stem.ends_with("_metadata")
        || stem.starts_with("secret_")
        || stem.ends_with("_secret")
        || stem.starts_with("secrets_")
        || stem.ends_with("_secrets")
}

/// Returns true if the file path corresponds to a dedicated tool or command-adapter module,
/// where structs represent external tool wrappers or sessions rather than configuration models.
fn is_tool_module_path(path: &Path) -> bool {
    let components: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();

    if components.iter().any(|c| c == "rules") {
        return false;
    }

    if components
        .iter()
        .any(|c| matches!(c.as_str(), "tool" | "tools"))
    {
        return true;
    }

    let Some(stem) = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
    else {
        return false;
    };

    matches!(stem.as_str(), "tool" | "tools")
        || stem.starts_with("tool_")
        || stem.ends_with("_tool")
        || stem.ends_with("_tools")
}

fn has_non_empty_named_fields(item_struct: &syn::ItemStruct) -> bool {
    matches!(&item_struct.fields, syn::Fields::Named(f) if !f.named.is_empty())
}

fn is_config_mod_name(raw_name: &str) -> bool {
    let mod_name = raw_name.to_ascii_lowercase();
    matches!(
        mod_name.as_str(),
        "config"
            | "configs"
            | "configuration"
            | "settings"
            | "manifest"
            | "manifests"
            | "metadata"
            | "secret"
            | "secrets"
    ) || mod_name.ends_with("_config")
        || mod_name.ends_with("_settings")
        || mod_name.ends_with("_manifest")
        || mod_name.ends_with("_metadata")
        || mod_name.ends_with("_secret")
        || mod_name.ends_with("_secrets")
}

fn is_root_config_struct(
    item_struct: &syn::ItemStruct,
    struct_name: &str,
    in_config_context: bool,
    loader_structs: &HashSet<String>,
) -> bool {
    let has_config_attrs = has_configuration_attribute(&item_struct.attrs);
    let has_config_loader = loader_structs.contains(struct_name);
    let is_explicit_config_synonym = is_explicit_config_synonym_name(struct_name)
        && (in_config_context
            || derives_any(&item_struct.attrs, &["Deserialize", "Serialize", "Default"]));

    in_config_context || has_config_attrs || has_config_loader || is_explicit_config_synonym
}

/// Visitor that inspects struct definitions and enforces `<Subject>Config`, `<Subject>Manifest`,
/// or `<Subject>Metadata` naming for configuration structs.
#[derive(WithTestScope)]
struct ConfigStructNamingVisitor<'a> {
    ctx: &'a LintContext<'a>,
    diagnostics: Vec<ConfigStructNamingDiagnostic>,
    test_scope: TestScope,
    in_config_file: bool,
    config_mod_depth: usize,
    loader_structs: HashSet<String>,
    nested_config_structs: HashSet<String>,
}

impl<'ast> Visit<'ast> for ConfigStructNamingVisitor<'_> {
    fn visit_item_mod(&mut self, item_mod: &'ast syn::ItemMod) {
        let is_config_mod = is_config_mod_name(&item_mod.ident.to_string());

        if is_config_mod {
            self.config_mod_depth += 1;
        }

        self.with_test_mod(&item_mod.attrs, |this| {
            visit::visit_item_mod(this, item_mod);
        });

        if is_config_mod {
            self.config_mod_depth = self.config_mod_depth.saturating_sub(1);
        }
    }

    fn visit_item_struct(&mut self, item_struct: &'ast syn::ItemStruct) {
        if !self.test_scope.is_in_test()
            && !has_suppression_attribute(&item_struct.attrs, "config_struct_naming")
        {
            self.check_struct_config_naming(item_struct);
        }

        visit::visit_item_struct(self, item_struct);
    }
}

impl ConfigStructNamingVisitor<'_> {
    fn check_struct_config_naming(&mut self, item_struct: &syn::ItemStruct) {
        if derives_clap(&item_struct.attrs) || !has_non_empty_named_fields(item_struct) {
            return;
        }

        let struct_name = item_struct.ident.to_string();
        if is_exempt_infrastructure_struct(&struct_name) {
            return;
        }

        let in_config_context = self.in_config_file || self.config_mod_depth > 0;
        let represents_config = is_root_config_struct(
            item_struct,
            &struct_name,
            in_config_context,
            &self.loader_structs,
        ) || self.nested_config_structs.contains(&struct_name);

        if !represents_config || is_valid_config_struct_name(&struct_name) {
            return;
        }

        let suggested_name = suggest_config_struct_name(&struct_name);
        let span = self.ctx.to_span(item_struct.ident.span());

        self.diagnostics.push(ConfigStructNamingDiagnostic {
            struct_name,
            suggested_name,
            span,
        });
    }
}

/// Checks whether a struct name satisfies `<Subject>Config`, `<Subject>Manifest`, `<Subject>Metadata`,
/// or `<Subject>Secrets` (with a non-empty `<Subject>` prefix).
fn is_valid_config_struct_name(name: &str) -> bool {
    ["Config", "Manifest", "Metadata", "Secrets"]
        .iter()
        .any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|prefix| !prefix.is_empty())
        })
}

/// Checks whether a struct has explicit configuration framework attributes (`#[config(...)]`, `#[envconfig(...)]`, `#[confique(...)]`, `#[config_file(...)]`, `#[config_section(...)]`, or `#[derive(ConfigFile)]`).
fn has_configuration_attribute(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|attr| {
        path_ends_with_ident(attr.path(), "config")
            || path_ends_with_ident(attr.path(), "envconfig")
            || path_ends_with_ident(attr.path(), "confique")
            || path_ends_with_ident(attr.path(), "config_file")
            || path_ends_with_ident(attr.path(), "config_section")
    }) || derives_any(attrs, &["Envconfig", "Confique", "Config", "ConfigFile"])
}

/// Returns true if the struct name uses an unambiguous configuration-synonym suffix (`*Settings`, `*Configuration`, `Configuration`, `Settings`, or bare `Config`, `Manifest`, `Metadata`, `Secrets`).
fn is_explicit_config_synonym_name(name: &str) -> bool {
    matches!(
        name,
        "Configuration" | "Settings" | "Config" | "Manifest" | "Metadata" | "Secrets"
    ) || name.ends_with("Settings")
        || name.ends_with("Configuration")
        || name.ends_with("ConfigOptions")
        || name.ends_with("ConfigParameters")
        || name.ends_with("ConfigParams")
}

/// Returns true if the struct name represents a non-config helper/infrastructure type inside a config module.
fn is_exempt_infrastructure_struct(name: &str) -> bool {
    const EXEMPT_SUFFIXES: &[&str] = &[
        "Error",
        "Visitor",
        "Builder",
        "Guard",
        "Rule",
        "Loader",
        "Context",
        "Scope",
        "Summary",
        "Report",
        "Span",
        "Diagnostic",
    ];
    EXEMPT_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
}

/// Produces a suggested `<Subject>Config`, `<Subject>Manifest`, `<Subject>Metadata`, or `<Subject>Secrets` replacement identifier for a non-compliant config struct name.
fn suggest_config_struct_name(name: &str) -> String {
    for suffix in &[
        "Configuration",
        "ConfigOptions",
        "ConfigParameters",
        "ConfigParams",
        "Settings",
        "Options",
        "Parameters",
        "Params",
    ] {
        if let Some(prefix) = name.strip_suffix(suffix)
            && !prefix.is_empty()
        {
            return format!("{prefix}Config");
        }
    }

    if name == "Manifest" {
        return "AppManifest".to_string();
    }

    if name == "Metadata" {
        return "AppMetadata".to_string();
    }

    if name == "Secrets" {
        return "AppSecrets".to_string();
    }

    if matches!(
        name,
        "Config" | "Configuration" | "Settings" | "Options" | "Parameters" | "Params"
    ) {
        return "AppConfig".to_string();
    }

    format!("{name}Config")
}

/// Diagnostic emitted by `purist::config_struct_naming`.
#[purist_derive::rule_diagnostic]
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, miette::Diagnostic)]
#[error(
    "Configuration struct '{struct_name}' does not follow the '<Subject>Config', '<Subject>Manifest', '<Subject>Metadata', or '<Subject>Secrets' naming convention. Rename it to '{suggested_name}'."
)]
#[diagnostic(help("Rename configuration struct '{struct_name}' to '{suggested_name}'."))]
pub struct ConfigStructNamingDiagnostic {
    pub struct_name: String,
    pub suggested_name: String,
    pub span: Span,
}

#[cfg(test)]
mod tests;
