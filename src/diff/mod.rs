//! # blaze diff — File comparison (like `diff` / `git diff`)
//!
//! Compares files or shows git diffs with unified or side-by-side view,
//! context control, and color output.
pub mod cli;
pub mod run;
pub use cli::DiffArgs;
pub use run::run;
pub use run::run_with_args;
