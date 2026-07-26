//! # blaze jq — JSON processor (like `jq`)
//!
//! Processes JSON input using jq-compatible filter expressions.
//! Uses the `jaq-core` crate as its core engine for parsing,
//! compiling, and executing jq filters.
//!
//! ## Features
//!
//! - jq-compatible filter expressions (`.key`, `.foo.bar`, `.[]`, `select`, `map`, etc.)
//! - Read JSON from stdin or files
//! - Pretty-printed output by default
//! - Raw string output (`-r`)
//! - Compact single-line output (`-c`)
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (`JqArgs`) |
//! | [`run`] | Orchestrator: parse, compile, run, output |

pub mod cli;
pub mod run;

pub use cli::JqArgs;
pub use run::run;
pub use run::run_with_args;
