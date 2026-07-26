//! # blaze du — Disk usage analyzer (like `du` / `ncdu`)
//!
//! Recursively scans directories and displays disk usage in tree, summary,
//! JSON, or CSV format with sorting, filtering, and config file support.
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (`DuArgs`) |
//! | [`config`] | Config file loading (`~/.config/blaze/du.toml`) and merging |
//! | [`run`] | Orchestrator: scan, sort, filter, display |

pub mod cli;
pub mod config;
pub mod run;

pub use cli::DuArgs;
pub use run::run;
pub use run::run_with_args;
