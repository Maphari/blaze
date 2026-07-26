//! # blaze ps — Process viewer (like `procs` / `ps`)
//!
//! Displays system process information with filtering, sorting,
//! tree view, watch mode, customizable columns, and config file support.
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (`PsArgs`, [`ColumnSelection`]) |
//! | [`config`] | Config file loading (`~/.config/blaze/ps.toml`) and merging |
//! | [`run`] | Orchestrator: collect, filter, sort, display |

pub mod cli;
pub mod config;
pub mod run;

pub use cli::{default_columns, ColumnSelection, PsArgs};
pub use run::run;
pub use run::run_with_args;
