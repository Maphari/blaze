//! Shell configuration: config file loading and merging.
//!
//! Provides [`ShellConfigFile`], [`load_config_file`], and helpers to
//! apply config-file settings to the shell's runtime behaviour.
//!
//! ## Config file location
//!
//! `~/.config/blaze/shell.toml` (Linux/macOS) or equivalent via `dirs::config_dir()`.

use std::fs;

use serde::Deserialize;

use crate::shell::cli::ShellArgs;

/// Config file fields for `blaze shell`.
///
/// All fields are optional; any field not set in the file keeps its
/// CLI default.
#[derive(Debug, Default, Deserialize)]
pub struct ShellConfigFile {
    /// Custom prompt string (default: `blaze> `)
    pub prompt: Option<String>,

    /// Number of history entries to keep (default: 1000)
    pub history_size: Option<usize>,

    /// Disable colored output (default: false)
    pub monochrome: Option<bool>,

    /// Show debug information (default: false)
    pub debug: Option<bool>,

    /// ANSI color for the prompt text (default: cyan / `\x1b[36m`)
    pub prompt_color: Option<String>,

    /// ANSI color for error messages (default: red / `\x1b[31m`)
    pub error_color: Option<String>,
}

/// Load the shell config file from `~/.config/blaze/shell.toml`.
///
/// Returns a default [`ShellConfigFile`] if the file does not exist
/// or cannot be parsed.
pub(crate) fn load_config_file() -> ShellConfigFile {
    let config_path = dirs::config_dir().map(|p| p.join("blaze").join("shell.toml"));

    if let Some(path) = config_path {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(config) = toml::from_str(&content) {
                return config;
            }
        }
    }
    ShellConfigFile::default()
}

/// Merge config-file settings into a [`MergedShellConfig`].
///
/// CLI arguments take precedence over config-file values.
pub fn merge_config(args: &ShellArgs, config_file: &ShellConfigFile) -> MergedShellConfig {
    MergedShellConfig {
        prompt: args.prompt.clone().or_else(|| config_file.prompt.clone()),
        history_size: Some(args.history_size)
            .filter(|&v| v != 1000)
            .or(config_file.history_size)
            .unwrap_or(1000),
        monochrome: args.monochrome || config_file.monochrome.unwrap_or(false),
        debug: args.debug || config_file.debug.unwrap_or(false),
        prompt_color: config_file.prompt_color.clone(),
        error_color: config_file.error_color.clone(),
    }
}

/// Merged shell configuration, ready for use at runtime.
#[derive(Debug, Default)]
pub struct MergedShellConfig {
    /// The prompt string (e.g. `"blaze> "`).
    pub prompt: Option<String>,
    /// Maximum history entries.
    pub history_size: usize,
    /// Whether to disable coloured output.
    pub monochrome: bool,
    /// Whether to show debug information.
    pub debug: bool,
    /// Optional custom ANSI colour for the prompt.
    pub prompt_color: Option<String>,
    /// Optional custom ANSI colour for error messages.
    pub error_color: Option<String>,
}

impl MergedShellConfig {
    /// Build a coloured prompt string, or a plain one if monochrome.
    pub fn colored_prompt(&self) -> String {
        let p = self.prompt.as_deref().unwrap_or("blaze> ");
        if self.monochrome {
            p.to_string()
        } else {
            let color = self.prompt_color.as_deref().unwrap_or("\x1b[36m");
            let reset = "\x1b[0m";
            format!("{color}{p}{reset}")
        }
    }

    /// Get the ANSI escape for error colour, or empty string if monochrome.
    pub fn error_color(&self) -> &str {
        if self.monochrome {
            ""
        } else {
            self.error_color.as_deref().unwrap_or("\x1b[31m")
        }
    }

    /// Get the ANSI reset string.
    pub fn reset(&self) -> &str {
        if self.monochrome {
            ""
        } else {
            "\x1b[0m"
        }
    }

    /// Get the ANSI cyan equivalent (prompt colour or default cyan).
    pub fn cyan(&self) -> &str {
        if self.monochrome {
            ""
        } else {
            self.prompt_color.as_deref().unwrap_or("\x1b[36m")
        }
    }
}
