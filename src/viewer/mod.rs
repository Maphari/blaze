//! # blaze-view — A `bat`-like file viewer
//!
//! Displays files with syntax highlighting, line numbers, git markers,
//! paging, and full style component control.
//!
//! ## Architecture
//!
//! | Module | Responsibility |
//! |--------|---------------|
//! | [`cli`] | CLI argument parsing (`ViewArgs`, `parse_style`) |
//! | [`config`] | Viewer configuration (config file, `ViewerConfig`, theme) |
//! | [`syntax`] | Syntax highlighting via `syntect` |
//! | [`printer`] | Output rendering (headers, decorations, git markers) |
//! | [`pager`] | Paging via `less` |
//! | [`display`] | File display logic and helpers |
//! | [`git`] | Git diff helper |

pub mod cli;
pub mod config;
pub mod display;
pub mod git;
pub mod pager;
pub mod printer;
pub mod syntax;

pub use cli::ViewArgs;

use std::io::{self, BufReader};

use anyhow::Result;
use clap::Parser;

use crate::viewer::config::ViewerConfig;
use crate::viewer::display::{display_file, handle_cache, write_output};
use crate::viewer::pager::Pager;
use crate::viewer::syntax::SyntaxHighlighter;

/// Run `blaze view` with arguments parsed from the environment.
pub fn run() -> Result<()> {
    let args = cli::ViewArgs::parse();
    run_with_args(args)
}

/// Run `blaze view` with already-parsed arguments.
pub fn run_with_args(args: ViewArgs) -> Result<()> {
    // Handle meta commands
    if args.list_themes {
        let themes = SyntaxHighlighter::list_themes()?;
        for t in themes {
            println!("{t}");
        }
        return Ok(());
    }
    if args.list_languages {
        let langs = SyntaxHighlighter::list_languages()?;
        for l in langs {
            println!("{l}");
        }
        return Ok(());
    }
    if let Some(action) = &args.cache {
        return handle_cache(action);
    }
    if args.config_file {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze").join("viewer.toml")) {
            println!("{}", path.display());
        }
        return Ok(());
    }
    if args.config_dir {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze")) {
            println!("{}", path.display());
        }
        return Ok(());
    }

    let config = ViewerConfig::from_args(&args);
    let highlighter = SyntaxHighlighter::new(&config.theme, config.tab_width)?;

    let pager_handle = if config.use_pager {
        Some(Pager::spawn(config.pager_command.as_deref())?)
    } else {
        None
    };

    let is_stdin = config.files.len() == 1 && config.files[0].to_string_lossy() == "-";
    let files = if config.files.is_empty() || is_stdin {
        vec![None]
    } else {
        config.files.iter().map(|p| Some(p.clone())).collect()
    };

    for (file_idx, file_opt) in files.iter().enumerate() {
        if file_idx > 0 {
            write_output(b"\n", &pager_handle)?;
        }

        match file_opt {
            Some(path) if path.to_string_lossy() == "-" => {
                let reader = BufReader::new(io::stdin().lock());
                display_file(&config, &highlighter, &pager_handle, reader, None, file_idx)?;
            }
            Some(path) => {
                let file = match std::fs::File::open(path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("Failed to open '{}': {e}", path.display());
                        continue;
                    }
                };
                let reader = BufReader::new(file);
                display_file(
                    &config,
                    &highlighter,
                    &pager_handle,
                    reader,
                    Some(path),
                    file_idx,
                )?;
            }
            None => {
                let reader = BufReader::new(io::stdin().lock());
                display_file(&config, &highlighter, &pager_handle, reader, None, file_idx)?;
            }
        }
    }

    if let Some(pager) = pager_handle {
        pager.wait()?;
    }
    Ok(())
}
