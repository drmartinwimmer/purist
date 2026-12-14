# 0002: Strict Cargo Manifest Target Discovery

## Status

Accepted

## Context

Early iterations of directory-scanning linters often walk an arbitrary directory tree recursively for `*.rs` files and resolve configuration separately per file. In real Rust repositories, directory-crawling fallbacks create several problems:

- Unrelated scratch files, test fixtures, vendored snippets, or non-Cargo subdirectories get linted unintentionally.
- Running without a `Cargo.toml` makes workspace lint inheritance ambiguous.
- Parsing `Cargo.toml` repeatedly per discovered file adds unnecessary I/O and complicates workspace-level warning reporting.

## Decision

1. **Require a Cargo project**: Purist always requires a `Cargo.toml` in the target project directory (defaulting to the current working directory `.`).
2. **Manifest-driven discovery with no fallback**: Project file discovery reads `Cargo.toml` once and collects only Rust files belonging to Cargo targets: the root package, workspace members, nested child crates containing `Cargo.toml`, explicit `[lib]` and `[[bin]]` paths, and standard Cargo target folders (`src/`, `tests/`, `examples/`, `benches/`). Hidden directories and `target/` are excluded, and all discovered paths are verified to stay within the canonical project root.
3. **Single-file `--path` targeting**: The `--path` CLI option accepts only a specific file belonging to an enclosing Cargo project (rejecting directories and files outside the project root).

## Consequences

### Positive

- **Predictable scope**: Purist lints exactly the Rust code managed by Cargo, avoiding spurious failures on unrelated `.rs` files.
- **Consistent configuration**: `Cargo.toml` (including `[lints] workspace = true` inheritance) is loaded once per run, and manifest configuration warnings are emitted once rather than duplicated per file.
- **Clear security/boundary invariant**: Canonical path containment ensures symlinked or parent-relative paths cannot escape the project root.

### Negative / Trade-offs

- Standalone `.rs` scripts outside any Cargo package cannot be linted without a `Cargo.toml`.
- Passing a subdirectory to `--path` is not supported; users run `purist` from the crate/workspace root or pass an individual file via `--path`.
