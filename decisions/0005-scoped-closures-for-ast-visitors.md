# 0005: Stack-Based Lexical Scopes with RAII Scoped Closures

## Status

Accepted

## Context

Many AST rules depend on lexical context during `syn::visit::Visit` traversal — for example, whether the visitor is inside a `#[cfg(test)]` module or `#[test]` function, inside a `clap` command struct, inside a `struct`/`enum`/`impl` block, at a given control-flow nesting depth, or inside a suppressed item.

Tracking this state via raw `bool` flags, `usize` counters, or manual `push`/`pop` pairs across dozens of visitors proved fragile:

- Early returns inside `visit_*` methods can skip cleanup calls and corrupt state for sibling AST nodes.
- Multiple loose boolean fields clutter visitor structs and invite `RefCell` workarounds when state is shared across helpers.
- Purist's own rules (`prefer_scoped_closures`, `no_primitive_flag_clutter`, `no_interior_mutability_in_visitors`, `no_has_trait_prefix`) explicitly discourage those patterns.

## Decision

1. **Dedicated stack-based `*Scope` types**: Encapsulate lexical traversal state in reusable scope types (`TestScope`, `ClapScope`, `TypeScope`, `DepthScope`, `BlockScope`, `MainScope`, `SuppressionScope`) backed by internal `Vec` stacks.
2. **RAII-guarded scoped closures via `With*Scope` traits**: Visitors enter and exit scopes exclusively through closure-taking methods (`with_test_mod`, `with_clap_struct`, `with_type_struct`, `with_depth_step`, etc.) implemented via a `ScopeGuard` RAII drop guard.
3. **Derive macros in `purist-derive`**: Provide `#[derive(WithTestScope)]`, `#[derive(WithClapScope)]`, etc., with disambiguated field attributes (`#[scope]`, `#[scope(test)]`, `#[test_scope]`) so visitors combining multiple scopes require zero manual trait boilerplate.

## Consequences

### Positive

- **Unwind- and early-return-safe state restoration**: Scope state is guaranteed to pop when the closure exits, eliminating state-leak bugs across nested AST nodes.
- **No interior mutability**: Visitors operate purely through `&mut self`, avoiding `RefCell`/`Cell` overhead and runtime borrow panics.
- **Dogfooding**: Every Purist visitor naturally complies with Purist's own architectural and naming rules (`With*` traits, scoped closures, granular visitor hooks, no primitive flag clutter).

### Negative / Trade-offs

- Adds closure nesting inside `visit_*` implementations and requires maintaining the scope derive macros in `crates/purist-derive`.
- Contributors writing new rules must learn Purist's `With*Scope` conventions rather than adding ad-hoc fields to visitors.
