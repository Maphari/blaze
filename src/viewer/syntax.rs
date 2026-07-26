//! Syntax highlighting for the blaze file viewer.
//!
//! Uses `syntect` to provide Sublime Text-quality syntax highlighting
//! for hundreds of languages with customizable themes.

use anyhow::Result;
use syntect::easy::HighlightLines;
use syntect::highlighting::{Theme, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::as_24_bit_terminal_escaped;

/// Manages syntax definitions and highlighting.
#[derive(Debug)]
pub struct SyntaxHighlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
    theme_name: String,
    #[allow(dead_code)]
    tab_width: usize,
}

impl SyntaxHighlighter {
    /// Create a new syntax highlighter with the given theme.
    ///
    /// # Errors
    ///
    /// Returns an error if the theme cannot be found.
    pub fn new(theme_name: &str, tab_width: usize) -> Result<Self> {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let theme_set = ThemeSet::load_defaults();

        // Verify the theme exists
        if !theme_set.themes.contains_key(theme_name) {
            anyhow::bail!(
                "Unknown theme '{}'. Use --list-themes to see available themes.",
                theme_name
            );
        }

        Ok(SyntaxHighlighter {
            syntax_set,
            theme_set,
            theme_name: theme_name.to_string(),
            tab_width,
        })
    }

    /// Highlight a single line with the given language.
    ///
    /// Returns the line with ANSI escape codes for colors.
    pub fn highlight_line(&self, line: &str, language: &str) -> String {
        let syntax = self
            .syntax_set
            .find_syntax_by_token(language)
            .or_else(|| self.syntax_set.find_syntax_by_extension(language))
            .or_else(|| self.syntax_set.find_syntax_by_name(language))
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let theme = self
            .theme_set
            .themes
            .get(&self.theme_name)
            .unwrap_or_else(|| {
                // Fallback to the first available theme
                self.theme_set
                    .themes
                    .values()
                    .next()
                    .expect("at least one theme should be loaded")
            });

        let mut highlighter = HighlightLines::new(syntax, theme);

        // syntect's highlight_line returns ranges; convert to ANSI
        if let Ok(highlighted) = highlighter.highlight_line(line, &self.syntax_set) {
            as_24_bit_terminal_escaped(&highlighted[..], true)
        } else {
            line.to_string()
        }
    }

    /// Get the theme for use in other operations.
    pub fn theme(&self) -> Option<&Theme> {
        self.theme_set.themes.get(&self.theme_name)
    }

    /// List all available theme names.
    pub fn list_themes() -> Result<Vec<String>> {
        let theme_set = ThemeSet::load_defaults();
        let mut themes: Vec<String> = theme_set.themes.into_keys().collect();
        themes.sort();
        Ok(themes)
    }

    /// List all available language names (with file extensions).
    pub fn list_languages() -> Result<Vec<String>> {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let mut languages: Vec<String> = syntax_set
            .syntaxes()
            .iter()
            .map(|s| {
                let exts = s.file_extensions.join(", ");
                format!("{} ({})", s.name, exts)
            })
            .collect();
        languages.sort();
        Ok(languages)
    }
}
