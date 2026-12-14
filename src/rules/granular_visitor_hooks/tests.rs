use super::*;
use crate::diagnostics::Severity;
use googletest::prelude::*;
use miette::Diagnostic;
use std::path::Path;

#[googletest::test]
fn for_loop_over_struct_fields_in_visit_item_struct_is_flagged()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::visit::Visit;

struct StructVisitor;

impl<'ast> Visit<'ast> for StructVisitor {
    fn visit_item_struct(&mut self, item_struct: &'ast syn::ItemStruct) {
        for field in &item_struct.fields {
            println!("field");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.code().map(|c| c.to_string()).unwrap_or_default(),
        eq("purist::granular_visitor_hooks")
    );
    assert_that!(
        diag.severity().unwrap_or(Severity::Warning),
        eq(Severity::Warning)
    );
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over struct fields in 'visit_item_struct'")
    );
    Ok(())
}

#[googletest::test]
fn for_loop_over_enum_variants_in_visit_item_enum_is_flagged()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::visit::Visit;

struct EnumVisitor;

impl<'ast> Visit<'ast> for EnumVisitor {
    fn visit_item_enum(&mut self, item_enum: &'ast syn::ItemEnum) {
        for variant in &item_enum.variants {
            println!("variant");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    Ok(())
}

#[googletest::test]
fn for_loop_over_match_arms_in_visit_expr_match_is_flagged()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::visit::Visit;

struct MatchVisitor;

impl<'ast> Visit<'ast> for MatchVisitor {
    fn visit_expr_match(&mut self, expr_match: &'ast syn::ExprMatch) {
        for arm in &expr_match.arms {
            println!("arm");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    Ok(())
}

#[googletest::test]
fn for_loop_over_file_items_in_visit_file_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::visit::Visit;

struct FileVisitor;

impl<'ast> Visit<'ast> for FileVisitor {
    fn visit_file(&mut self, file: &'ast syn::File) {
        for item in &file.items {
            println!("item");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over file items in 'visit_file'")
    );
    Ok(())
}

#[googletest::test]
fn for_loop_over_file_items_in_root_checker_is_permitted() -> Result<(), Box<dyn std::error::Error>>
{
    let source = r#"
struct RootChecker;

impl RootChecker {
    fn check_file(&self, file: &syn::File) {
        for item in &file.items {
            if let syn::Item::Mod(m) = item {
                println!("{}", m.ident);
            }
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn flag_for_loop_over_file_items_with_multi_variant_match_outside_visit()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
struct Indexer;

impl Indexer {
    fn index_file(&self, file: &syn::File) {
        for item in &file.items {
            match item {
                syn::Item::Struct(s) => println!("{}", s.ident),
                syn::Item::Enum(e) => println!("{}", e.ident),
                _ => {}
            }
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over file items in 'index_file'")
    );
    Ok(())
}

#[googletest::test]
fn granular_hook_visit_field_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::visit::{self, Visit};

struct CleanVisitor;

impl<'ast> Visit<'ast> for CleanVisitor {
    fn visit_field(&mut self, field: &'ast syn::Field) {
        println!("field");
        visit::visit_field(self, field);
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn loop_in_non_visitor_struct_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
struct Formatter;

impl Formatter {
    fn format_fields(&self, fields: &[syn::Field]) {
        for field in fields {
            println!("field");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn suppressed_iteration_in_visitor_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::visit::Visit;

struct SuppressedVisitor;

impl<'ast> Visit<'ast> for SuppressedVisitor {
    #[expect(purist::granular_visitor_hooks, reason = "Legacy bulk field inspection")]
    fn visit_item_struct(&mut self, item_struct: &'ast syn::ItemStruct) {
        for field in &item_struct.fields {
            println!("field");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn manual_struct_fields_loop_in_check_file_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::Item;

struct CustomRule;

impl CustomRule {
    fn check_file(&self, file: &syn::File) {
        for item in &file.items {
            if let Item::Struct(item_struct) = item {
                for field in &item_struct.fields {
                    println!("field");
                }
            }
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected struct fields diagnostic")?;
    assert_that!(
        diag.code().map(|c| c.to_string()).unwrap_or_default(),
        eq("purist::granular_visitor_hooks")
    );
    assert_that!(
        diag.severity().unwrap_or(Severity::Warning),
        eq(Severity::Warning)
    );
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over struct fields in 'check_file'")
    );
    Ok(())
}

#[googletest::test]
fn manual_enum_variants_loop_in_helper_fn_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
fn validate_enum_variants(item_enum: &syn::ItemEnum) {
    for variant in &item_enum.variants {
        println!("variant");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over enum variants in 'validate_enum_variants'")
    );
    Ok(())
}

#[googletest::test]
fn manual_match_arms_loop_in_helper_fn_is_flagged() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
fn validate_match_arms(expr_match: &syn::ExprMatch) {
    for arm in &expr_match.arms {
        println!("arm");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over match arms in 'validate_match_arms'")
    );
    Ok(())
}

#[googletest::test]
fn for_each_over_struct_fields_in_non_visitor_is_flagged() -> Result<(), Box<dyn std::error::Error>>
{
    let source = r#"
fn inspect_struct(item_struct: &syn::ItemStruct) {
    item_struct.fields.iter().for_each(|f| {
        println!("field");
    });
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    Ok(())
}

#[googletest::test]
fn loop_over_non_ast_struct_fields_in_function_is_permitted()
-> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
struct Canvas {
    fields: Vec<String>,
}

fn render(canvas: &Canvas) {
    for field in &canvas.fields {
        println!("{field}");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn suppressed_non_visitor_loop_is_permitted() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
#[expect(purist::granular_visitor_hooks, reason = "Legacy non-visitor traversal")]
fn inspect_struct(item_struct: &syn::ItemStruct) {
    for field in &item_struct.fields {
        println!("field");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}

#[googletest::test]
fn flag_destructured_named_fields_loop() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::Fields;

fn inspect_struct(item_struct: &syn::ItemStruct) {
    let Fields::Named(ref named_fields) = item_struct.fields else {
        return;
    };
    for field in &named_fields.named {
        println!("{field:?}");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over struct fields in 'inspect_struct'")
    );
    assert_that!(diag.to_string(), contains_substring("visit_field"));
    Ok(())
}

#[googletest::test]
fn flag_destructured_unnamed_fields_loop() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
use syn::Fields;

fn inspect_tuple_struct(s: &syn::ItemStruct) {
    if let Fields::Unnamed(unnamed) = &s.fields {
        for field in &unnamed.unnamed {
            println!("{field:?}");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(diag.to_string(), contains_substring("visit_field"));
    Ok(())
}

#[googletest::test]
fn flag_manual_impl_items_loop() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
fn inspect_impl(item_impl: &syn::ItemImpl) {
    for impl_item in &item_impl.items {
        println!("{impl_item:?}");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over impl items in 'inspect_impl'")
    );
    assert_that!(diag.to_string(), contains_substring("visit_impl_item"));
    Ok(())
}

#[googletest::test]
fn flag_manual_trait_items_loop() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
fn inspect_trait(item: &syn::ItemTrait) {
    for trait_item in &item.items {
        println!("{trait_item:?}");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over trait items in 'inspect_trait'")
    );
    assert_that!(diag.to_string(), contains_substring("visit_trait_item"));
    Ok(())
}

#[googletest::test]
fn flag_manual_inline_mod_content_items_loop() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
fn inspect_mod(item_mod: &syn::ItemMod) {
    if let Some((_, ref mod_items)) = item_mod.content {
        for nested in mod_items {
            println!("{nested:?}");
        }
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.len(), eq(1));
    let diag = diags.first().ok_or("expected diagnostic")?;
    assert_that!(
        diag.to_string(),
        contains_substring("Manual iteration over inline module items in 'inspect_mod'")
    );
    assert_that!(diag.to_string(), contains_substring("visit_item_mod"));
    Ok(())
}

#[googletest::test]
fn permit_non_ast_named_and_items_loops() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
struct Catalog {
    named: Vec<String>,
    items: Vec<String>,
}

fn summarize(catalog: &Catalog) {
    for name in &catalog.named {
        println!("{name}");
    }
    for item in &catalog.items {
        println!("{item}");
    }
}
"#;
    let ctx = LintContext::new(Path::new("src/lib.rs"), source);
    let ast = syn::parse_file(source)?;
    let diags = GranularVisitorHooksRule.check_file(&ctx, &ast);

    assert_that!(diags.is_empty(), is_true());
    Ok(())
}
