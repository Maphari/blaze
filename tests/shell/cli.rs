use blazetools::shell::cli::ShellArgs;
use clap::Parser;

#[test]
fn test_shell_help_demo_flag() {
    let args = ShellArgs::try_parse_from(["blaze", "--demo"]);
    assert!(args.is_ok());
    assert!(args.unwrap().demo);
}

#[test]
fn test_shell_debug_flag() {
    let args = ShellArgs::try_parse_from(["blaze", "--debug"]);
    assert!(args.is_ok());
    assert!(args.unwrap().debug);
}

#[test]
fn test_shell_monochrome_flag() {
    let args = ShellArgs::try_parse_from(["blaze", "--monochrome"]);
    assert!(args.is_ok());
    assert!(args.unwrap().monochrome);
}

#[test]
fn test_shell_history_size() {
    let args = ShellArgs::try_parse_from(["blaze", "--history-size", "5000"]);
    assert!(args.is_ok());
    assert_eq!(args.unwrap().history_size, 5000);
}

#[test]
fn test_shell_default_history_size() {
    let args = ShellArgs::try_parse_from(["blaze"]);
    assert!(args.is_ok());
    assert_eq!(args.unwrap().history_size, 1000);
}

#[test]
fn test_shell_custom_prompt() {
    let args = ShellArgs::try_parse_from(["blaze", "--prompt", "🔥 $ "]);
    assert!(args.is_ok());
    assert_eq!(args.unwrap().prompt.as_deref(), Some("🔥 $ "));
}

#[test]
fn test_shell_script_file() {
    let args = ShellArgs::try_parse_from(["blaze", "commands.txt"]);
    assert!(args.is_ok());
    assert_eq!(args.unwrap().script.as_deref(), Some("commands.txt"));
}

#[test]
fn test_shell_help_no_args() {
    let args = ShellArgs::try_parse_from(["blaze"]);
    assert!(args.is_ok());
    let a = args.unwrap();
    assert!(!a.demo);
    assert!(!a.debug);
    assert!(!a.monochrome);
    assert_eq!(a.history_size, 1000);
    assert!(a.prompt.is_none());
    assert!(a.script.is_none());
}
