# 0006: Minimal Public Library Facade Tracked by `API.md`

## Status

Accepted

## Context

`purist` is distributed both as a standalone CLI binary and as a Rust library crate consumed by downstream tools (such as umbrella code-review runners). Without deliberate boundary enforcement, internal modules — individual rule structs, AST scope trackers, reusable AST checkers, Cargo manifest parsers, and test helper constructors — easily leak into the public API, creating accidental SemVer commitments and making internal refactoring costly.

## Decision

1. **Private implementation modules with a thin crate-root facade**: Keep all submodules in `src/lib.rs` private (`mod ...`) and selectively `pub use` only the minimal public surface needed by callers:
   - Execution entry points: `PuristEngine`, `PuristCommand`, `PuristError`.
   - Diagnostic model: `Diagnostic`, `Severity`, `Span`, `PuristDiagnostic`, `RuleDiagnostic`, `EngineDiagnostic`, per-rule `<RuleName>Diagnostic` types, and `DiagnosticReport`.
   - Report rendering: `OutputFormat` and `render_report`.
2. **Automated API manifest verification**: Maintain a generated `API.md` describing the full public library and CLI API, and enforce synchronization in CI via `api-manifest check`.

## Consequences

### Positive

- **Freedom to refactor internals**: Rules, visitors, AST scopes, checkers, manifest loading, and file discovery can be restructured freely without breaking downstream SemVer compatibility.
- **Explicit API review**: Any addition, removal, or signature change to the public library or CLI surface appears directly as a diff in `API.md` during PR review.
- **Consistent with Purist's own hygiene rules**: Enforces `lib_facade_hygiene` on `src/lib.rs`.

### Negative / Trade-offs

- Library consumers cannot register custom external `Rule` implementations or invoke internal AST scopes/checkers directly without an explicit API expansion.
- Intentional public API or CLI flag changes require regenerating `API.md` (`api-manifest dump`) before CI passes.
