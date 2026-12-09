# dotwesl_std

The library available inside `#[dotwesl]` modules. `#[dotwesl]` imports it implicitly with `use dotwesl_std::prelude::*;`.

Part of [dotwesl](../../README.md). **Status: pre-alpha, empty.** See the [roadmap](../../ROADMAP.md), Stage 5.

## Purpose

Shader code calls functions and methods such as `.extend()`, `.dot()` and `.mul()`. On the GPU these become WESL builtins. On the CPU they need real Rust implementations, and this crate provides them.

## Responsibilities

- `prelude` module, re-exported into every `#[dotwesl]` module.
- Extension traits on fixed-size arrays (`[f32; N]`, `[[f32; N]; M]`) for vector and matrix math, such as `extend`, `truncate`, `dot`, `cross`, `mul`, `length`, `normalize`, `min`, `max`, `clamp` and `mix`.
- Marker traits used by the derives (`Buffer`, `VertexInput`, `VertexOutput`).

## Sync rule

**Every function or method added here needs a matching entry in the `dotwesl_trans` mapping table, and the reverse.** A test checks that both sides cover the same set.

## Non-goals

- Bit-exact parity with the GPU. CPU results are best-effort, and floating-point results can differ.
- Types that WESL can't express, such as heap types, generics beyond array sizes, or trait objects.

## Dependency rules

- No proc-macro dependencies. Ideally `no_std`-compatible.

## License

MIT
