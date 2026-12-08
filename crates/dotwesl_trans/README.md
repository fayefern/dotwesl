# dotwesl_trans

The transpiler of `dotwesl`: **Rust (syn AST) → `dotwesl_ir` → WESL text**.

Part of [dotwesl](../../README.md). **Status: pre-alpha, empty.** See the [roadmap](../../ROADMAP.md), Stages 2 to 4.

## Purpose

This crate holds the transpiler logic, so the proc-macro crate can stay a thin wrapper. It is a regular library (not a `proc-macro` crate), which means it can be unit-tested and snapshot-tested directly.

## Responsibilities

- **Lowering** (`syn` → IR): items, modules, imports, types, statements and expressions in the supported Rust subset.
- **Emission** (IR → WESL): a deterministic, readable WESL printer.
- **Diagnostics**: reject unsupported Rust with `syn::Error` that points at the exact span, such as an out-of-line `mod x;`, an external crate import, generics or closures.
- **The std mapping table**: which `dotwesl_std` functions and methods map to which WESL builtins. It must stay in sync with `dotwesl_std`.

## Non-goals

- Generating CPU glue code such as `Bindings` or rewritten signatures. That belongs to `dotwesl_macros`.
- Validating WESL. Tests use `naga` for that, as a dev-dependency only.

## Dependency rules

- May depend on `dotwesl_ir`, `syn`, `quote` and `proc-macro2`.
- Return `syn::Result` and never panic on user input (`unwrap` and `expect` are linted).

## Testing

Every supported construct gets an IR unit test and an [`insta`](https://insta.rs) snapshot of the emitted WESL. Snapshots live in `tests/snapshots/`. Review changes with `cargo insta review`.

## License

MIT
