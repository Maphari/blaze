//! File display logic and helper utilities for `blaze view`.
//!
//! Provides [`display_file`] for rendering a file with syntax highlighting,
//! line numbers, git markers, and decorations, plus supporting utilities
//! for character transformation, line wrapping, terminal sizing, and cache
//! handling.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::Path;

use anyhow::Result;

use crate::viewer::config::ViewerConfig;
use crate::viewer::git::get_git_diff_lines;
use crate::viewer::pager::Pager;
use crate::viewer::syntax::SyntaxHighlighter;

// ─── Output helpers ──────────────────────────────────────────────────────

/// Write raw bytes to the pager or stdout.
pub(crate) fn write_output(data: &[u8], pager: &Option<Pager>) -> Result<()> {
    if let Some(ref p) = pager {
        p.write(data)?;
    } else {
        io::stdout().write_all(data)?;
    }
    Ok(())
}

/// Write a line of text to the pager or stdout.
pub(crate) fn writeln_output(data: &str, pager: &Option<Pager>) -> Result<()> {
    if let Some(ref p) = pager {
        p.write(data.as_bytes())?;
        p.write(b"\n")?;
    } else {
        println!("{data}");
    }
    Ok(())
}

// ─── Display file ────────────────────────────────────────────────────────

/// Display a file (or stdin) with syntax highlighting, decorations, and git markers.
pub(crate) fn display_file<R: Read>(
    config: &ViewerConfig,
    highlighter: &SyntaxHighlighter,
    pager_handle: &Option<Pager>,
    reader: BufReader<R>,
    path: Option<&Path>,
    _file_idx: usize,
) -> Result<()> {
    let raw_lines: Vec<String> = reader.lines().map_while(Result::ok).collect();
    let total_lines = raw_lines.len();
    if total_lines == 0 {
        return Ok(());
    }

    let detected_lang = config
        .language
        .as_deref()
        .or_else(|| {
            path.and_then(|p| {
                let name = p.to_string_lossy();
                config.map_syntax.iter().find_map(|(pat, lang)| {
                    if glob_match(pat, &name) {
                        Some(lang.as_str())
                    } else {
                        None
                    }
                })
            })
        })
        .or_else(|| path.and_then(|p| p.extension()).and_then(|e| e.to_str()));

    if !config.binary_as_text && raw_lines.iter().any(|l| l.contains('\0')) {
        let filename: String = config.file_name.clone().unwrap_or_else(|| {
            path.and_then(|p| p.file_name())
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default()
        });
        writeln_output(
            &format!("{filename}: binary file (use --binary=as-text to view)"),
            pager_handle,
        )?;
        return Ok(());
    }

    let line_start = config.line_range.map(|(s, _)| s.max(1)).unwrap_or(1);
    let line_end = config
        .line_range
        .and_then(|(_, e)| e)
        .unwrap_or(total_lines)
        .min(total_lines);

    let git_changed_lines: Vec<usize> = if config.has_style("changes") && config.diff {
        path.map(get_git_diff_lines).unwrap_or_default()
    } else {
        vec![]
    };

    let show_header = config.has_style("header");
    let show_snip = config.snip;
    let mut last_shown_line: Option<usize> = None;

    let display_name: String = config.file_name.clone().unwrap_or_else(|| {
        path.and_then(|p| p.file_name())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default()
    });

    if show_header && !display_name.is_empty() {
        let lang_name = detected_lang.unwrap_or("text");
        let size_str = path
            .and_then(|p| fs::metadata(p).ok())
            .map(|m| human_file_size(m.len()))
            .unwrap_or_default();
        let header = format!(
            "{}{}  │ Language: {}  │ Size: {}",
            if config.has_style("grid") {
                " ─── "
            } else {
                ""
            },
            display_name,
            lang_name,
            size_str
        );
        writeln_output(&header, pager_handle)?;
        if config.has_style("grid") {
            let rule = "─".repeat(terminal_width().min(60));
            writeln_output(&rule, pager_handle)?;
        }
    }

    let mut blank_count = 0;

    for abs_lineno in line_start..=line_end {
        let idx = abs_lineno - 1;
        if idx >= raw_lines.len() {
            break;
        }

        let raw_line = &raw_lines[idx];

        if raw_line.trim().is_empty() {
            blank_count += 1;
            if config.squeeze_blank && blank_count > 1 {
                continue;
            }
        } else {
            blank_count = 0;
        }

        if show_snip {
            if let Some(last) = last_shown_line {
                if abs_lineno > last + 1 {
                    writeln_output("   ─── snip ───", pager_handle)?;
                }
            }
            last_shown_line = Some(abs_lineno);
        }

        let highlighted = if let Some(lang) = detected_lang {
            highlighter.highlight_line(raw_line, lang)
        } else {
            raw_line.clone()
        };

        let display_line = if config.show_all {
            if config.use_unicode_notation {
                show_all_chars_unicode(&highlighted)
            } else {
                show_all_chars(&highlighted)
            }
        } else {
            highlighted
        };

        let wrapped_lines = if config.wrap {
            wrap_line(&display_line, terminal_width())
        } else {
            vec![display_line]
        };

        let git_marker = if config.has_style("changes") {
            if git_changed_lines.contains(&abs_lineno) {
                '+'
            } else {
                ' '
            }
        } else {
            ' '
        };

        for (wrap_idx, segment) in wrapped_lines.iter().enumerate() {
            let mut prefix = String::new();

            if config.has_style("changes") {
                prefix.push(git_marker);
                prefix.push(' ');
            }

            if config.has_style("grid") {
                prefix.push('│');
                prefix.push(' ');
            }

            if config.has_style("numbers") {
                let width = line_end.to_string().len().max(4);
                if wrap_idx == 0 {
                    prefix = format!("{:>width$} {}", abs_lineno, prefix, width = width);
                } else {
                    prefix = format!("{:width$} {}", "", prefix, width = width);
                }
            }

            writeln_output(&format!("{}{}", prefix, segment), pager_handle)?;
        }
    }

    Ok(())
}

// ─── Helper utilities ────────────────────────────────────────────────────

/// Simple glob pattern matching for --map-syntax.
pub fn glob_match(pattern: &str, name: &str) -> bool {
    if !pattern.contains('*') && !pattern.contains('?') {
        return name == pattern;
    }
    let regex_str = format!(
        "^{}$",
        regex::escape(pattern)
            .replace(r"\*", ".*")
            .replace(r"\?", ".")
    );
    regex::Regex::new(&regex_str)
        .map(|re| re.is_match(name))
        .unwrap_or(false)
}

/// Show non-printable characters with caret notation (like `cat -A`).
pub fn show_all_chars(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\t' => r.push_str("^I"),
            '\r' => r.push_str("^M"),
            '\n' => {}
            c if c.is_control() => {
                r.push('^');
                r.push(((c as u8) ^ 0x40) as char);
            }
            c => r.push(c),
        }
    }
    r
}

/// Show non-printable characters with Unicode pictographs.
pub fn show_all_chars_unicode(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\t' => r.push('␉'),
            '\r' => r.push('␍'),
            '\n' => {}
            c if c.is_control() => {
                r.push('␀');
                r.push(((c as u8) ^ 0x40) as char);
            }
            c => r.push(c),
        }
    }
    r
}

/// Wrap a line at word boundaries within max_width.
pub fn wrap_line(s: &str, max_width: usize) -> Vec<String> {
    if max_width == 0 || s.len() <= max_width {
        return vec![s.to_string()];
    }
    let mut lines = Vec::new();
    let mut start = 0;
    while start < s.len() {
        let end = (start + max_width).min(s.len());
        if end < s.len() {
            if let Some(sp) = s[start..end].rfind(' ') {
                let bp = start + sp + 1;
                lines.push(s[start..bp].to_string());
                start = bp;
                continue;
            }
        }
        lines.push(s[start..end].to_string());
        start = end;
    }
    lines
}

/// Get the terminal width in characters.
fn terminal_width() -> usize {
    terminal_size::terminal_size()
        .map(|(w, _)| w.0 as usize)
        .unwrap_or(80)
}

/// Format file size in human-readable form (e.g. "1.5 MB").
pub fn human_file_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut i = 0;
    while size >= 1024.0 && i < UNITS.len() - 1 {
        size /= 1024.0;
        i += 1;
    }
    if i == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", size, UNITS[i])
    }
}

/// Handle --cache build/clear actions.
pub fn handle_cache(action: &str) -> Result<()> {
    match action {
        "build" => {
            eprintln!("blaze viewer uses built-in syntax definitions; no cache needed.");
            eprintln!("Use --list-languages to see available languages.");
        }
        "clear" => {
            eprintln!("blaze viewer uses built-in syntax definitions; no cache to clear.");
        }
        _ => anyhow::bail!("Unknown cache action '{}'. Use: build, clear", action),
    }
    Ok(())
}
