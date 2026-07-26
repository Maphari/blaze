//! # blaze serve — HTTP file server
//!
//! A lightweight HTTP file server with directory listing, CORS support,
//! basic authentication, logging, and an optional search API.
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (`ServeArgs`) |
//! | [`config`] | Config file loading (`~/.config/blaze/serve.toml`) and merging |
//! | [`run`] | Orchestrator: serve static files, directory listing, search API |

pub mod cli;
pub mod config;
pub mod run;

pub use cli::ServeArgs;
pub use run::run;
pub use run::run_with_args;
