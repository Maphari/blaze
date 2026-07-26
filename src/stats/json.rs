//! JSON output formatting for `blaze stats`.
//!
//! Provides [`print_json`] and [`print_json_with_cocomo`] for serializing
//! language statistics (and optionally COCOMO and Git insights) to JSON.

use anyhow::Result;
use serde::Serialize;
use tokei::{Language, LanguageType};

use crate::stats::cocomo::CocomoEstimate;
use crate::stats::git::{AuthorStats, FileChurn};

// ─── JSON types ──────────────────────────────────────────────────────────

#[derive(Serialize)]
pub(crate) struct TotalStats {
    pub(crate) files: usize,
    pub(crate) lines: usize,
    pub(crate) code: usize,
    pub(crate) comments: usize,
    pub(crate) blanks: usize,
}

#[derive(Serialize)]
pub(crate) struct LanguageStats<'a> {
    pub(crate) name: &'a str,
    pub(crate) files: usize,
    pub(crate) lines: usize,
    pub(crate) code: usize,
    pub(crate) comments: usize,
    pub(crate) blanks: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) reports: Option<Vec<FileReport>>,
}

#[derive(Serialize)]
pub(crate) struct FileReport {
    pub(crate) name: String,
    pub(crate) blanks: usize,
    pub(crate) code: usize,
    pub(crate) comments: usize,
}

#[derive(Serialize)]
pub(crate) struct GitJson {
    pub(crate) authors: Vec<GitAuthorJson>,
    pub(crate) churn: Vec<GitChurnJson>,
}

#[derive(Serialize)]
pub(crate) struct GitAuthorJson {
    pub(crate) name: String,
    pub(crate) commits: usize,
}

#[derive(Serialize)]
pub(crate) struct GitChurnJson {
    pub(crate) file: String,
    pub(crate) commits: usize,
}

#[derive(Serialize)]
struct JsonOutput<'a> {
    total: TotalStats,
    languages: Vec<LanguageStats<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    git: Option<GitJson>,
}

#[derive(Serialize)]
struct JsonOutputWithCocomo<'a> {
    total: TotalStats,
    languages: Vec<LanguageStats<'a>>,
    cocomo: Vec<CocomoJson>,
    #[serde(skip_serializing_if = "Option::is_none")]
    git: Option<GitJson>,
}

#[derive(Serialize)]
struct CocomoJson {
    mode: String,
    description: String,
    person_months: f64,
    duration_months: f64,
    team_size: f64,
    cost_usd: f64,
}

// ─── Build helpers ───────────────────────────────────────────────────────

fn build_language_stats<'a>(
    sorted: &'a [(&LanguageType, &Language)],
    show_files: bool,
    total: &mut TotalStats,
) -> Vec<LanguageStats<'a>> {
    sorted
        .iter()
        .map(|(lang_type, lang)| {
            let lines = lang.code + lang.comments + lang.blanks;
            total.files += lang.reports.len();
            total.lines += lines;
            total.code += lang.code;
            total.comments += lang.comments;
            total.blanks += lang.blanks;

            let reports = if show_files {
                Some(
                    lang.reports
                        .iter()
                        .map(|r| FileReport {
                            name: r.name.display().to_string(),
                            blanks: r.stats.blanks,
                            code: r.stats.code,
                            comments: r.stats.comments,
                        })
                        .collect(),
                )
            } else {
                None
            };

            LanguageStats {
                name: lang_type.name(),
                files: lang.reports.len(),
                lines,
                code: lang.code,
                comments: lang.comments,
                blanks: lang.blanks,
                reports,
            }
        })
        .collect()
}

fn build_git_json(git_insights: &(Vec<AuthorStats>, Vec<FileChurn>)) -> GitJson {
    let (authors, churn) = git_insights;
    GitJson {
        authors: authors
            .iter()
            .map(|a| GitAuthorJson {
                name: a.name.clone(),
                commits: a.commits,
            })
            .collect(),
        churn: churn
            .iter()
            .map(|f| GitChurnJson {
                file: f.path.clone(),
                commits: f.commits,
            })
            .collect(),
    }
}

// ─── Print functions ─────────────────────────────────────────────────────

/// Print language statistics as JSON.
pub fn print_json(
    sorted: &[(&LanguageType, &Language)],
    show_files: bool,
    git_insights: Option<&(Vec<AuthorStats>, Vec<FileChurn>)>,
) -> Result<()> {
    let mut total = TotalStats {
        files: 0,
        lines: 0,
        code: 0,
        comments: 0,
        blanks: 0,
    };
    let languages = build_language_stats(sorted, show_files, &mut total);

    let git = git_insights.map(build_git_json);
    let output = JsonOutput {
        total,
        languages,
        git,
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}

/// Print language statistics and COCOMO estimates as JSON.
pub fn print_json_with_cocomo(
    sorted: &[(&LanguageType, &Language)],
    show_files: bool,
    cocomo_estimates: &[CocomoEstimate],
    git_insights: Option<&(Vec<AuthorStats>, Vec<FileChurn>)>,
) -> Result<()> {
    let mut total = TotalStats {
        files: 0,
        lines: 0,
        code: 0,
        comments: 0,
        blanks: 0,
    };
    let languages = build_language_stats(sorted, show_files, &mut total);

    let cocomo: Vec<CocomoJson> = cocomo_estimates
        .iter()
        .map(|e| CocomoJson {
            mode: e.name.to_string(),
            description: e.description.to_string(),
            person_months: (e.person_months * 10.0).round() / 10.0,
            duration_months: (e.duration_months * 10.0).round() / 10.0,
            team_size: (e.team_size * 10.0).round() / 10.0,
            cost_usd: e.cost_dollars.round(),
        })
        .collect();

    let git = git_insights.map(build_git_json);
    let output = JsonOutputWithCocomo {
        total,
        languages,
        cocomo,
        git,
    };
    println!("{}", serde_json::to_string_pretty(&output)?);
    Ok(())
}
