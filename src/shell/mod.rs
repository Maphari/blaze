//! Interactive shell for blaze — REPL, demo mode, script execution.
pub mod cli;
pub mod config;
mod run;

pub use run::run_with_args;
