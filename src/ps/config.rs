//! PS configuration: config file loading, column resolution.
//!
//! Provides [`PsConfigFile`], [`load_config_file`], and helpers to
//! merge config-file settings with CLI arguments.

use std::fs;

use serde::Deserialize;

use crate::ps::cli::{ColumnSelection, PsArgs};

// ─── Config file format ──────────────────────────────────────────────────

#[derive(Debug, Default, Deserialize)]
pub struct PsConfigFile {
    /// Default columns to display (overrides --long layout).
    pub columns: Option<Vec<String>>,
    /// Default sort column.
    pub sort: Option<String>,
    /// Default to tree view.
    pub tree: Option<bool>,
    /// Default to long mode.
    pub long: Option<bool>,
    /// Hide header row by default.
    pub no_header: Option<bool>,
    /// Max processes to show.
    pub limit: Option<usize>,
    /// Watch interval in seconds.
    pub watch_interval: Option<f32>,
}

/// Load the ps config file from `~/.config/blaze/ps.toml`.
pub(crate) fn load_config_file() -> PsConfigFile {
    let config_path = dirs::config_dir().map(|p| p.join("blaze").join("ps.toml"));

    if let Some(path) = config_path {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(config) = toml::from_str(&content) {
                return config;
            }
        }
    }
    PsConfigFile::default()
}

/// Resolve which columns to display, merging config file with CLI args.
///
/// Returns `None` to indicate "use built-in defaults" (compact or long).
pub fn resolve_columns(args: &PsArgs, config_file: &PsConfigFile) -> Option<Vec<ColumnSelection>> {
    let col_names = if !args.columns.is_empty() {
        return Some(
            args.columns
                .iter()
                .filter_map(|name| ColumnSelection::from_name(name))
                .collect(),
        );
    } else {
        let cfg_cols = config_file.columns.as_ref()?;
        cfg_cols.clone()
    };

    let parsed: Vec<ColumnSelection> = col_names
        .iter()
        .filter_map(|name| ColumnSelection::from_name(name))
        .collect();

    Some(parsed).filter(|p| !p.is_empty())
}

/// Merge config-file settings into CLI args (for fields not explicitly set).
pub fn merge_config(args: &PsArgs, config_file: &PsConfigFile) -> MergedSettings {
    MergedSettings {
        no_header: args.no_header || config_file.no_header.unwrap_or(false),
        limit: args.limit.or(config_file.limit),
    }
}

#[derive(Debug)]
pub struct MergedSettings {
    pub no_header: bool,
    pub limit: Option<usize>,
}
