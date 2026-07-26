use blazetools::cli::Args;
use blazetools::config::Config;
use blazetools::formatter::Formatter;
use blazetools::generate_completions;
use blazetools::walker::{collect_files, sort_results, truncate_results};
use clap::Parser;

#[test]
fn test_full_pipeline_via_public_api() {
    let args = Args::try_parse_from(["blaze", "src"]).expect("should parse");
    let config = Config::from_args(&args).expect("config should build");
    let mut results = collect_files(&config).expect("should collect files");
    sort_results(&mut results, config.sort_by_modified);
    let formatter = Formatter::new(&config);
    let count = formatter.print_all(&results).expect("should print");
    assert!(count > 0, "should find files in src/");
}

#[test]
fn test_pipeline_with_glob() {
    let args = Args::try_parse_from(["blaze", "-g", "*.rs", "src"]).expect("should parse");
    let config = Config::from_args(&args).expect("config should build");
    let results = collect_files(&config).expect("should collect files");
    assert!(!results.is_empty(), "should find .rs files with glob");
    for file in &results {
        let name = file.path.file_name().unwrap().to_string_lossy();
        assert!(name.ends_with(".rs"));
    }
}

#[test]
fn test_pipeline_with_exclude() {
    let args = Args::try_parse_from(["blaze", "-E", "*.toml", "src"]).expect("should parse");
    let config = Config::from_args(&args).expect("config should build");
    let results = collect_files(&config).expect("should collect files");
    for file in &results {
        let ext = file
            .path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        assert_ne!(ext, "toml", "excluded .toml files should not appear");
    }
}

#[test]
fn test_pipeline_with_max_results() {
    let args = Args::try_parse_from(["blaze", "--max-results", "3", "src"]).expect("should parse");
    let config = Config::from_args(&args).expect("config should build");
    let mut results = collect_files(&config).expect("should collect files");
    if let Some(max) = config.max_results {
        truncate_results(&mut results, max);
    }
    assert!(results.len() <= 3, "should have at most 3 results");
}

#[test]
fn test_pipeline_with_extension_filter() {
    let args = Args::try_parse_from(["blaze", "-e", "toml", "."]).expect("should parse");
    let config = Config::from_args(&args).expect("config should build");
    let results = collect_files(&config).expect("should collect files");
    assert!(!results.is_empty(), "should find .toml files");
    for file in &results {
        let ext = file
            .path
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        assert_eq!(ext, "toml");
    }
}

#[test]
fn test_generate_completions_bash() {
    generate_completions("bash").expect("bash completions should generate");
}

#[test]
fn test_generate_completions_zsh() {
    generate_completions("zsh").expect("zsh completions should generate");
}

#[test]
fn test_generate_completions_fish() {
    generate_completions("fish").expect("fish completions should generate");
}

#[test]
fn test_generate_completions_invalid_shell() {
    let result = generate_completions("invalid");
    assert!(result.is_err());
}
