# dotwesl

**Write GPU shaders in a subset of Rust. Run the same code on the CPU, and get [WESL](https://wesl-lang.dev) for the GPU.**

[![main](https://github.com/fayefern/dotwesl/actions/workflows/main.yml/badge.svg?branch=main)](https://github.com/fayefern/dotwesl/actions/workflows/main.yml)
[![develop](https://github.com/fayefern/dotwesl/actions/workflows/develop.yml/badge.svg?branch=develop)](https://github.com/fayefern/dotwesl/actions/workflows/develop.yml)
[![crates.io](https://img.shields.io/crates/v/dotwesl.svg)](https://crates.io/crates/dotwesl)
[![docs.rs](https://img.shields.io/docsrs/dotwesl)](https://docs.rs/dotwesl)
[![license: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

> **Status: pre-alpha.** Nothing described below works yet. This README describes the target design. See [ROADMAP.md](ROADMAP.md) for progress.

## What it is

You annotate an inline Rust module with `#[dotwesl]` and write ordinary Rust inside it. The attribute:

1. **leaves your Rust code valid and runnable on the CPU**, wiring GPU-only parts (such as uniforms) through generated `Bindings` structs, and
2. **transpiles the module tree to WESL source strings**, one per module, collected in a `WESL_PACKAGE` constant that you can pass to the [`wesl`](https://crates.io/crates/wesl) crate or any other WESL toolchain.

The core logic is the same on both targets, so you can unit-test shader code with `cargo test`.

## Example

> Target API. This is not implemented yet and can change.

### What you write

```rust,ignore
use dotwesl::dotwesl;

#[dotwesl]
pub mod chunks {
    // Implied by #[dotwesl]:
    //   use dotwesl_std::prelude::*;
    //   use dotwesl_macros::prelude::*;
    // Only `dotwesl_std` items and modules inside `chunks` may be imported.

    #[derive(Buffer, Default, Copy, Clone)]
    pub struct Camera {
        pub view_proj: [[f32; 4]; 4],
    }

    pub mod chunk_helper {
        #[derive(VertexInput, Copy, Clone)]
        pub struct VsIn {
            // @location(0), @location(1), … are inferred in field order,
            // unless overridden with #[location(n)].
            pub pos: [f32; 3],
            pub color: [f32; 3],
        }

        #[derive(VertexOutput, Copy, Clone)]
        pub struct VsOut {
            #[builtin(position)]
            pub clip_pos: [f32; 4],
            // @location(0) is inferred: builtins don't use up location indices.
            pub color: [f32; 3],
        }
    }

    pub mod chunk_vs {
        use super::Camera; // becomes `import package::Camera;` in WESL
        use super::chunk_helper::{VsIn, VsOut};

        // An immutable `static`: uniforms are read-only on the GPU
        // and safe to share across threads on the CPU.
        #[uniform(0, 0)]
        static CAMERA: Camera = Camera { view_proj: [[0.0; 4]; 4] };

        #[vertex]
        pub fn vs_main(input: VsIn) -> VsOut {
            // `mul` is matrix × vector.
            let clip_pos = CAMERA.view_proj.mul(input.pos.extend(1.0));
            let color = input.color;

            VsOut { clip_pos, color }
        }
    }

    pub mod chunk_fs {
        use super::chunk_helper::VsOut;

        // A module can have several entry points. The return value gets an inferred @location(0).
        #[fragment]
        pub fn fs_eq(input: VsOut) -> [f32; 4] {
            input.color.extend(1.0)
        }

        #[fragment]
        pub fn fs_mono(input: VsOut) -> [f32; 4] {
            let lum_weights = [0.2126, 0.7152, 0.0722];
            let gray = input.color.dot(lum_weights);

            [gray; 3].extend(1.0)
        }
    }
}
```

### What gets generated

```rust,ignore
pub mod chunks {
    // … your items, unchanged except where noted …

    /// One WESL module per Rust module, keyed by WESL package path.
    pub const WESL_PACKAGE: &[(&str, &str)] = &[
        ("package", WESL_MODULE),
        ("package::chunk_helper", chunk_helper::WESL_MODULE),
        ("package::chunk_vs", chunk_vs::WESL_MODULE),
        ("package::chunk_fs", chunk_fs::WESL_MODULE),
    ];

    pub mod chunk_vs {
        /// Generated because this module declares a `#[uniform]` static.
        pub struct Bindings<'a> {
            pub camera: &'a super::Camera,
        }

        // On the CPU, functions that read `CAMERA` take the bindings first:
        // pub fn vs_main(bindings: &Bindings, input: VsIn) -> VsOut { … }
    }
}
```

`#[dotwesl(discard)]` only emits `WESL_PACKAGE` and drops the Rust items.

### Running on the CPU

```rust,ignore
use chunks::{Camera, chunk_fs, chunk_helper::VsIn, chunk_vs};

let camera = Camera::default();
let vs_bindings = chunk_vs::Bindings { camera: &camera };

let v_in = VsIn { pos: [1.0, 2.0, 3.0], color: [0.8, 0.4, 0.2] };

let v_out = chunk_vs::vs_main(&vs_bindings, v_in);
let pixel_mono = chunk_fs::fs_mono(v_out); // `chunk_fs` has no bindings
```

## How it works

```text
#[dotwesl] mod … { … }
        │  dotwesl_macros   (parses the inline module tree)
        ▼
   Rust AST (syn) ──► dotwesl_trans: lower ──► dotwesl_ir ──► dotwesl_trans: emit ──► WESL strings
        │                                                                                 │
        └─► CPU glue: Bindings, rewritten signatures                       WESL_MODULE / WESL_PACKAGE
                     (runs against dotwesl_std's CPU implementations of shader math)
```

## Scope

### In scope (MVP)

- Code that runs on both CPU and GPU: the original Rust stays intact and valid.
- Core logic is the same on both targets.
- A subset of Rust that is enough for simple vertex and fragment shaders.
- Inline modules and imports between them, mapped to WESL modules and `import package::…`.
- It should feel like writing (simplified) Rust. GPU-specific details are inferred where possible, such as `@location` numbering.
- Optional, behind Cargo features: resolving the generated modules and building layout boilerplate with the `wesl` and `wgpu` crates.

### Not in scope (MVP)

- Validating, compiling or linking WESL. That is left to tools such as `wesl` and `naga`.
- Identical CPU and GPU results: floating-point differences, builtin implementations and parallelism can differ.
- Supporting every feature of either language.
- Out-of-line modules (`mod other_file;`). Proc macros only see inline token streams, so these are rejected with a compile error.

## Supported Rust subset (MVP)

| Area | Constructs |
|---|---|
| Items | inline `mod`, `use` (sibling or parent modules and `dotwesl_std`), `struct` with simple fields, `fn`, `#[uniform]` `static` |
| Types | `u32`, `f32`, `bool`, fixed-size arrays `[T; N]` (mapped to `vecN` / `matNxM` / `array<T, N>`) |
| Statements | `let` / `let mut`, assignment, `return`, blocks |
| Expressions | literals, basic arithmetic, comparison and logical operators, field access, indexing, array literals |
| Control flow | `if` / `else`, `loop`, `while`, `match` (on integers) |
| Calls | peer shader functions and `dotwesl_std` functions and methods (`extend`, `dot`, `mul`, …) |
| Shader IO | `#[vertex]`, `#[fragment]`, `#[builtin(...)]`, `#[location(n)]`, `#[derive(Buffer, VertexInput, VertexOutput)]` |

## Workspace layout

```text
.
├── src/lib.rs               dotwesl: public facade (re-exports)
├── crates/
│   ├── dotwesl_ir/          intermediate representation
│   ├── dotwesl_trans/       Rust → IR lowering, IR → WESL emission
│   ├── dotwesl_macros/      #[dotwesl] and other proc macros
│   └── dotwesl_std/         library available inside #[dotwesl] (CPU impls)
├── tests/                   integration, UI (trybuild) and WGSL-validation tests
├── examples/
└── benches/
```

| Crate | Role | Depends on |
|---|---|---|
| [`dotwesl`](src/lib.rs) | Public facade. Re-exports the macros and std; optional `wesl` / `wgpu` integration | `dotwesl_macros`, `dotwesl_std` |
| [`dotwesl_ir`](crates/dotwesl_ir/README.md) | Target-neutral IR of a shader package | none |
| [`dotwesl_trans`](crates/dotwesl_trans/README.md) | Lowering (`syn` → IR) and WESL emission (IR → text) | `dotwesl_ir`, `syn` |
| [`dotwesl_macros`](crates/dotwesl_macros/README.md) | Proc macros: `#[dotwesl]`, entry-point and IO attributes, derives | `dotwesl_trans` |
| [`dotwesl_std`](crates/dotwesl_std/README.md) | Prelude: shader math types and methods with CPU implementations | none |

## Cargo features (planned)

| Feature | Effect |
|---|---|
| `wesl` | Resolve and link `WESL_PACKAGE` with the `wesl` crate |
| `wgpu` | Generate bind-group and vertex-buffer layout boilerplate from the derives |

## Roadmap, backlog and contributing

- [ROADMAP.md](ROADMAP.md): stages, deliverables and open design decisions.
- [BACKLOG.md](BACKLOG.md): ideas and deferred work that are not scheduled yet.
- [CHANGELOG.md](CHANGELOG.md): release notes.
- [AGENTS.md](AGENTS.md): architecture rules (written for AI coding agents, and useful for anyone).

### Branching

Git-flow: work happens on `feature/*` or `fix/*` branches, which merge into `develop`, which merges into `main`. Releases are cut by pushing a `vX.Y.Z` tag. Each stage has its own CI workflow in [`.github/workflows`](.github/workflows).

### Local checks

```sh
cargo fmt --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo nextest run --workspace      # unit, integration, UI and snapshot tests
cargo test --workspace --doc       # doctests (nextest doesn't run them)
cargo insta review                 # accept or reject changed snapshots
cargo tarpaulin --workspace        # coverage
cargo mutants --workspace          # mutation testing
```

See [tests/README.md](tests/README.md) for how the test suite is laid out.

## License

[MIT](LICENSE)
