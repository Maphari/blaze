//! Viewer configuration: config file loading, ViewerConfig building, theme resolution.
//!
//! Provides [`ViewerConfig`], [`load_config_file`], [`resolve_theme`], and
//! [`parse_range`] for converting CLI args into runtime configuration.

use std::fs;
use std::io;
use std::io::IsTerminal;
use std::path::PathBuf;

use serde::Deserialize;

use crate::viewer::cli::{parse_style, ViewArgs};

// ─── Config file format ──────────────────────────────────────────────────

#[derive(Debug, Default, Deserialize)]
pub struct ViewerConfigFile {
    pub(crate) theme: Option<String>,
    pub(crate) theme_dark: Option<String>,
    pub(crate) theme_light: Option<String>,
    pub(crate) style: Option<String>,
    #[allow(dead_code)]
    pub(crate) paging: Option<String>,
    pub(crate) pager: Option<String>,
    #[allow(dead_code)]
    pub(crate) tabs: Option<usize>,
    #[allow(dead_code)]
    pub(crate) wrap: Option<String>,
    #[allow(dead_code)]
    pub(crate) color: Option<String>,
    #[allow(dead_code)]
    pub(crate) binary: Option<String>,
    #[allow(dead_code)]
    pub(crate) nonprintable_notation: Option<String>,
    pub(crate) map_syntax: Option<Vec<String>>,
}

/// Load the viewer config file from `~/.config/blaze/viewer.toml`.
pub fn load_config_file() -> ViewerConfigFile {
    let config_path = dirs::config_dir().map(|p| p.join("blaze").join("viewer.toml"));

    if let Some(path) = config_path {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(config) = toml::from_str(&content) {
                return config;
            }
        }
    }
    ViewerConfigFile::default()
}

/// Resolve the theme from CLI args or config file, with dark/light detection.
pub(crate) fn resolve_theme(args: &ViewArgs, config_file: &ViewerConfigFile) -> String {
    if let Some(t) = &args.theme {
        return t.clone();
    }
    let is_dark = std::env::var("COLORFGBG")
        .ok()
        .and_then(|s| s.split(';').next_back().map(|s| s.to_string()))
        .map(|bg| bg == "0" || bg == "8" || bg == "10")
        .unwrap_or(true);

    if is_dark {
        if let Some(t) = &args.theme_dark {
            return t.clone();
        }
        if let Some(t) = &config_file.theme_dark {
            return t.clone();
        }
    } else {
        if let Some(t) = &args.theme_light {
            return t.clone();
        }
        if let Some(t) = &config_file.theme_light {
            return t.clone();
        }
    }
    config_file
        .theme
        .clone()
        .unwrap_or_else(|| "Solarized (dark)".to_string())
}

/// Parse a line range string like `10:20`, `:30`, or `40:`.
pub fn parse_range(s: &str) -> Option<(usize, Option<usize>)> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    if let Some((start, end)) = s.split_once(':') {
        let start = start.trim().parse().ok()?;
        let end = if end.trim().is_empty() {
            None
        } else {
            Some(end.trim().parse().ok()?)
        };
        Some((start, end))
    } else {
        Some((s.parse().ok()?, None))
    }
}

// ─── ViewerConfig ────────────────────────────────────────────────────────

pub struct ViewerConfig {
    pub files: Vec<PathBuf>,
    pub language: Option<String>,
    pub theme: String,
    pub style_components: Vec<String>,
    pub line_range: Option<(usize, Option<usize>)>,
    pub highlight_line: Option<(usize, Option<usize>)>,
    pub show_all: bool,
    pub use_pager: bool,
    pub pager_command: Option<String>,
    pub tab_width: usize,
    pub wrap: bool,
    pub is_piped: bool,
    pub color_always: bool,
    pub file_name: Option<String>,
    pub squeeze_blank: bool,
    pub binary_as_text: bool,
    pub use_unicode_notation: bool,
    pub map_syntax: Vec<(String, String)>,
    pub diff: bool,
    pub diff_context: usize,
    pub snip: bool,
}

impl ViewerConfig {
    /// Build a ViewerConfig from CLI args, merging with config file settings.
    pub(crate) fn from_args(args: &ViewArgs) -> Self {
        let config_file = if args.no_config {
            ViewerConfigFile::default()
        } else {
            load_config_file()
        };

        let theme = resolve_theme(args, &config_file);

        let style_str = args
            .style
            .clone()
            .or(config_file.style.clone())
            .unwrap_or_else(|| "default".to_string());

        let mut style_components = parse_style(&style_str);

        if args.plain {
            style_components = vec![];
        }
        if args.no_line_numbers {
            style_components.retain(|s| s != "numbers");
        }

        let line_range = args.line_range.as_ref().and_then(|s| parse_range(s));
        let highlight_line = args.highlight_line.as_ref().and_then(|s| parse_range(s));

        let is_piped = !io::stdout().is_terminal();
        let use_pager = match args.paging.as_str() {
            "always" => true,
            "never" => false,
            _ => !is_piped,
        };

        let wrap = if args.chop_long_lines {
            false
        } else {
            match args.wrap.as_str() {
                "never" => false,
                "always" => true,
                _ => !is_piped,
            }
        };

        let color_always =
            args.color.as_str() == "always" || (args.color.as_str() == "auto" && !is_piped);

        let binary_as_text = args.binary.as_str() == "as-text";
        let use_unicode_notation = args.nonprintable_notation.as_str() == "unicode";

        let map_syntax: Vec<(String, String)> = args
            .map_syntax
            .iter()
            .chain(config_file.map_syntax.as_deref().unwrap_or(&[]))
            .filter_map(|entry| {
                entry
                    .split_once(':')
                    .map(|(pat, lang)| (pat.trim().to_string(), lang.trim().to_string()))
            })
            .collect();

        let snip = style_components.contains(&"snip".to_string());

        ViewerConfig {
            files: args.files.clone(),
            language: args.language.clone(),
            theme,
            style_components,
            line_range,
            highlight_line,
            show_all: args.show_all,
            use_pager,
            pager_command: args.pager.clone().or(config_file.pager),
            tab_width: args.tab_width,
            wrap,
            is_piped,
            color_always,
            file_name: args.file_name.clone(),
            squeeze_blank: args.squeeze_blank,
            binary_as_text,
            use_unicode_notation,
            map_syntax,
            diff: args.diff,
            diff_context: args.diff_context,
            snip,
        }
    }

    pub(crate) fn has_style(&self, component: &str) -> bool {
        self.style_components.contains(&component.to_string())
    }
}
