//! Serve configuration: config file loading and merging.
//!
//! Provides [`ServeConfigFile`], [`load_config_file`], and helpers to
//! merge config-file settings with CLI arguments.

use std::fs;

use serde::Deserialize;

use crate::serve::cli::ServeArgs;

// ─── Config file format ──────────────────────────────────────────────────

#[derive(Debug, Default, Deserialize)]
pub struct ServeConfigFile {
    /// Port to listen on.
    pub port: Option<u16>,
    /// Host address to bind to.
    pub host: Option<String>,
    /// Root directory to serve.
    pub dir: Option<String>,
    /// Disable directory listing.
    pub no_listing: Option<bool>,
    /// Don't follow symlinks.
    pub no_symlinks: Option<bool>,
    /// Enable CORS.
    pub cors: Option<bool>,
    /// Enable request logging.
    pub log: Option<bool>,
    /// Basic auth credentials (username:password).
    pub auth: Option<String>,
    /// Open browser on start.
    pub open: Option<bool>,
}

/// Load the serve config file from `~/.config/blaze/serve.toml`.
pub fn load_config_file() -> ServeConfigFile {
    let config_path = dirs::config_dir().map(|p| p.join("blaze").join("serve.toml"));

    if let Some(path) = config_path {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(config) = toml::from_str(&content) {
                return config;
            }
        }
    }
    ServeConfigFile::default()
}

/// Merge config-file settings into CLI args.
pub fn merge_config(args: &ServeArgs, config_file: &ServeConfigFile) -> ServeConfig {
    ServeConfig {
        port: args.port,
        host: args.host.clone(),
        dir: std::path::PathBuf::from(&args.dir),
        no_listing: args.no_listing || config_file.no_listing.unwrap_or(false),
        no_symlinks: args.no_symlinks || config_file.no_symlinks.unwrap_or(false),
        cors: args.cors || config_file.cors.unwrap_or(false),
        log: args.log || config_file.log.unwrap_or(false),
        auth: args.auth.clone().or_else(|| config_file.auth.clone()),
        open: args.open || config_file.open.unwrap_or(false),
    }
}

#[derive(Debug)]
pub struct ServeConfig {
    pub port: u16,
    pub host: String,
    pub dir: std::path::PathBuf,
    pub no_listing: bool,
    pub no_symlinks: bool,
    pub cors: bool,
    pub log: bool,
    pub auth: Option<String>,
    pub open: bool,
}
