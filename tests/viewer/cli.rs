use blazetools::viewer::cli::*;
use clap::Parser;

#[test]
fn test_parse_style_default() {
    let s = parse_style("default");
    assert!(s.contains(&"numbers".to_string()));
    assert!(s.contains(&"grid".to_string()));
}

#[test]
fn test_parse_style_full() {
    let s = parse_style("full");
    assert!(s.contains(&"numbers".to_string()));
    assert!(s.contains(&"grid".to_string()));
    assert!(s.contains(&"header".to_string()));
    assert!(s.contains(&"changes".to_string()));
}

#[test]
fn test_parse_style_plain() {
    assert!(parse_style("plain").is_empty());
}

#[test]
fn test_parse_style_custom() {
    let s = parse_style("numbers,header,snip");
    assert_eq!(s, vec!["numbers", "header", "snip"]);
}

#[test]
fn test_map_syntax_parsing() {
    let args = ViewArgs::try_parse_from([
        "blaze",
        "--map-syntax",
        "*.py:Python",
        "--map-syntax",
        "*.rs:Rust",
        "file.txt",
    ]);
    assert!(args.is_ok());
    let args = args.unwrap();
    assert_eq!(args.map_syntax.len(), 2);
}

#[test]
fn test_diff_flag() {
    let args = ViewArgs::try_parse_from(["blaze", "--diff", "file.txt"]);
    assert!(args.is_ok());
    assert!(args.unwrap().diff);
}

#[test]
fn test_chop_long_lines() {
    let args = ViewArgs::try_parse_from(["blaze", "-S", "file.txt"]);
    assert!(args.is_ok());
    assert!(args.unwrap().chop_long_lines);
}

#[test]
fn test_theme_dark_light() {
    let args = ViewArgs::try_parse_from([
        "blaze",
        "--theme-dark",
        "Monokai Extended",
        "--theme-light",
        "GitHub",
        "f.txt",
    ]);
    assert!(args.is_ok());
    assert_eq!(
        args.unwrap().theme_dark.as_deref(),
        Some("Monokai Extended")
    );
}

#[test]
fn test_config_file_flag() {
    let args = ViewArgs::try_parse_from(["blaze", "--config-file"]);
    assert!(args.is_ok());
    assert!(args.unwrap().config_file);
}

#[test]
fn test_no_config_flag() {
    let args = ViewArgs::try_parse_from(["blaze", "--no-config", "file.txt"]);
    assert!(args.is_ok());
    assert!(args.unwrap().no_config);
}
