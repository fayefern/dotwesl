//! Smoke tests proving the test apparatus is wired up.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod common;

/// The facade crate links and re-exports its runtime-facing crates.
#[test]
fn facade_links() {
    use dotwesl::{dotwesl_macros as _, dotwesl_std as _};
}

#[test]
fn naga_accepts_valid_wgsl() {
    common::assert_wgsl_valid(&common::fixture("smoke.wgsl"));
}

#[test]
#[should_panic(expected = "WGSL")]
fn naga_rejects_invalid_wgsl() {
    common::assert_wgsl_valid("fn broken( -> {");
}
