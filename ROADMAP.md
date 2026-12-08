# Roadmap

This file plans the `dotwesl` MVP. The plan is split into **stages**, roughly one or two working sessions each. A stage is done when all of its exit criteria hold on `develop`.

Each stage lists:

- **Goal**: why the stage exists.
- **Deliverables**: what gets built.
- **Exit criteria**: how we know it's done.
- **Decision gates**: open design questions that have to be settled *before or during* the stage. Record the decision here when it's made.

Status: `[x]` done, `[~]` in progress, `[ ]` not started.

Unscheduled ideas go in [BACKLOG.md](BACKLOG.md), not here.

---

## Overview

| # | Stage | Status |
|---|---|---|
| 0 | Documentation & organization | [x] |
| 1 | Infrastructure: tests & CI | [~] |
| 2 | IR core & WESL emitter | [ ] |
| 3 | Lowering: items & modules | [ ] |
| 4 | Lowering: statements & expressions | [ ] |
| 5 | `dotwesl_std`: shader math on the CPU | [ ] |
| 6 | The `#[dotwesl]` macro | [ ] |
| 7 | Shader IO & entry points | [ ] |
| 8 | Resources & CPU `Bindings` | [ ] |
| 9 | Optional integrations (`wesl`, `wgpu`) | [ ] |
| 10 | Hardening & 0.1.0 release | [ ] |

---

## Stage 0: Documentation & organization `[x]`

**Goal:** Turn the rough draft into an organized project that new contributors (and agents) can follow.

**Deliverables**
- [x] Reorganized root `README.md`: pitch, status, cleaned-up target example, pipeline, scope, subset, layout, contributing.
- [x] `README.md` for each crate: purpose, responsibilities, non-goals, dependency rules.
- [x] `ROADMAP.md` (this file) and an empty `BACKLOG.md`.
- [x] Generated-constant naming settled: **`WESL_MODULE`** (per module) and **`WESL_PACKAGE`** (root). `AGENTS.md` updated to match.

**Exit criteria:** Docs merged. Open questions from the draft are recorded below as decision gates.

---

## Stage 1: Infrastructure: tests & CI `[~]`

**Goal:** Set up every tool before writing any transpiler code, so each later stage only adds test cases.

**Deliverables**
- [x] Workspace hygiene: all four crates are workspace members, the dependency graph is wired up, crates.io metadata is in place, workspace lints are set (`unsafe_code` forbidden, `unwrap_used` / `expect_used` warned), and `rust-toolchain.toml` and `rustfmt.toml` exist.
- [x] Test setup: `cargo-nextest` (`.config/nextest.toml` with `ci` profile), `trybuild` UI tests (`tests/ui.rs`), `insta` snapshots (in `dotwesl_trans`), `naga` WGSL validation helper (`tests/common`), smoke tests for each tool.
- [x] Coverage (`cargo-tarpaulin`) and mutation testing (`cargo-mutants`), runnable locally and in CI.
- [x] GitHub Actions: reusable `_checks.yml` plus `feature.yml`, `develop.yml`, `main.yml` and `release.yml`.
- [x] `CHANGELOG.md` (Keep a Changelog format), which `release.yml` reads.
- [ ] Repository setup (maintainer, on GitHub): `develop` branch, `CARGO_REGISTRY_TOKEN` secret, `release` environment with a required reviewer, branch protection that requires the CI checks.

**Exit criteria:** All local checks in the README pass. The first PR `feature/* → develop` is green in CI.

### CI matrix

| Workflow | Trigger | Runs |
|---|---|---|
| `feature.yml` | push to `feature/**` or `fix/**` | fmt, clippy, nextest (Linux), doctests |
| `develop.yml` | push or PR to `develop` | the above on Linux, macOS and Windows, plus MSRV, rustdoc `-D warnings`, coverage, snapshot check |
| `main.yml` | push or PR to `main` | `develop` checks plus mutation testing, semver checks, packaging dry-run |
| `release.yml` | tag `vX.Y.Z` | full checks, tag/version check, publish to crates.io in dependency order, GitHub Release |

---

## Stage 2: IR core & WESL emitter `[ ]`

**Goal:** Define the IR and print it as WESL. No Rust parsing yet. IR values are built by hand in tests.

**Deliverables**
- `dotwesl_ir` types:
  - `Package`, `Module` (recursive path `package::a::b`), `Import`.
  - `Struct` and `Field` (with optional `Builtin` and `Location`), `Fn`, `Param`, `EntryPoint { stage: Vertex | Fragment }`.
  - `GlobalVar` (uniform, group/binding).
  - `Type`: `U32`, `F32`, `Bool`, `Vec(n, T)`, `Mat(c, r, T)`, `Array(T, n)`, `Named(path)`.
  - `Stmt`, `Expr`, `Literal`, `BinOp` and `UnOp`.
- `dotwesl_trans::emit`: IR → WESL text, with deterministic formatting.

**Exit criteria**
- An `insta` snapshot for every IR node kind.
- Emitted single-module output (no imports) passes `naga` validation in tests.

**Decision gates**
- Does the IR keep source spans (an IR-local span type), or only the lowering code? Recommendation: the IR keeps none, and lowering keeps the `syn` spans.

---

## Stage 3: Lowering: items & modules `[ ]`

**Goal:** Turn `syn` items into IR.

**Deliverables**
- Inline `mod` (nested, recursive) → `Module` with path `package::…`.
- `use super::…` and sibling imports → WESL `import package::…;`. Paths are resolved relative to the `#[dotwesl]` root.
- `struct` with simple fields; `fn` signatures (parameters and return type).
- Type mapping:
  - `[f32; 2..=4]` → `vecN<f32>`.
  - `[[f32; R]; C]` → `matCxR<f32>`.
  - Any other `[T; N]` → `array<T, N>`.
  - `u32`, `f32` and `bool` map to themselves.
- Diagnostics (`syn::Error` with span) for:
  - out-of-line `mod x;`,
  - imports from outside `dotwesl_std` or the package,
  - generics and lifetimes,
  - `impl` blocks, traits and closures,
  - unsupported types.

**Exit criteria:** IR unit test and WESL snapshot for each construct, and a snapshot of each diagnostic.

**Decision gates**
- **Array vs. vector mapping.** When does `[f32; 4]` become `vec4<f32>` and when `array<f32, 4>`? Recommendation: scalar arrays of length 2 to 4 are always vectors. Larger ones, and arrays of structs, become `array`.
- **Nested modules (draft Q1).** Decided: allowed. They map to `package::a::b`. Plain nested `pub mod` is enough, so there is no `#[dotwesl(module)]` attribute.

---

## Stage 4: Lowering: statements & expressions `[ ]`

**Goal:** Lower function bodies.

**Deliverables**
- Literals: `u32` and `f32`, with suffix and inference rules (`1.0` → f32, `1` → depends on context, `1u32`).
- `let` / `let mut` (→ `let` / `var`), assignment and compound assignment.
- Binary and unary operators, parentheses, field access, indexing.
- Blocks, `return`, tail-expression returns.
- `if` / `else`, both as a statement and as an expression. The expression form needs lowering into a temporary variable or `select`.
- `loop`, `break`, `continue`, `while`.
- `match` on integer scrutinees → `switch`. Other patterns are rejected.
- Array literals `[a, b, c]` and repeat `[x; N]`.
- Calls to peer functions, including across modules through imports.

**Exit criteria:** Each construct has (1) an IR and WESL snapshot unit test and (2) an integration test that runs it on the CPU (as `AGENTS.md` requires).

**Decision gates**
- How to lower an `if` or `match` used as an expression: a temporary `var` or `select()`.
- Literal type inference: how much to infer and where to require suffixes.

---

## Stage 5: `dotwesl_std`: shader math on the CPU `[ ]`

**Goal:** Give the shader builtins real CPU implementations, kept in sync with the transpiler.

**Deliverables**
- `dotwesl_std::prelude`.
- Extension traits on arrays: `extend`, `truncate`, `dot`, `cross`, `mul` (mat × vec, mat × mat), `length`, `normalize`, `abs`, `min`, `max`, `clamp`, `mix`, `step`, `smoothstep`, `sqrt`, `pow`, and others.
- Component-wise operators on vectors, if they are possible without newtypes (decision gate below).
- A mapping table in `dotwesl_trans` (std method → WESL builtin), plus a test that checks the table and the traits cover the same set.

**Exit criteria:** Every std item has a CPU unit test, a WESL snapshot of a call to it, and a mapping-table entry.

**Decision gates**
- **Arrays vs. newtypes.** Rust can't implement `Add` for `[f32; 3]`. Options: method-only math (`a.add(b)`), or `Vec3`-style newtypes, which changes the "it's just arrays" user API. This has to be decided before Stage 5 starts.

---

## Stage 6: The `#[dotwesl]` macro `[ ]`

**Goal:** Make the system usable from user code.

**Deliverables**
- `#[dotwesl]` on an inline module:
  - runs lowering and emission,
  - emits `pub const WESL_MODULE: &str` in each module and `pub const WESL_PACKAGE: &[(&str, &str)]` at the root,
  - injects the implied preludes,
  - leaves the original items intact.
- `#[dotwesl(discard)]`: emits only `WESL_PACKAGE`.
- Diagnostics from `dotwesl_trans` are reported at the user's spans.
- Facade re-exports in `dotwesl` (`src/lib.rs`).

**Exit criteria:** trybuild pass cases (valid packages compile, and `WESL_PACKAGE` matches snapshots) and fail cases (each diagnostic has an `.stderr`).

---

## Stage 7: Shader IO & entry points `[ ]`

**Goal:** Vertex and fragment stages with correctly annotated IO.

**Deliverables**
- `#[vertex]` / `#[fragment]` → `@vertex` / `@fragment`.
- Derives: `Buffer` (host-shareable struct), `VertexInput` and `VertexOutput`.
- `#[builtin(...)]` on fields → `@builtin(...)`.
- Sequential `@location(n)` inference on IO structs. Builtin fields are skipped, and `#[location(n)]` overrides the inferred value.
- A fragment shader's non-struct return value gets an inferred `@location(0)`.

**Exit criteria:** The README example's `chunk_helper`, `chunk_vs` (without the uniform) and `chunk_fs` compile, run on the CPU, and produce WGSL that passes naga validation after linking.

**Decision gates**
- **Builtins in the MVP (draft Q3).** Proposed: `position`, `vertex_index`, `instance_index`, `front_facing`, `frag_depth`, `sample_index`. `frag_coord` is spelled `position` in fragment inputs.
- **`@location` implied or explicit (draft Q4).** Proposed: implied in field order, with an explicit `#[location(n)]` override (as in `AGENTS.md`). A mix of explicit and implied locations continues numbering from the last explicit value, and duplicates are a compile error.

---

## Stage 8: Resources & CPU `Bindings` `[ ]`

**Goal:** Uniforms that work on both targets.

**Deliverables**
- `#[uniform(g, b)] static NAME: T = …;` → `@group(g) @binding(b) var<uniform> NAME: T;`.
- A `pub struct Bindings<'a> { pub name: &'a T, … }` in each module that declares uniforms.
- Transitive analysis: which functions (directly or through calls) read a uniform.
- On the CPU, the macro rewrites those functions to take `bindings` first and changes `NAME` to `bindings.name`. It also updates call sites.
- Modules without uniforms keep clean signatures.

**Exit criteria:** The full README example compiles, runs on the CPU, and emits WESL that passes validation after linking.

**Decision gates**
- `&Bindings` or `&mut Bindings`. Recommendation: `&Bindings`, since uniforms are read-only.
- Bindings across modules: what happens when a function in module A calls a function in module B that needs B's bindings?

---

## Stage 9: Optional integrations `[ ]`

**Goal:** A short path from `WESL_PACKAGE` to a running pipeline.

**Deliverables**
- `wesl` Cargo feature: resolve and link `WESL_PACKAGE` with the `wesl` crate (virtual or in-memory resolver) → WGSL.
- `wgpu` Cargo feature: `wgpu::VertexBufferLayout` from `VertexInput` and bind-group-layout entries from uniforms.
- Tests: validate the linked output with naga for every fixture package.

**Exit criteria:** An example renders headlessly with `wgpu` (CI can skip it when no adapter is available).

---

## Stage 10: Hardening & 0.1.0 release `[ ]`

**Goal:** Ship the first usable version.

**Deliverables**
- The README example becomes a compiled doctest or example.
- `examples/` with a CPU run and a `wgpu` run behind a feature.
- Benchmarks in `benches/` (decide between `criterion` and `gungraun`).
- Docs pass on docs.rs, `CHANGELOG.md` updated, mutation-testing gaps closed.
- `v0.1.0` tagged and published through `release.yml`.

---

## Later (post-MVP)

These items aren't scheduled. Move them to [BACKLOG.md](BACKLOG.md) when they come up.

- Out-of-line modules `mod other_file;` (draft Q2, **deferred**). This probably needs a build script or `include!`-based approach.
- Compute shaders and `@workgroup_size`.
- Storage buffers, textures and samplers.
- More scalar types: `i32`, `f16`, boolean vectors.
- User-written `impl` blocks, methods and constants.
