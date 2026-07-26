use blazetools::shell::cli::ShellArgs;
use blazetools::shell::config::*;
use clap::Parser;

#[test]
fn test_config_merge_defaults() {
    let args = ShellArgs::try_parse_from(["blaze"]).unwrap();
    let config_file = ShellConfigFile::default();
    let merged = merge_config(&args, &config_file);

    assert_eq!(merged.history_size, 1000);
    assert!(!merged.monochrome);
    assert!(!merged.debug);
    assert_eq!(merged.prompt, None);
}

#[test]
fn test_config_merge_cli_overrides() {
    let args = ShellArgs::try_parse_from([
        "blaze", "--monochrome", "--debug", "--history-size", "500", "--prompt", "test> ",
    ])
    .unwrap();
    let config_file = ShellConfigFile::default();
    let merged = merge_config(&args, &config_file);

    assert!(merged.monochrome);
    assert!(merged.debug);
    assert_eq!(merged.history_size, 500);
    assert_eq!(merged.prompt.as_deref(), Some("test> "));
}

#[test]
fn test_config_merge_config_overrides_default() {
    let args = ShellArgs::try_parse_from(["blaze"]).unwrap();
    let config_file = ShellConfigFile {
        prompt: Some("cfg> ".to_string()),
        history_size: Some(3000),
        monochrome: Some(true),
        debug: Some(true),
        prompt_color: Some("\x1b[33m".to_string()),
        error_color: Some("\x1b[35m".to_string()),
    };
    let merged = merge_config(&args, &config_file);

    assert_eq!(merged.prompt.as_deref(), Some("cfg> "));
    assert_eq!(merged.history_size, 3000);
    assert!(merged.monochrome);
    assert!(merged.debug);
    assert_eq!(merged.prompt_color.as_deref(), Some("\x1b[33m"));
    assert_eq!(merged.error_color.as_deref(), Some("\x1b[35m"));
}

#[test]
fn test_config_cli_beats_config_file() {
    let args = ShellArgs::try_parse_from([
        "blaze", "--prompt", "cli> ", "--history-size", "200",
    ])
    .unwrap();
    let config_file = ShellConfigFile {
        prompt: Some("cfg> ".to_string()),
        history_size: Some(9999),
        ..ShellConfigFile::default()
    };
    let merged = merge_config(&args, &config_file);

    // CLI should win
    assert_eq!(merged.prompt.as_deref(), Some("cli> "));
    assert_eq!(merged.history_size, 200);
}

#[test]
fn test_colored_prompt_monochrome() {
    let merged = MergedShellConfig {
        prompt: Some("$ ".to_string()),
        history_size: 1000,
        monochrome: true,
        debug: false,
        prompt_color: None,
        error_color: None,
    };
    assert_eq!(merged.colored_prompt(), "$ ");
}

#[test]
fn test_colored_prompt_default_cyan() {
    let merged = MergedShellConfig {
        prompt: Some("blaze> ".to_string()),
        history_size: 1000,
        monochrome: false,
        debug: false,
        prompt_color: None,
        error_color: None,
    };
    assert_eq!(merged.colored_prompt(), "\x1b[36mblaze> \x1b[0m");
}

#[test]
fn test_colored_prompt_custom_color() {
    let merged = MergedShellConfig {
        prompt: Some("$ ".to_string()),
        history_size: 1000,
        monochrome: false,
        debug: false,
        prompt_color: Some("\x1b[32m".to_string()),
        error_color: None,
    };
    assert_eq!(merged.colored_prompt(), "\x1b[32m$ \x1b[0m");
}

#[test]
fn test_error_color_monochrome() {
    let merged = MergedShellConfig {
        prompt: None,
        history_size: 1000,
        monochrome: true,
        debug: false,
        prompt_color: None,
        error_color: Some("\x1b[31m".to_string()),
    };
    assert_eq!(merged.error_color(), "");
}

#[test]
fn test_error_color_default_red() {
    let merged = MergedShellConfig::default();
    // Default monochrome = false
    assert_eq!(merged.error_color(), "\x1b[31m");
}

#[test]
fn test_config_file_flag() {
    let args = ShellArgs::try_parse_from(["blaze", "--config-file"]);
    assert!(args.is_ok());
    assert!(args.unwrap().config_file);
}

#[test]
fn test_config_dir_flag() {
    let args = ShellArgs::try_parse_from(["blaze", "--config-dir"]);
    assert!(args.is_ok());
    assert!(args.unwrap().config_dir);
}

#[test]
fn test_config_merge_debug_only_from_file() {
    let args = ShellArgs::try_parse_from(["blaze"]).unwrap();
    let config_file = ShellConfigFile {
        debug: Some(true),
        ..ShellConfigFile::default()
    };
    let merged = merge_config(&args, &config_file);
    assert!(merged.debug);
}

#[test]
fn test_config_merge_cli_debug_overrides_file() {
    let args = ShellArgs::try_parse_from(["blaze", "--debug"]).unwrap();
    let config_file = ShellConfigFile {
        debug: Some(false),
        ..ShellConfigFile::default()
    };
    let merged = merge_config(&args, &config_file);
    // CLI --debug should win over config file debug=false
    assert!(merged.debug);
}
