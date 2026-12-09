# dotwesl_ir

The intermediate representation (IR) of `dotwesl`. It sits between the Rust AST and the generated WESL.

Part of [dotwesl](../../README.md). **Status: pre-alpha, empty.** See the [roadmap](../../ROADMAP.md), Stage 2.

## Purpose

A small, target-neutral data model of a shader package: modules, imports, structs, functions, globals, statements, expressions and types. Because the IR is separate from both the Rust parser and the WESL printer, each side can be tested on its own.

## Responsibilities

- Define the IR node types, including `Package`, `Module`, `Import`, `Struct`, `Fn`, `GlobalVar`, `Type`, `Stmt` and `Expr`.
- Keep module paths recursive (`package::a::b`) so nested modules work.
- Carry shader metadata: entry-point stage, `@builtin`, `@location`, `@group` / `@binding`.
- Provide `Debug`, `Clone` and `PartialEq` so tests can compare IR values directly.

## Non-goals

- Parsing Rust. That belongs to `dotwesl_trans`.
- Printing WESL. That also belongs to `dotwesl_trans`.
- Type-checking or validating shaders. Tools such as `naga` and `wesl` do that.

## Dependency rules

- **No `syn`, `quote` or `proc-macro2`.** The IR has to stay usable and testable outside proc macros.
- Keep dependencies minimal: ideally only `std`.
- Source locations, if needed, use an IR-local span type, not `proc_macro2::Span`.

## License

MIT
