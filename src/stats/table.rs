//! Table output formatting for `blaze stats`.
//!
//! Provides [`print_table`] for rendering language statistics in a
//! human-readable columnar format with per-file detail support.

use anyhow::Result;
use tokei::{Language, LanguageType};

/// Print language statistics as a formatted table.
pub fn print_table(sorted: &[(&LanguageType, &Language)], show_files: bool) -> Result<()> {
    let mut total_files = 0usize;
    let mut total_lines = 0usize;
    let mut total_code = 0usize;
    let mut total_comments = 0usize;
    let mut total_blanks = 0usize;

    let max_name_len = sorted
        .iter()
        .map(|(t, _)| t.name().len())
        .max()
        .unwrap_or(10)
        .max(8);

    let separator = "=".repeat(79);
    println!("{separator}");
    println!(
        " {:<width$} {:>8} {:>10} {:>10} {:>12} {:>10}",
        "Language",
        "Files",
        "Lines",
        "Code",
        "Comments",
        "Blanks",
        width = max_name_len
    );
    println!("{separator}");

    for (lang_type, lang) in sorted {
        let lines = lang.code + lang.comments + lang.blanks;
        total_files += lang.reports.len();
        total_lines += lines;
        total_code += lang.code;
        total_comments += lang.comments;
        total_blanks += lang.blanks;

        println!(
            " {:<width$} {:>8} {:>10} {:>10} {:>12} {:>10}",
            lang_type.name(),
            lang.reports.len(),
            lines,
            lang.code,
            lang.comments,
            lang.blanks,
            width = max_name_len
        );

        if show_files {
            for report in &lang.reports {
                let r_lines = report.stats.code + report.stats.comments + report.stats.blanks;
                println!(
                    "   {:>8} {:>10} {:>10} {:>10}  {}",
                    report.stats.code,
                    report.stats.comments,
                    report.stats.blanks,
                    r_lines,
                    report.name.display()
                );
            }
        }
    }

    println!("{separator}");
    println!(
        " {:<width$} {:>8} {:>10} {:>10} {:>12} {:>10}",
        "Total",
        total_files,
        total_lines,
        total_code,
        total_comments,
        total_blanks,
        width = max_name_len
    );
    println!("{separator}");

    Ok(())
}
