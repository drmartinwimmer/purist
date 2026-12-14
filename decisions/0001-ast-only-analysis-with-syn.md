# 0001: AST-Only Static Analysis via `syn`

## Status

Accepted

## Context

Rust static analysis tools generally follow one of two architectures:

1. **Compiler-integrated (`rustc_private` / Dylint / Clippy-style)**: Full access to HIR/MIR, type inference, trait resolution, and macro expansion, but tightly coupled to specific nightly compiler internals, slow to compile and run (requiring `cargo check` / compilation of dependencies), and fragile across toolchain upgrades.
2. **AST-only (`syn`)**: Operates directly on parsed Rust source files using stable Rust with no compiler invocation or build step.

Purist's primary focus is architectural boundaries, structural hygiene, naming conventions, error-handling discipline, and testing patterns — especially as an instant feedback loop for pre-commit hooks and AI coding agents.

## Decision

Purist performs **purely syntactic, single-file AST analysis** using `syn` and parses `Cargo.toml` directly using `toml_edit`. It never invokes `rustc`, `cargo`, or `cargo metadata`, and does not perform type checking, trait solving, or macro expansion.

## Consequences

### Positive

- **Millisecond latency**: Linting an entire repository runs in milliseconds with zero compilation warmup, making it viable for instant editor feedback, pre-commit hooks, and tight AI agent self-correction loops.
- **Stable Rust & MSRV portability**: Builds cleanly on stable Rust (with an explicit MSRV) without nightly compiler dependencies or toolchain lock-in.
- **Self-contained library**: `PuristEngine` can be embedded directly in other Rust tools without managing external subprocesses.

### Negative / Trade-offs

- **No semantic type information**: Rules cannot resolve type aliases, trait implementations across modules, or inferred types of local bindings.
- **False-positive discipline required**: Rules must rely on conservative syntactic heuristics, naming conventions, and lexical scope tracking (see [ADR 0005](0005-scoped-closures-for-ast-visitors.md)), and provide clear in-code suppression mechanisms for edge cases where syntactic inspection lacks semantic context.
- **Complementary by design**: Semantic and correctness checks remain the responsibility of `rustc` and Clippy.
