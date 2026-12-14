//! First-pass AST collectors for [`super::ConfigStructNamingRule`].
//!
//! Identifies configuration loader structs (`from_env`, `toml::from_str`, `serde_json::from_str`,
//! `ConfigFile::config_file_path`) and local structs transitively referenced as nested
//! configuration sections.

use super::{
    has_non_empty_named_fields, is_config_mod_name, is_exempt_infrastructure_struct,
    is_explicit_config_synonym_name, is_root_config_struct,
};
use crate::checkers::check_call_matches_path;
use crate::rules::common::{TestScope, WithTestScope, extract_type_ident, path_ends_with_ident};
use crate::scopes::{TypeScope, WithTypeScope, derives_clap};
use std::collections::{HashMap, HashSet, VecDeque};
use syn::visit::{self, Visit};

/// First-pass collector identifying passive configuration structs whose `impl` blocks define
/// configuration loader methods (e.g. `from_env`, `load_config`), deserialize `Self` via
/// `toml::from_str` / `serde_json::from_str` / `ConfigFile::config_file_path()`, or read
/// environment variables via `std::env::var`, while excluding active behavioral/service structs.
#[derive(Default, WithTypeScope)]
pub(super) struct ConfigLoaderCollector {
    type_scope: TypeScope,
    loader_structs: HashSet<String>,
    behavioral_structs: HashSet<String>,
}

impl ConfigLoaderCollector {
    /// Collects struct names that act as configuration loaders in non-tool files.
    pub(super) fn collect_for_file(file: &syn::File, in_tool_file: bool) -> HashSet<String> {
        if in_tool_file {
            return HashSet::new();
        }
        let mut collector = Self::default();
        collector.visit_file(file);
        collector
            .loader_structs
            .into_iter()
            .filter(|name| !collector.behavioral_structs.contains(name))
            .collect()
    }
}

impl<'ast> Visit<'ast> for ConfigLoaderCollector {
    fn visit_item_impl(&mut self, item_impl: &'ast syn::ItemImpl) {
        if let Some((path, _)) = &item_impl.trait_ {
            if path_ends_with_ident(path, "ConfigFile")
                && let Some(ident) = extract_type_ident(&item_impl.self_ty)
            {
                self.loader_structs.insert(ident.to_string());
            }
            visit::visit_item_impl(self, item_impl);
        } else if let Some(ident) = extract_type_ident(&item_impl.self_ty) {
            self.with_type_impl(ident.to_string(), |this| {
                visit::visit_item_impl(this, item_impl);
            });
        } else {
            visit::visit_item_impl(self, item_impl);
        }
    }

    fn visit_impl_item_fn(&mut self, impl_fn: &'ast syn::ImplItemFn) {
        if let Some(struct_name) = self.type_scope.current_impl_name() {
            let fn_name = impl_fn.sig.ident.to_string();
            let is_deserializing_loader =
                returns_self_or_wrapped_self(&impl_fn.sig.output, struct_name)
                    && ConfigLoaderBodyVisitor::has_loader_call(&impl_fn.block);
            if is_config_loader_fn_name(&fn_name) || is_deserializing_loader {
                self.loader_structs.insert(struct_name.to_string());
            } else if impl_fn.sig.receiver().is_some() && !is_config_like_struct_name(struct_name) {
                self.behavioral_structs.insert(struct_name.to_string());
            }
        }
        visit::visit_impl_item_fn(self, impl_fn);
    }

    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        if let Some(struct_name) = self.type_scope.current_impl_name() {
            const ENV_TARGETS: &[&[&str]] = &[&["env", "var"], &["env", "var_os"]];
            if check_call_matches_path(call, ENV_TARGETS) {
                self.loader_structs.insert(struct_name.to_string());
            }
        }
        visit::visit_expr_call(self, call);
    }
}

/// Visitor scanning a loader method body for deserialization or `ConfigFile::config_file_path` calls.
#[derive(Default)]
struct ConfigLoaderBodyVisitor {
    found_loader_call: bool,
}

impl ConfigLoaderBodyVisitor {
    fn has_loader_call(block: &syn::Block) -> bool {
        let mut visitor = Self::default();
        visitor.visit_block(block);
        visitor.found_loader_call
    }
}

impl<'ast> Visit<'ast> for ConfigLoaderBodyVisitor {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        const LOADER_TARGETS: &[&[&str]] = &[
            &["toml", "from_str"],
            &["serde_json", "from_str"],
            &["serde_json", "from_reader"],
            &["serde_json", "from_slice"],
            &["serde_yaml", "from_str"],
            &["serde_yaml", "from_reader"],
            &["ConfigFile", "config_file_path"],
        ];
        let is_config_file_path = matches!(
            &*call.func,
            syn::Expr::Path(expr_path) if path_ends_with_ident(&expr_path.path, "config_file_path")
        );
        if is_config_file_path || check_call_matches_path(call, LOADER_TARGETS) {
            self.found_loader_call = true;
        }
        if !self.found_loader_call {
            visit::visit_expr_call(self, call);
        }
    }
}

/// Returns true if an associated function name indicates a configuration loader entrypoint.
fn is_config_loader_fn_name(name: &str) -> bool {
    matches!(
        name,
        "from_env"
            | "load_config"
            | "from_config_file"
            | "from_manifest"
            | "from_manifest_content"
            | "from_manifest_file"
            | "from_metadata"
            | "from_metadata_file"
    )
}

/// Returns true if a struct name uses a configuration, settings, manifest, metadata, or options/parameters suffix.
fn is_config_like_struct_name(name: &str) -> bool {
    is_explicit_config_synonym_name(name)
        || matches!(name, "Options" | "Parameters" | "Params")
        || name.ends_with("Options")
        || name.ends_with("Parameters")
        || name.ends_with("Params")
        || name.ends_with("Env")
}

/// Returns true if a return type is `Self`, `StructName`, or `Result`/`Option` wrapping it.
fn returns_self_or_wrapped_self(output: &syn::ReturnType, struct_name: &str) -> bool {
    let syn::ReturnType::Type(_, ty) = output else {
        return false;
    };
    is_self_or_wrapped_self_type(ty, struct_name)
}

fn is_self_or_wrapped_self_type(ty: &syn::Type, struct_name: &str) -> bool {
    let syn::Type::Path(type_path) = ty else {
        return false;
    };
    let Some(segment) = type_path.path.segments.last() else {
        return false;
    };
    if segment.ident == "Self" || segment.ident == struct_name {
        return true;
    }
    if (segment.ident == "Result" || segment.ident == "Option")
        && let syn::PathArguments::AngleBracketed(args) = &segment.arguments
        && let Some(syn::GenericArgument::Type(inner_ty)) = args.args.first()
    {
        return is_self_or_wrapped_self_type(inner_ty, struct_name);
    }
    false
}

/// Collects local struct names transitively referenced as field types of configuration structs.
#[derive(WithTestScope, WithTypeScope)]
pub(super) struct NestedConfigSectionCollector<'a> {
    test_scope: TestScope,
    type_scope: TypeScope,
    in_config_file: bool,
    config_mod_depth: usize,
    loader_structs: &'a HashSet<String>,
    local_structs: HashSet<String>,
    root_config_structs: HashSet<String>,
    struct_field_types: HashMap<String, Vec<String>>,
}

impl<'a> NestedConfigSectionCollector<'a> {
    pub(super) fn collect_for_file(
        file: &syn::File,
        in_config_file: bool,
        loader_structs: &'a HashSet<String>,
    ) -> HashSet<String> {
        let mut collector = Self {
            test_scope: TestScope::new(false),
            type_scope: TypeScope::new(),
            in_config_file,
            config_mod_depth: 0,
            loader_structs,
            local_structs: HashSet::new(),
            root_config_structs: HashSet::new(),
            struct_field_types: HashMap::new(),
        };
        collector.visit_file(file);

        let mut nested = HashSet::new();
        let mut queue: VecDeque<String> = collector.root_config_structs.into_iter().collect();
        let mut visited: HashSet<String> = queue.iter().cloned().collect();

        while let Some(current) = queue.pop_front() {
            let Some(referenced) = collector.struct_field_types.get(&current) else {
                continue;
            };
            for target in referenced {
                if collector.local_structs.contains(target) && visited.insert(target.clone()) {
                    nested.insert(target.clone());
                    queue.push_back(target.clone());
                }
            }
        }

        nested
    }
}

impl<'ast> Visit<'ast> for NestedConfigSectionCollector<'_> {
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
        if self.test_scope.is_in_test()
            || derives_clap(&item_struct.attrs)
            || !has_non_empty_named_fields(item_struct)
        {
            return;
        }

        let struct_name = item_struct.ident.to_string();
        if is_exempt_infrastructure_struct(&struct_name) {
            return;
        }

        self.local_structs.insert(struct_name.clone());
        let in_config_context = self.in_config_file || self.config_mod_depth > 0;
        if is_root_config_struct(
            item_struct,
            &struct_name,
            in_config_context,
            self.loader_structs,
        ) {
            self.root_config_structs.insert(struct_name);
        }

        self.with_type_struct(&item_struct.ident, |this| {
            visit::visit_item_struct(this, item_struct);
        });
    }

    fn visit_field(&mut self, field: &'ast syn::Field) {
        if !self.test_scope.is_in_test()
            && let Some(owner) = self.type_scope.current_struct_name().map(str::to_string)
        {
            let entry = self.struct_field_types.entry(owner).or_default();
            collect_referenced_type_idents(&field.ty, entry);
        }
        visit::visit_field(self, field);
    }
}

/// Recursively collects referenced type identifier names from a field type expression.
fn collect_referenced_type_idents(ty: &syn::Type, out: &mut Vec<String>) {
    match ty {
        syn::Type::Path(type_path) => collect_path_type_idents(type_path, out),
        syn::Type::Reference(type_ref) => collect_referenced_type_idents(&type_ref.elem, out),
        syn::Type::Slice(type_slice) => collect_referenced_type_idents(&type_slice.elem, out),
        syn::Type::Array(type_array) => collect_referenced_type_idents(&type_array.elem, out),
        syn::Type::Paren(type_paren) => collect_referenced_type_idents(&type_paren.elem, out),
        syn::Type::Group(type_group) => collect_referenced_type_idents(&type_group.elem, out),
        syn::Type::Tuple(type_tuple) => {
            for elem in &type_tuple.elems {
                collect_referenced_type_idents(elem, out);
            }
        }
        _ => {}
    }
}

fn collect_path_type_idents(type_path: &syn::TypePath, out: &mut Vec<String>) {
    let Some(segment) = type_path.path.segments.last() else {
        return;
    };
    out.push(segment.ident.to_string());
    let syn::PathArguments::AngleBracketed(args) = &segment.arguments else {
        return;
    };
    for arg in &args.args {
        if let syn::GenericArgument::Type(inner_ty) = arg {
            collect_referenced_type_idents(inner_ty, out);
        }
    }
}
