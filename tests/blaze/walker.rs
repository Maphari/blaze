use blazetools::cli::Args;
use blazetools::config::Config;
use blazetools::models::{FileType, MatchedFile};
use blazetools::walker::{collect_files, truncate_results};
use clap::Parser;
use std::path::PathBuf;
use std::time::SystemTime;

fn test_config(argv: &[&str]) -> Config {
    let args = Args::try_parse_from(argv).expect("valid args");
    Config::from_args(&args).expect("valid config")
}

#[test]
fn test_collect_files_basic() {
    let c = test_config(&["blaze", "src"]);
    let r = collect_files(&c).expect("collect");
    assert!(!r.is_empty());
}

#[test]
fn test_collect_files_exclude() {
    let c = test_config(&["blaze", "-E", "*.toml", "src"]);
    let r = collect_files(&c).expect("collect");
    for f in &r {
        let ext = f
            .path
            .extension()
            .map(|e| e.to_string_lossy())
            .unwrap_or_default();
        assert_ne!(ext, "toml");
    }
}

#[test]
fn test_truncate_results() {
    let mut r: Vec<MatchedFile> = (0..10)
        .map(|_| MatchedFile {
            path: PathBuf::from("/a"),
            file_type: FileType::File,
            size: 0,
            modified: SystemTime::now(),
            match_start: None,
            match_end: None,
            is_empty: false,
        })
        .collect();
    truncate_results(&mut r, 3);
    assert_eq!(r.len(), 3);
}
