use anyhow::Result;
use clap::Parser;
use regex::Regex;
use std::fs;
use std::path::Path;

use crate::rename::cli::RenameArgs;

pub fn run() -> Result<()> {
    let args = RenameArgs::parse();
    run_with_args(args)
}

pub fn run_with_args(args: RenameArgs) -> Result<()> {
    let files = if args.files.is_empty() {
        // Scan current directory
        let mut entries: Vec<String> = fs::read_dir(".")?
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| !n.starts_with('.'))
            .collect();
        entries.sort();
        entries
    } else {
        args.files.clone()
    };

    let re = if args.regex {
        Some(Regex::new(&args.pattern)?)
    } else {
        None
    };

    let mut renamed = 0u64;

    for filename in &files {
        let path = Path::new(filename);
        let name = path
            .file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default()
            .to_string();

        let new_name = if let Some(ref re) = re {
            re.replace_all(&name, &args.replacement).to_string()
        } else {
            name.replace(&args.pattern, &args.replacement)
        };

        if new_name.is_empty() || new_name == name {
            continue;
        }

        let parent = path.parent().unwrap_or(Path::new("."));
        let new_path = parent.join(&new_name);

        if new_path.exists() && !args.force {
            eprintln!(
                "  Skipped: {} → {} (target exists, use --force)",
                name, new_name
            );
            continue;
        }

        if args.dry_run {
            println!("  Would rename: {} → {}", name, new_name);
        } else {
            match fs::rename(path, &new_path) {
                Ok(_) => {
                    println!("  Renamed: {} → {}", name, new_name);
                    renamed += 1;
                }
                Err(e) => {
                    eprintln!("  Failed: {} → {} ({})", name, new_name, e);
                }
            }
        }
    }

    if !args.dry_run {
        println!(
            "\nRenamed {} file{}",
            renamed,
            if renamed == 1 { "" } else { "s" }
        );
    }

    Ok(())
}
