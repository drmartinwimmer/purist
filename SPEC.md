# Purist Specification

## 1. Overview

**Purist** is a fast, opinionated, AST-only static analysis tool and linter for Rust. It is designed to be used **alongside** `rustc`, Clippy, and `rustfmt` — never as a replacement for them.

While Clippy focuses on compiler-integrated correctness, performance, and general Rust idioms, Purist enforces **architectural boundaries, structural hygiene, error-handling discipline, readability, and testing conventions**. It serves both human developers and AI coding agents as an automated, deterministic quality guardrail with millisecond-scale feedback.

## 2. Goals

1. **Instantaneous AST-Only Feedback**: Analyze Rust source files purely from their parsed syntax trees without invoking `rustc`, type checking, or `cargo metadata`, enabling sub-second execution in local editors, pre-commit hooks, CI, and autonomous agent loops.
2. **Opinionated Architectural & Hygiene Enforcement**: Detect structural and stylistic anti-patterns that compiler-integrated linters intentionally omit, across:
   - Encapsulation & architectural boundaries (CLI encapsulation, centralized external command execution, module decomposition, facade hygiene, avoiding empty namespace structs and trivial accessors).
   - Code hygiene & readability (import discipline, avoiding wildcard imports and debug stdout in libraries, affirmative boolean naming, documented lint suppressions, nesting and file-length bounds).
   - Idiomatic Rust patterns (`let ... else`, `Option` combinators, scoped closures, avoiding redundant conversion roundtrips).
   - Robustness & error handling (structured `thiserror` error types, banning `String`/`&str` and `Box<dyn Error>` in production code, isolating environment access, anchored paths, process exit hygiene).
   - Testing hygiene (structured test naming, GoogleTest conventions, RAII temporary directories, avoiding unsuppressed `unsafe` in tests).
3. **Low-Friction Incremental Adoption**: Enable existing repositories to adopt Purist immediately by baselining currently failing rules into `Cargo.toml` (`purist --allow`) and re-enabling them incrementally over time.
4. **Clean CLI & Embeddable Library**: Provide both a zero-configuration standalone `purist` CLI and a minimal, well-typed library facade (`PuristEngine`, `PuristCommand`, structured `miette::Diagnostic` findings, and multi-format report rendering) suitable for embedding in umbrella review tools.
5. **Dogfooding & Self-Compliance**: Purist enforces its own standards on its own codebase with zero violations.

## 3. Non-Goals

- **Not a compiler or Clippy replacement**: Purist does not perform type inference, borrow checking, trait resolution, macro expansion, or cross-file / cross-crate semantic dataflow analysis.
- **No arbitrary directory crawling**: Purist operates strictly on Cargo projects and manifest-defined targets; it does not fall back to scanning arbitrary directories of `.rs` files.
- **No dynamic third-party rule plugin runtime**: Rules are curated, built into the crate, and verified at compile time.
- **No automated code rewriting (yet)**: Purist is a diagnostic static analyzer. The CLI reserves a `--fix` flag as a stub, and rules provide actionable help suggestions rather than mutating source files.

## 4. User-Facing Contract

### 4.1 Discovery & Targeting

- Purist requires a `Cargo.toml` for the analyzed project.
- **Default invocation (`purist`)**: Analyzes the Cargo project in the current working directory (`.`), discovering targets strictly from `Cargo.toml` — including the root package, workspace members, nested child crates, explicit `[lib]` / `[[bin]]` paths, and standard Cargo target directories (`src/`, `tests/`, `examples/`, `benches/`).
- **Single-file invocation (`purist --path <FILE>`)**: Analyzes a single Rust source file located strictly inside an enclosing Cargo project. Directory paths or paths outside the enclosing Cargo project root are rejected as errors.

### 4.2 Configuration

- Configuration lives natively in `Cargo.toml` — no separate configuration file is required:
  - Rule severity levels (`allow`, `warn`, `deny`, `forbid`) are configured under `[lints.purist]` or `[workspace.lints.purist]` (and `[package.metadata.purist.lints]` / `[workspace.metadata.purist.lints]`).
  - Rule-specific thresholds (such as file line limits, nesting depth, and `lib.rs` facade limits) are configured inline on the rule entry or under `[package.metadata.purist]` / `[workspace.metadata.purist]`.
  - Workspace inheritance is supported via `[lints] workspace = true`.
- Unrecognized rule names, deprecated rule references, and invalid configuration values are surfaced as warning diagnostics rather than silently ignored.

### 4.3 In-Code Suppressions

- Individual items, lines, or files may suppress specific rules (or all rules) via:
  - Rust attributes: `#[allow(purist::<rule>)]`, `#![allow(purist::<rule>)]`, `#[expect(purist::<rule>, reason = "...")]` (with unqualified or qualified names).
  - Line and file comment directives: `// purist:allow(<rule>)`, `//! purist:allow(<rule>)`, and `// purist:file-allow(<rule>)`.
- Legacy `opinionated` table/prefix namespaces remain accepted for backwards compatibility.

### 4.4 Reporting & Exit Codes

- **Output formats** (`--format`):
  - `console` (default): Human-readable diagnostics grouped by file with source locations, rule codes, help suggestions, summary counts, and automatic ANSI color detection (`NO_COLOR`, `CLICOLOR`, `CLICOLOR_FORCE`).
  - `json`: Pretty-printed machine-readable report containing serialized diagnostics and summary metrics.
  - `markdown`: Structured Markdown table with severity, rule code, location, message, suggestion, and summary.
- **CLI exit codes**:
  - `0`: Analysis completed with zero diagnostics, or `--allow` completed successfully.
  - `1`: One or more lint diagnostics were reported.
  - `2`: Operational, manifest, path validation, or I/O error.

### 4.5 Baseline Adoption (`--allow`)

- Running `purist --allow` executes the full rule suite, renders the diagnostic report, and writes every triggered rule as `"allow"` into the appropriate `Cargo.toml` (respecting `[lints] workspace = true` and virtual workspaces) while preserving existing formatting, comments, and rule-specific options.
- Clean projects with zero triggered rules are left unmodified.

## 5. Core Invariants

1. **Purely Syntactic Single-File Analysis**: Every lint rule inspects a single parsed AST and source context at a time. Rule execution must never spawn external processes, access the network, or depend on compiler artifacts.
2. **Strict Cargo Project Containment**: Discovered files and explicit `--path` targets must reside within the canonical Cargo project root. Hidden directories (`.git`, `.jj`, etc.) and `target/` directories are never scanned.
3. **Single-Source-of-Truth Rule Registry**: Every built-in rule must maintain a compile-time-verified 1-to-1 correspondence across its module file (`src/rules/<rule_name>.rs`), rule type (`<RuleName>Rule`), diagnostic type (`<RuleName>Diagnostic`), `RuleId` variant, diagnostic code (`purist::<rule_name>`), `default_rules()` registration, and `Cargo.toml` configuration key.
4. **Strongly Typed, Actionable Diagnostics**: All rule and engine diagnostics are concrete Rust types implementing `miette::Diagnostic` with source spans, stable `purist::<name>` codes, default severities, and clear remediation guidance.
5. **Minimal, Tracked Public API**: Internal implementation modules (rules, AST scopes, checkers, discovery, manifest parsing) remain crate-private. The public library API exported from the crate root is kept minimal and tracked against `API.md` in CI.
6. **Zero-Violation Quality Bar**: The repository itself must pass `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `purist` (zero errors or warnings), `cargo test --all-targets --all-features`, `api-manifest check`, `cargo audit`, TOML/Markdown/JSON formatting checks, MSRV compilation checks (matching `Cargo.toml` and `README.md`), and Nix flake verification.
7. **Lockstep Workspace Versioning**: All crates in the workspace (`purist` and `purist-derive`) are versioned and released in lockstep.

## 6. Design Decisions

Major architectural decisions and their rationales are documented in [`decisions/`](decisions/):

- [0001 — AST-Only Analysis via `syn`](decisions/0001-ast-only-analysis-with-syn.md)
- [0002 — Strict Cargo Manifest Target Discovery](decisions/0002-strict-cargo-manifest-target-discovery.md)
- [0003 — `Cargo.toml`-Native Configuration and `--allow` Baseline](decisions/0003-cargo-toml-lints-and-allow-baseline.md)
- [0004 — Typed `miette::Diagnostic` API and Unified Rule Registry](decisions/0004-miette-diagnostics-and-unified-rule-registry.md)
- [0005 — Stack-Based Lexical Scopes with RAII Scoped Closures](decisions/0005-scoped-closures-for-ast-visitors.md)
- [0006 — Minimal Public Library Facade Tracked by `API.md`](decisions/0006-minimal-tracked-public-api.md)
