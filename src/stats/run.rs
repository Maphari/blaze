//! Orchestrator for `blaze stats`.
//!
//! Parses CLI arguments, collects language statistics via `tokei`,
//! filters and sorts results, then dispatches to table or JSON output
//! (optionally with COCOMO and/or Git insights).

use std::cmp::Reverse;
use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use tokei::{Config, Language, LanguageType, Languages};

use crate::stats::cli::StatsArgs;
use crate::stats::cocomo::{compute_cocomo, print_cocomo};
use crate::stats::git::{collect_git_insights, print_git_insights};
use crate::stats::json::{print_json, print_json_with_cocomo};
use crate::stats::languages::print_languages;
use crate::stats::table::print_table;

/// Run `blaze stats` with arguments parsed from the environment.
pub fn run() -> Result<()> {
    let args = StatsArgs::parse();
    run_with_args(args)
}

/// Run `blaze stats` with already-parsed arguments.
pub fn run_with_args(args: StatsArgs) -> Result<()> {
    if args.list_languages {
        print_languages();
        return Ok(());
    }

    let paths: Vec<PathBuf> = if args.paths.is_empty() {
        vec![std::env::current_dir()?]
    } else {
        args.paths.clone()
    };

    let tokei_config = Config {
        hidden: Some(args.hidden),
        no_ignore: if args.no_ignore { Some(true) } else { None },
        ..Config::default()
    };

    let ignored: Vec<&str> = args.exclude.iter().map(|s| s.as_str()).collect();

    let mut languages = Languages::new();
    let path_refs: Vec<&std::path::Path> = paths.iter().map(|p| p.as_path()).collect();
    languages.get_statistics(&path_refs, &ignored, &tokei_config);

    let filtered: Vec<(&LanguageType, &Language)> = if let Some(ref filter) = args.languages {
        let wanted: Vec<String> = filter.split(',').map(|s| s.trim().to_lowercase()).collect();
        languages
            .iter()
            .filter(|(lang_type, _)| {
                let name = lang_type.name().to_lowercase();
                wanted.contains(&name) || wanted.iter().any(|w| name.contains(w))
            })
            .collect()
    } else {
        languages.iter().collect()
    };

    if filtered.is_empty() {
        if languages.iter().count() == 0 {
            eprintln!("No code files found.");
        } else {
            eprintln!(
                "No languages matched the filter '{}'.",
                args.languages.unwrap_or_default()
            );
        }
        return Ok(());
    }

    let mut sorted: Vec<(&LanguageType, &Language)> = filtered;
    match args.sort.as_str() {
        "files" => sorted.sort_by_key(|(_, l)| Reverse(l.reports.len())),
        "lines" => {
            sorted.sort_by_key(|(_, l)| Reverse(l.code + l.comments + l.blanks));
        }
        "code" => sorted.sort_by_key(|(_, l)| Reverse(l.code)),
        "comments" => sorted.sort_by_key(|(_, l)| Reverse(l.comments)),
        "blanks" => sorted.sort_by_key(|(_, l)| Reverse(l.blanks)),
        _ => sorted.sort_by_cached_key(|a| a.0.name().to_lowercase()),
    }

    let git_data = if args.git {
        Some(collect_git_insights(&paths))
    } else {
        None
    };

    if args.cocomo {
        let total_code: usize = sorted.iter().map(|(_, l)| l.code).sum();
        if total_code > 0 {
            let estimates = compute_cocomo(total_code as f64, args.salary);
            if args.json {
                print_json_with_cocomo(&sorted, args.files, &estimates, git_data.as_ref())?;
            } else {
                print_table(&sorted, args.files)?;
                print_cocomo(&estimates)?;
                if let Some((ref authors, ref churn)) = git_data {
                    print_git_insights(authors, churn)?;
                }
            }
        } else if args.json {
            print_json(&sorted, args.files, git_data.as_ref())?;
        } else {
            print_table(&sorted, args.files)?;
            if let Some((ref authors, ref churn)) = git_data {
                print_git_insights(authors, churn)?;
            }
        }
    } else if args.json {
        print_json(&sorted, args.files, git_data.as_ref())?;
    } else {
        print_table(&sorted, args.files)?;
        if let Some((ref authors, ref churn)) = git_data {
            print_git_insights(authors, churn)?;
        }
    }

    Ok(())
}
