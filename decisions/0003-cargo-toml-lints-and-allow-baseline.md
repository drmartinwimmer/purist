# 0003: `Cargo.toml`-Native Configuration and `--allow` Baseline

## Status

Accepted

## Context

Introducing a strict, opinionated linter with dozens of architectural and hygiene rules to an existing Rust codebase faces two adoption barriers:

1. **Configuration sprawl**: Adding yet another top-level dotfile (`purist.toml`, `.purist.yml`, etc.) fragments project configuration when Cargo already provides a standardized `[lints]` table for `rustc` and `clippy`.
2. **All-or-nothing onboarding friction**: Failing CI immediately on dozens of pre-existing violations discourages teams from enabling the linter until a large upfront refactoring is finished.

## Decision

1. **`Cargo.toml` as the single configuration source**: Configure Purist rule levels (`allow`, `warn`, `deny`, `forbid`) directly in `[lints.purist]` or `[workspace.lints.purist]` (as well as `[package.metadata.purist]` / `[workspace.metadata.purist]` for rule-specific thresholds and metadata-nested lints), supporting Cargo's `[lints] workspace = true` inheritance.
2. **Automated baselining via `--allow`**: Provide `purist --allow`, which runs the full analysis and updates the appropriate `Cargo.toml` (crate manifest or workspace root when inheriting workspace lints) using format-preserving `toml_edit` edits, setting every triggered rule to `"allow"` while leaving compliant rules active at their default severity.

## Consequences

### Positive

- **Zero extra config files**: Purist configuration sits alongside `[lints.clippy]` in `Cargo.toml`, matching Rust ecosystem conventions.
- **Format-preserving updates**: Using `toml_edit` preserves comments, key ordering, inline tables, and rule-specific threshold options when `--allow` updates a manifest.
- **Incremental quality paydown**: Teams can lock Purist into CI on day one (preventing regressions in compliant areas) and re-enable baseline-allowed rules one by one.

### Negative / Trade-offs

- Because Cargo warns on unknown `[lints.<tool>]` tables in some tooling configurations unless configured or placed under `metadata`, Purist supports both `[lints.purist]` and `[package.metadata.purist.lints]` / `[workspace.metadata.purist.lints]`, slightly increasing manifest-parsing surface area.
- `--allow` operates at rule granularity in `Cargo.toml` rather than per-occurrence baselines; fine-grained exceptions continue to use in-code suppressions.
