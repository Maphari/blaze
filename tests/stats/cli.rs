use blazetools::stats::cli::StatsArgs;
use clap::Parser;

#[test]
fn test_stats_args_defaults() {
    let args = StatsArgs::try_parse_from(["blaze", "."]).expect("should parse");
    assert_eq!(args.sort, "name");
    assert!(!args.json);
    assert!(!args.hidden);
    assert!(!args.files);
}

#[test]
fn test_stats_args_json() {
    let args = StatsArgs::try_parse_from(["blaze", "--json", "."]).expect("should parse");
    assert!(args.json);
}

#[test]
fn test_stats_args_hidden() {
    let args = StatsArgs::try_parse_from(["blaze", "-H", "."]).expect("should parse");
    assert!(args.hidden);
}

#[test]
fn test_stats_args_no_ignore() {
    let args = StatsArgs::try_parse_from(["blaze", "-n", "."]).expect("should parse");
    assert!(args.no_ignore);
}

#[test]
fn test_stats_args_type_filter() {
    let args =
        StatsArgs::try_parse_from(["blaze", "-t", "Rust,Python", "."]).expect("should parse");
    assert_eq!(args.languages.as_deref(), Some("Rust,Python"));
}

#[test]
fn test_stats_args_sort_by_code() {
    let args = StatsArgs::try_parse_from(["blaze", "-s", "code", "."]).expect("should parse");
    assert_eq!(args.sort, "code");
}

#[test]
fn test_stats_args_list_languages() {
    let args = StatsArgs::try_parse_from(["blaze", "--list-languages"]).expect("should parse");
    assert!(args.list_languages);
}

#[test]
fn test_stats_with_exclude() {
    let args = StatsArgs::try_parse_from(["blaze", "-E", "*.log", "-E", "*.tmp", "."])
        .expect("should parse");
    assert_eq!(args.exclude, vec!["*.log", "*.tmp"]);
}

#[test]
fn test_stats_files_flag() {
    let args = StatsArgs::try_parse_from(["blaze", "-f", "."]).expect("should parse");
    assert!(args.files);
}

#[test]
fn test_cocomo_args() {
    let args = StatsArgs::try_parse_from(["blaze", "--cocomo", "."]).expect("should parse");
    assert!(args.cocomo);
}

#[test]
fn test_cocomo_salary_arg() {
    let args =
        StatsArgs::try_parse_from(["blaze", "--salary", "150000", "."]).expect("should parse");
    assert_eq!(args.salary, 150000);
}

#[test]
fn test_git_flag() {
    let args = StatsArgs::try_parse_from(["blaze", "--git", "."]).expect("should parse");
    assert!(args.git);
}
