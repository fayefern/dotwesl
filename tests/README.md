# Tests

| Location | Tool | What it checks |
|---|---|---|
| `crates/*/src` (`#[cfg(test)]`) | nextest | Unit tests: IR construction, lowering, emission |
| `crates/dotwesl_trans/src/snapshots/` | [insta](https://insta.rs) | Snapshots of emitted WESL and diagnostics |
| `tests/*.rs` | nextest | Integration tests, including running `#[dotwesl]` code on the CPU |
| `tests/ui/{pass,fail}/` | [trybuild](https://docs.rs/trybuild) | Macro compile-pass and compile-fail cases and their diagnostics |
| `tests/common/mod.rs` | naga | `assert_wgsl_valid`: checks that generated WGSL parses and validates |
| `tests/fixtures/` | none | Hand-written `.wgsl` and Rust fixtures |

## Rules (from AGENTS.md)

Every new construct supported by `dotwesl_trans` needs:

1. a unit test of the generated IR and an insta snapshot of the WESL, and
2. an integration test here showing that the `#[dotwesl]` code compiles and runs on the CPU.

## Commands

```sh
cargo nextest run --workspace                 # everything except doctests
cargo test --workspace --doc                  # doctests
cargo insta review                            # review changed snapshots
TRYBUILD=overwrite cargo test --test ui       # regenerate .stderr files
cargo tarpaulin --workspace                   # coverage
cargo mutants --workspace                     # mutation testing
```
