# dotwesl
rust 2 wesl

## Scope

1. IN SCOPE (MVP):

- usable code across CPU and GPU. equivalent rust code remains intact and valid.
- core code logic stays unchanged.
- subset of the rust language for the purposes of writing simple shaders.
- loop, while, match, array, u32, f32, basic operators...
- modules and imports.
- feels like writing rust (simplified, adapted) where possible. GPU specific features are implied where possible.
- resolve modules and build layout boilerplate automatically using the crates wesl and wgpu as an opt-in cargo feature.

2. NOT IN SCOPE (MVP):

- wesl validation, compilation, linking, ... all left for 3rd party tools.
- same results at runtime (fp differences, operator / function implementations, parallelism behavior).
- supporting all features of either language.

## Example usage

```rust

// Produces 4 WESL modules: `chunks`, `chunks::chunk_helper`, `chunks::chunk_vs`, `chunks::chunk_fs`. They can be accessed from: 
mod chunks {
    pub const WESL_PACKAGE: &[(&str, &str)] = &[
        ("package", WESL_MODULE),
        ("package::chunk_helper", chunk_helper::WESL_MODULE),
        ("package::chunk_vs", chunk_vs::WESL_MODULE),
        ("package::chunk_fs", chunk_fs::WESL_MODULE),
    ]
}
// With #[dotwesl], the equivalent Rust code remains executable on the CPU via generated `Bindings` contexts. #[dotwesl(discard)] only produces WESL_PACKAGE.
// The code writen by the user:
#[dotwesl]
pub mod chunks {
    // Implied by #[dotwesl(...)]:
    //   use dotwesl_std::prelude::*;
    //   use dotwesl_macros::prelude::*;
    // Note: Only `dotwesl_std` types/traits and sibling package modules may be imported.

    #[derive(Buffer, Default, Copy, Clone)]
    pub struct Camera {
        pub view_proj: [[f32; 4]; 4],
    }

    pub mod chunk_helper {
        #[derive(VertexInput, Copy, Clone)]
        pub struct VsIn {
            // Sequential @location(0), @location(1) inferred unless overridden with #[location(n)]
            pub pos: [f32; 3],
            pub color: [f32; 3],
        }

        #[derive(VertexOutput, Copy, Clone)]
        pub struct VsOut {
            #[builtin(position)]
            pub clip_pos: [f32; 4],
            // @location(0) inferred (builtins don't consume location indices)
            pub color: [f32; 3],
        }
    }

    pub mod chunk_vs {
        use super::Camera; // Resolves to `import package::Camera;` in WESL
        use super::chunk_helper::{VsIn, VsOut};

        // Immutable `static` (uniforms are read-only on GPU and safe across threads on CPU)
        #[uniform(0, 0)]
        static CAMERA: Camera = Default::default();

        #[vertex]
        pub fn vs_main(input: VsIn) -> VsOut {
            // `mul` (matrix * vector) instead of `cross`
            let clip_pos = CAMERA.view_proj.mul(input.pos.extend(1.0));
            let color = input.color;

            VsOut { clip_pos, color }
        }
    }

    pub mod chunk_fs {
        use super::chunk_helper::VsOut;

        // Multiple entry points allowed; output @location(0) inferred on return type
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

    // Out-of-line modules (`mod other_file;`) are rejected by the macro in the MVP
    // because proc-macros only receive inline token streams.
}

// Normal Rust CPU Execution Example
fn run_on_cpu() {
    use chunks::{Camera, chunk_fs, chunk_helper::VsIn, chunk_vs};

    let camera = Camera::default();
    let mut vs_bindings = chunk_vs::Bindings { camera: &camera };

    let v_in = VsIn {
        pos: [1.0, 2.0, 3.0],
        color: [0.8, 0.4, 0.2],
    };

    let v_out = chunk_vs::vs_main(&mut vs_bindings, v_in);
    let pixel_mono = chunk_fs::fs_mono(v_out); // No bindings needed for `chunk_fs`!
}


```

## Questions to be decided

1. ALLOW: nested modules: `#[dotwesl(module)] mod first { #[dotwesl(module)] mod second { ... } }`.
2. DEFER: declaring modules that lead to other files: `#[dotwesl(module)] mod other_file;`.
3. What `@builtin(...)` values to support in the MVP.
4. `@location(n)` implied or explicit (e.g. `#[location(0)]`). 

## Features (MVP)

- modules
- imports
- structs with simple fields
- functions
- function parameters and return types
- blocks
- literals: u32, f32
- local let bindings
- basic expressions
- if / else
- loop
- while
- match
- arrays
- return
- function calls where the callee can be represented in the WESL model

## Workspace

```text

.
|-- benches
|-- crates
|   |-- dotwesl_ir (proprietary intermediate-representation)
|   |   |-- LICENSE
|   |   `-- src
|   |       `-- lib.rs
|   |-- dotwesl_macros (exported macros - e.g. #[dotwesl])
|   |   |-- LICENSE
|   |   `-- src
|   |       `-- lib.rs
|   |-- dotwesl_std (library for use inside #[dotwesl])
|   |   |-- LICENSE
|   |   `-- src
|   |       `-- lib.rs
|   `-- dotwesl_trans (rust -> ir -> wesl transpiler)
|       |-- LICENSE
|       `-- src
|           `-- lib.rs
|-- examples
|   |-- common
|   |   `-- mod.rs
|   |-- example0.rs
|   `-- fixtures
|-- LICENSE
|-- src
|   `-- lib.rs
`-- tests
    |-- common
    |   `-- mod.rs
    |-- fixtures
    `-- test0.rs

```