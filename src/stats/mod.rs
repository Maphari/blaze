//! # blaze-stats — Code statistics (like `tokei`/`cloc`/`scc`)
//!
//! Counts lines of code, comments, blanks, and files per programming language.
//! Uses the `tokei` crate as its core engine for accurate language detection
//! and line counting.
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (`StatsArgs`) |
//! | [`run`] | Orchestrator: filter, sort, dispatch output |
//! | [`cocomo`] | COCOMO cost estimation |
//! | [`json`] | JSON output formatting |
//! | [`table`] | Table output formatting |
//! | [`git`] | Git insights (authors, churn) |
//! | [`languages`] | Language listing |

pub mod cli;
pub mod cocomo;
pub mod git;
pub mod json;
pub mod languages;
mod run;
pub mod table;

pub use cli::StatsArgs;
pub use run::run;
pub use run::run_with_args;
