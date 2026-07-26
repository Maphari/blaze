use anyhow::Result;
use clap::Parser;
use std::fs;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

use crate::log::cli::LogArgs;

pub fn run() -> Result<()> {
    let args = LogArgs::parse();
    run_with_args(args)
}

pub fn run_with_args(args: LogArgs) -> Result<()> {
    if args.files.is_empty() {
        // Read from stdin
        let stdin = std::io::stdin();
        let reader = BufReader::new(stdin.lock());
        process_lines(reader, &args, "<stdin>")?;
        return Ok(());
    }

    for file in &args.files {
        let path = Path::new(file);
        if !path.exists() {
            eprintln!("File not found: {}", file);
            continue;
        }

        // One-shot mode
        if !args.follow {
            let content = fs::read_to_string(path)?;
            let lines: Vec<&str> = content.lines().collect();
            let start = lines.len().saturating_sub(args.tail);
            for line in &lines[start..] {
                if matches_filter(line, &args) {
                    print_line(line, &args, file);
                }
            }
        }
    }

    // Follow mode
    if args.follow {
        follow_files(&args)?;
    }

    Ok(())
}

fn process_lines<R: BufRead>(reader: R, args: &LogArgs, source: &str) -> Result<()> {
    for line in reader.lines() {
        let line = line?;
        if matches_filter(&line, args) {
            print_line(&line, args, source);
        }
    }
    Ok(())
}

fn matches_filter(line: &str, args: &LogArgs) -> bool {
    let matched = match &args.filter {
        Some(pattern) => line.to_lowercase().contains(&pattern.to_lowercase()),
        None => true,
    };
    if args.invert_match {
        !matched
    } else {
        matched
    }
}

fn print_line(line: &str, args: &LogArgs, _source: &str) {
    match args.output.as_str() {
        "json" => {
            let entry = serde_json::json!({"line": line});
            println!("{}", serde_json::to_string(&entry).unwrap_or_default());
        }
        "csv" => {
            let escaped = line.replace('"', "\"\"");
            println!("\"{}\"", escaped);
        }
        _ => {
            if args.highlight && args.filter.is_some() {
                if let Some(pattern) = &args.filter {
                    let lower = line.to_lowercase();
                    if let Some(pos) = lower.find(&pattern.to_lowercase()) {
                        let before = &line[..pos];
                        let matched = &line[pos..pos + pattern.len()];
                        let after = &line[pos + pattern.len()..];
                        println!("{}\x1b[33m{}\x1b[0m{}", before, matched, after);
                        return;
                    }
                }
            }
            println!("{}", line);
        }
    }
}

fn follow_files(args: &LogArgs) -> Result<()> {
    let mut positions: Vec<(String, u64)> = Vec::new();

    for file in &args.files {
        let path = Path::new(file);
        if path.exists() {
            let len = fs::metadata(path)?.len();
            // Start from current end
            positions.push((file.clone(), len));
        }
    }

    loop {
        for (file_name, ref mut pos) in &mut positions {
            let path = Path::new(file_name);
            if !path.exists() {
                continue;
            }

            let current_len = fs::metadata(path)?.len();
            if current_len > *pos {
                let mut f = fs::File::open(path)?;
                f.seek(SeekFrom::Start(*pos))?;
                let reader = BufReader::new(f);
                for line in reader.lines().map_while(Result::ok) {
                    if matches_filter(&line, args) {
                        print_line(&line, args, file_name);
                    }
                }
                *pos = current_len;
            }
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}
