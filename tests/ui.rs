//! Compile-pass / compile-fail UI tests for the proc macros (trybuild).
//!
//! - `tests/ui/pass/*.rs`: must compile (and run `main`).
//! - `tests/ui/fail/*.rs`: must fail with the diagnostics in the sibling `.stderr`.
//!   Regenerate expectations with `TRYBUILD=overwrite cargo test --test ui`.

#[test]
fn ui() {
    let t = trybuild::TestCases::new();
    t.pass("tests/ui/pass/*.rs");
    // Enabled once the first diagnostic exists (roadmap Stage 3/6).
    // t.compile_fail("tests/ui/fail/*.rs");
}
