use blazetools::cli::Args;
use blazetools::config::Config;
use clap::Parser;

fn args_from(argv: &[&str]) -> Args {
    Args::try_parse_from(argv).expect("valid args")
}

#[test]
fn test_config_defaults() {
    let config = Config::from_args(&args_from(&["blaze"])).unwrap();
    assert!(config.pattern.is_none());
    assert!(config.file_type.is_none());
    assert!(config.size_filter.is_none());
    assert!(config.time_filter.is_none());
    assert!(config.exclude_patterns.is_empty());
    assert!(config.min_depth.is_none());
    assert!(!config.show_errors);
    assert!(config.threads.is_none());
    assert!(!config.one_file_system);
}

#[test]
fn test_config_changed_within() {
    let a = args_from(&["blaze", "--changed-within", "1h"]);
    let config = Config::from_args(&a).unwrap();
    assert!(config.time_filter.is_some());
}

#[test]
fn test_config_changed_before() {
    let a = args_from(&["blaze", "--changed-before", "30min"]);
    let config = Config::from_args(&a).unwrap();
    assert!(config.time_filter.is_some());
}

#[test]
fn test_config_min_depth() {
    let a = args_from(&["blaze", "--min-depth", "3"]);
    let config = Config::from_args(&a).unwrap();
    assert_eq!(config.min_depth, Some(3));
}

#[test]
fn test_config_one_file_system() {
    let a = args_from(&["blaze", "--one-file-system"]);
    let config = Config::from_args(&a).unwrap();
    assert!(config.one_file_system);
}

#[test]
fn test_config_show_errors() {
    let a = args_from(&["blaze", "--show-errors"]);
    let config = Config::from_args(&a).unwrap();
    assert!(config.show_errors);
}

#[test]
fn test_config_threads() {
    let a = args_from(&["blaze", "-j", "8"]);
    let config = Config::from_args(&a).unwrap();
    assert_eq!(config.threads, Some(8));
}

#[test]
fn test_config_file_type_new_types() {
    assert!(Config::from_args(&args_from(&["blaze", "-t", "s"]))
        .unwrap()
        .file_type
        .is_some());
    assert!(Config::from_args(&args_from(&["blaze", "-t", "p"]))
        .unwrap()
        .file_type
        .is_some());
    assert!(Config::from_args(&args_from(&["blaze", "-t", "c"]))
        .unwrap()
        .file_type
        .is_some());
    assert!(Config::from_args(&args_from(&["blaze", "-t", "b"]))
        .unwrap()
        .file_type
        .is_some());
}
