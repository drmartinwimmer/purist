# 0004: Typed `miette::Diagnostic` API and Unified Rule Registry

## Status

Accepted

## Context

Originally, Purist emitted string-based diagnostics and maintained rule metadata manually in several disconnected places: per-rule source files, `default_rules()`, string rule codes, and `Cargo.toml` configuration parsing. This caused two recurring issues:

- **Registry drift**: Adding a new rule required updating multiple manual lists, leading to real bugs where a rule ran in the engine but was missing from `Cargo.toml` lint configuration.
- **Weakly typed library API**: Downstream library consumers could not inspect or pattern-match structured rule diagnostics without parsing message strings.

## Decision

1. **Concrete `miette::Diagnostic` types per rule**: Every rule defines a public `<RuleName>Diagnostic` struct or enum deriving `thiserror::Error` and `miette::Diagnostic`, flattened into a single top-level `RuleDiagnostic` enum (wrapped by `PuristDiagnostic` alongside `EngineDiagnostic` and severity overrides).
2. **Single-source-of-truth procedural macros (`purist-derive`)**:
   - `#[derive(RuleRegistry)]` on `RuleDiagnostic` automatically generates `RuleId`, `PuristLintsConfig`, and `default_rules()`, verifying 1-to-1 consistency across variant names, `<RuleName>Diagnostic` types, and `<RuleName>Rule` structs at compile time.
   - `#[rule_diagnostic]` on each `<RuleName>Diagnostic` automatically injects `#[diagnostic(code(purist::<rule_name>))]`, default severity, `#[source_code]`/`#[label]` on `span`, `impl Rule for <RuleName>Rule`, and a compile-time assertion verifying that the diagnostic type name matches its module file `src/rules/<rule_name>.rs`.
3. **Decoupled console rendering**: Console output continues to render via `annotate-snippets` and `anstyle-query` (reading metadata through the `miette::Diagnostic` trait) while library callers get full `miette::Diagnostic` interoperability.

## Consequences

### Positive

- **Compile-time consistency**: It is impossible for a built-in rule to have a mismatched file name, diagnostic code, missing `default_rules()` registration, or missing `Cargo.toml` configuration key.
- **Strongly typed diagnostics**: Library consumers can match on concrete `RuleDiagnostic` / `<RuleName>Diagnostic` variants and integrate directly with `miette`.
- **Minimal boilerplate when adding rules**: Registering a new rule only requires creating the rule module and adding one variant to `RuleDiagnostic`.

### Negative / Trade-offs

- Introduces a companion procedural macro crate (`crates/purist-derive`) in the workspace, requiring lockstep versioning and publishing (`linked-versions` in Release Please) and adding compile-time proc-macro dependencies (`heck`, `syn`, `quote`).
- Changing the diagnostic representation was a breaking library API change (shipped in `0.12.0`).
