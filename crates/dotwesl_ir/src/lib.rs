//! Intermediate representation for `dotwesl`.
//!
//! Bridges the Rust AST (lowered by `dotwesl_trans`) and the emitted WESL text.
//! This crate must stay free of `syn` / `quote` / `proc-macro2`.
//!
//! **Status: pre-alpha, no types defined yet** (roadmap Stage 2).
