use super::*;
use googletest::prelude::*;
use miette::Diagnostic;
use std::path::Path;

#[googletest::test]
fn subject_config_structs_in_config_module_are_permitted() -> Result<(), Box<dyn std::error::Error>>
{
    let source = r#"
#[derive(serde::Deserialize)]
pub struct UserConfig {
    pub username: String,
}

#[derive(serde::Deserialize)]
pub struct ProjectConfig {
    pub root: String,
}

#[derive(serde::Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
}
"#;
    let ctx = LintContext::new(Path::new("src/config.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn settings_options_and_parameters_in_config_module_are_flagged()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct DatabaseSettings {
    pub url: String,
}

#[derive(serde::Deserialize)]
pub struct ServerOptions {
    pub port: u16,
}

#[derive(serde::Deserialize)]
pub struct RetryParameters {
    pub max_attempts: u32,
}

#[derive(serde::Deserialize)]
pub struct Profile {
    pub name: String,
}
"#;
    let ctx = LintContext::new(Path::new("src/config.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(4));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    let d2 = diags.get(2).ok_or("expected d2")?;
    let d3 = diags.get(3).ok_or("expected d3")?;
    assert_that!(
        d0.code().map(|c| c.to_string()).unwrap_or_default(),
        eq("purist::config_struct_naming")
    );
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'DatabaseConfig'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'ServerConfig'")
    );
    assert_that!(
        d2.to_string(),
        contains_substring("Rename it to 'RetryConfig'")
    );
    assert_that!(
        d3.to_string(),
        contains_substring("Rename it to 'ProfileConfig'")
    );
    Ok(())
}

#[googletest::test]
fn bare_config_and_configuration_names_are_flagged() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct Config {
    pub debug: bool,
}

#[derive(serde::Deserialize)]
pub struct Configuration {
    pub timeout: u64,
}
"#;
    let ctx = LintContext::new(Path::new("src/settings.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(2));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'AppConfig'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'AppConfig'")
    );
    Ok(())
}

#[googletest::test]
fn non_config_serde_models_outside_config_context_are_permitted()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Serialize, serde::Deserialize)]
pub struct UserSession {
    pub token: String,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct CacheEntry {
    pub key: String,
    pub ttl: u64,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ApiResponse {
    pub status: u16,
}
"#;
    let ctx = LintContext::new(Path::new("src/models/session.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn struct_with_env_loader_or_config_attr_outside_config_file_is_flagged()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
pub struct RuntimeParameters {
    pub endpoint: String,
}

impl RuntimeParameters {
    pub fn from_env() -> Self {
        let endpoint = std::env::var("ENDPOINT").unwrap_or_default();
        Self { endpoint }
    }
}

#[config(prefix = "APP")]
pub struct AppOptions {
    pub workers: usize,
}
"#;
    let ctx = LintContext::new(Path::new("src/runtime.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(2));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'RuntimeConfig'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'AppConfig'")
    );
    Ok(())
}

#[googletest::test]
fn suppressed_config_struct_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[expect(purist::config_struct_naming, reason = "External schema compatibility")]
#[derive(serde::Deserialize)]
pub struct LegacySettings {
    pub enabled: bool,
}
"#;
    let ctx = LintContext::new(Path::new("src/config.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn tool_session_struct_reading_env_or_defining_from_env_is_permitted()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
pub struct Herdr {
    session: String,
    tab_id: Option<String>,
}

impl Herdr {
    pub fn from_env() -> Self {
        let session = std::env::var("HERDR_SESSION").unwrap_or_default();
        let tab_id = std::env::var("HERDR_TAB_ID").ok();
        Self { session, tab_id }
    }

    pub fn from_config(session: String) -> Self {
        Self { session, tab_id: None }
    }

    pub fn is_inside_herdr() -> bool {
        std::env::var("HERDR_AGENT").is_ok()
    }

    pub fn create_tab(&self, name: &str) -> Result<(), String> {
        let _ = (&self.session, &self.tab_id, name);
        Ok(())
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/tools/herdr.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn behavioral_service_struct_with_from_env_outside_config_is_permitted()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
pub struct SessionClient {
    endpoint: String,
}

impl SessionClient {
    pub fn from_env() -> Self {
        let endpoint = std::env::var("SESSION_ENDPOINT").unwrap_or_default();
        Self { endpoint }
    }

    pub fn execute(&self, command: &str) -> String {
        format!("{}:{}", self.endpoint, command)
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/session.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn subject_manifest_and_metadata_structs_in_config_modules_are_permitted()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct PackageManifest {
    pub name: String,
}

#[derive(serde::Deserialize)]
pub struct WorkspaceMetadata {
    pub members: Vec<String>,
}
"#;
    for path in [
        Path::new("src/config.rs"),
        Path::new("src/manifest.rs"),
        Path::new("src/metadata.rs"),
    ] {
        let ctx = LintContext::new(path, source);
        let ast = syn::parse_file(source)?;
        let diags = ConfigStructNamingRule.check_file(&ctx, &ast);
        assert_that!(diags.is_empty(), is_true());
    }
    Ok(())
}

#[googletest::test]
fn bare_manifest_and_metadata_or_unprefixed_structs_in_manifest_and_metadata_modules_are_flagged()
-> Result<(), Box<dyn std::error::Error>> {
    let manifest_source = r#"
#[derive(serde::Deserialize)]
pub struct Manifest {
    pub name: String,
}

#[derive(serde::Deserialize)]
pub struct Dependencies {
    pub items: Vec<String>,
}
"#;
    let manifest_ctx = LintContext::new(Path::new("src/manifest.rs"), manifest_source);
    let manifest_ast = syn::parse_file(manifest_source)?;
    let manifest_diags = ConfigStructNamingRule.check_file(&manifest_ctx, &manifest_ast);

    assert_that!(manifest_diags.len(), eq(2));
    let m0 = manifest_diags.first().ok_or("expected m0")?;
    let m1 = manifest_diags.get(1).ok_or("expected m1")?;
    assert_that!(
        m0.to_string(),
        contains_substring("Rename it to 'AppManifest'")
    );
    assert_that!(
        m1.to_string(),
        contains_substring("Rename it to 'DependenciesConfig'")
    );

    let metadata_source = r#"
#[derive(serde::Deserialize)]
pub struct Metadata {
    pub version: String,
}
"#;
    let metadata_ctx = LintContext::new(Path::new("src/metadata.rs"), metadata_source);
    let metadata_ast = syn::parse_file(metadata_source)?;
    let metadata_diags = ConfigStructNamingRule.check_file(&metadata_ctx, &metadata_ast);

    assert_that!(metadata_diags.len(), eq(1));
    let md0 = metadata_diags.first().ok_or("expected md0")?;
    assert_that!(
        md0.to_string(),
        contains_substring("Rename it to 'AppMetadata'")
    );
    Ok(())
}

#[googletest::test]
fn permit_subject_secrets_structs_in_config_and_secrets_modules()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct MarketfeedSecrets {
    pub api_key: Option<String>,
}

impl MarketfeedSecrets {
    pub fn from_env() -> Self {
        let api_key = std::env::var("API_KEY").ok();
        Self { api_key }
    }
}
"#;
    for path in [
        Path::new("src/config.rs"),
        Path::new("src/secrets.rs"),
        Path::new("src/app_secrets.rs"),
        Path::new("src/secret/mod.rs"),
    ] {
        let ctx = LintContext::new(path, source);
        let ast = syn::parse_file(source)?;
        let diags = ConfigStructNamingRule.check_file(&ctx, &ast);
        assert_that!(diags.is_empty(), is_true());
    }
    Ok(())
}

#[googletest::test]
fn flag_bare_secrets_and_non_compliant_structs_in_secrets_module()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct Secrets {
    pub api_key: String,
}

#[derive(serde::Deserialize)]
pub struct ApiCredentials {
    pub token: String,
}
"#;
    let ctx = LintContext::new(Path::new("src/secrets.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(2));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'AppSecrets'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'ApiCredentialsConfig'")
    );
    Ok(())
}

#[googletest::test]
fn flag_bare_secrets_struct_outside_secrets_module() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct Secrets {
    pub api_key: String,
}
"#;
    let ctx = LintContext::new(Path::new("src/auth.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let d0 = diags.first().ok_or("expected d0")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'AppSecrets'")
    );
    Ok(())
}

#[googletest::test]
fn flag_non_compliant_struct_in_inline_secrets_module() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
mod secrets {
    pub struct Credentials {
        pub token: String,
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let d0 = diags.first().ok_or("expected d0")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'CredentialsConfig'")
    );
    Ok(())
}

#[googletest::test]
fn flag_config_file_derive_and_section_attributes() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(Debug, Default, Deserialize, ConfigFile)]
#[config_file("app.toml")]
pub struct AppLayout {
    pub name: String,
}

#[config_section("server")]
pub struct ServerSection {
    pub port: u16,
}
"#;
    let ctx = LintContext::new(Path::new("src/layout.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(2));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'AppLayoutConfig'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'ServerSectionConfig'")
    );
    Ok(())
}

#[googletest::test]
fn flag_nested_config_section_structs_transitively() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(Debug, Default, Deserialize, ConfigFile)]
#[config_file("Cargo.toml")]
struct CargoManifest {
    package: Option<CargoPackageSection>,
    cache: CacheConfig,
}

#[derive(Debug, Default, Deserialize)]
struct CargoPackageSection {
    registry: Vec<RegistryTarget>,
}

#[derive(Debug, Default, Deserialize)]
struct RegistryTarget {
    url: String,
}

#[derive(Debug, Default, Deserialize)]
struct CacheConfig {
    enabled: bool,
}

#[derive(Debug, Default, Deserialize)]
struct UnrelatedPayload {
    id: u64,
}
"#;
    let ctx = LintContext::new(Path::new("src/workspace.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(2));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'CargoPackageSectionConfig'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'RegistryTargetConfig'")
    );
    Ok(())
}

#[googletest::test]
fn flag_self_returning_deserializing_loader_methods() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[derive(serde::Deserialize)]
pub struct CrateLayout {
    pub name: String,
}

impl CrateLayout {
    pub fn from_crate_root(root: &std::path::Path) -> Result<Self, std::io::Error> {
        let path = root.join(ConfigFile::config_file_path());
        let raw = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&raw).unwrap())
    }
}

#[derive(serde::Deserialize)]
pub struct JsonLayout {
    pub endpoint: String,
}

impl JsonLayout {
    pub fn load_from_str(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/loader.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = ConfigStructNamingRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(2));
    let d0 = diags.first().ok_or("expected d0")?;
    let d1 = diags.get(1).ok_or("expected d1")?;
    assert_that!(
        d0.to_string(),
        contains_substring("Rename it to 'CrateLayoutConfig'")
    );
    assert_that!(
        d1.to_string(),
        contains_substring("Rename it to 'JsonLayoutConfig'")
    );
    Ok(())
}
