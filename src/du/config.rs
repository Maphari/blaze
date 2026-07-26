//! DU configuration: config file loading and merging.
//!
//! Provides [`DuConfigFile`], [`load_config_file`], and helpers to
//! merge config-file settings with CLI arguments.

use std::fs;

use serde::Deserialize;

use crate::du::cli::DuArgs;
use crate::du::run::Merged;

// ─── Config file format ──────────────────────────────────────────────────

#[derive(Debug, Default, Deserialize)]
pub struct DuConfigFile {
    /// Maximum depth to descend.
    pub max_depth: Option<usize>,
    /// Minimum depth to display.
    pub min_depth: Option<usize>,
    /// Max size filter.
    pub max_size: Option<String>,
    /// Min size filter.
    pub min_size: Option<String>,
    /// Exclude patterns.
    pub exclude: Option<Vec<String>>,
    /// Sort column (name, size).
    pub sort: Option<String>,
    /// Reverse sort.
    pub reverse: Option<bool>,
    /// Use SI units.
    pub si: Option<bool>,
    /// Show apparent size.
    pub apparent_size: Option<bool>,
    /// Hide header.
    pub no_header: Option<bool>,
    /// Limit entries.
    pub limit: Option<usize>,
    /// Follow symlinks.
    pub follow: Option<bool>,
    /// Include hidden files.
    pub all: Option<bool>,
}

/// Load the du config file from `~/.config/blaze/du.toml`.
pub fn load_config_file() -> DuConfigFile {
    let config_path = dirs::config_dir().map(|p| p.join("blaze").join("du.toml"));

    if let Some(path) = config_path {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(config) = toml::from_str(&content) {
                return config;
            }
        }
    }
    DuConfigFile::default()
}

/// Merge config-file settings into CLI args.
pub fn merge_config(args: &DuArgs, config_file: &DuConfigFile) -> Merged {
    let si = args.si || config_file.si.unwrap_or(false);
    let apparent_size = args.apparent_size || config_file.apparent_size.unwrap_or(false);
    let no_header = args.no_header || config_file.no_header.unwrap_or(false);
    let limit = args.limit.or(config_file.limit);

    // Parse size thresholds
    let min_size = args
        .min_size
        .as_deref()
        .or(config_file.min_size.as_deref())
        .and_then(crate::du::run::parse_size)
        .unwrap_or(0);

    let max_size = args
        .max_size
        .as_deref()
        .or(config_file.max_size.as_deref())
        .and_then(crate::du::run::parse_size)
        .unwrap_or(u64::MAX);

    Merged {
        no_header,
        si,
        apparent_size,
        min_size,
        max_size,
        limit,
    }
}
