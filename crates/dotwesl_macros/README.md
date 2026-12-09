# dotwesl_macros

The procedural macros of `dotwesl`. Use them through the [`dotwesl`](../../README.md) facade crate.

Part of [dotwesl](../../README.md). **Status: pre-alpha, empty.** See the [roadmap](../../ROADMAP.md), Stages 6 to 8.

## Purpose

The user-facing entry point. `#[dotwesl]` takes an inline module tree, hands it to `dotwesl_trans` to produce WESL, and rewrites the Rust so it still compiles and runs on the CPU.

## Responsibilities (planned)

| Macro | Kind | Role |
|---|---|---|
| `#[dotwesl]`, `#[dotwesl(discard)]` | attribute | Root of a shader package. Emits `WESL_MODULE` per module and `WESL_PACKAGE` at the root |
| `#[vertex]`, `#[fragment]` | attribute | Mark entry points |
| `#[uniform(group, binding)]` | attribute | Mark a uniform `static`. Generates a CPU `Bindings` struct and rewrites the functions that use it |
| `#[builtin(...)]`, `#[location(n)]` | attribute | Shader IO metadata on struct fields |
| `Buffer`, `VertexInput`, `VertexOutput` | derive | Mark host-shareable and stage-IO structs |

On the CPU, the macros also:

- inject the implied preludes (`dotwesl_std::prelude::*`, `dotwesl_macros::prelude::*`),
- generate `Bindings<'a>` structs and thread them through the functions that read uniforms,
- keep every other item byte-for-byte the same as the user wrote it.

## Non-goals

- Transpilation logic. Keep it in `dotwesl_trans`, so it stays unit-testable.

## Dependency rules

- `proc-macro = true` crate. Depends on `dotwesl_trans`, `syn`, `quote` and `proc-macro2`.
- Report errors with `syn::Error::to_compile_error()` and never panic. Diagnostics are covered by `trybuild` UI tests in the workspace `tests/ui/`.

## License

MIT
