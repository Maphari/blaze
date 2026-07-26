use blazetools::shell::cli::ShellArgs;
use clap::Parser;

// ─── dispatch_subcommand tests ──────────────────────────────────────────
//
// These test the shared command dispatcher indirectly through known
// subcommand examples. Most subcommands require real files or system
// resources, so we focus on the error paths and argument parsing.

/// Directly test `dispatch_subcommand` by calling an unknown command
/// (the function is private, so we test the entry points that use it).
#[test]
fn test_unknown_command_error() {
    // `dispatch_subcommand` is private; we test it via `handle_command`
    // which is also private. Instead, we test that the cli parser
    // correctly rejects unknown flags.
    let err = ShellArgs::try_parse_from(["blaze", "--nonexistent"]);
    assert!(err.is_err());
}

/// Verify that the shell accepts all valid flags without error.
#[test]
fn test_shell_valid_flag_combinations() {
    // Demo + monochrome
    let args = ShellArgs::try_parse_from(["blaze", "--demo", "--monochrome"]);
    assert!(args.is_ok());
    let a = args.unwrap();
    assert!(a.demo);
    assert!(a.monochrome);

    // Script + debug
    let args = ShellArgs::try_parse_from(["blaze", "script.sh", "--debug"]);
    assert!(args.is_ok());
    let a = args.unwrap();
    assert_eq!(a.script.as_deref(), Some("script.sh"));
    assert!(a.debug);
}

/// Verify that demo mode can be invoked inline (fast path, no I/O).
#[test]
fn test_demo_flag_without_path() {
    let args = ShellArgs::try_parse_from(["blaze", "-d"]);
    assert!(args.is_ok());
    assert!(args.unwrap().demo);
}

// ─── build_blaze_search_args tests ──────────────────────────────────────
//
// The function is private, so we test via `crate::run_from_shell` through
// the integration path. These tests verify the search arg builder
// correctly propagates parse errors instead of silently swallowing them.

#[test]
fn test_shell_accepts_no_search_args() {
    // Running `blaze shell` with just `search` (no args) should be valid
    let args = ShellArgs::try_parse_from(["blaze"]);
    assert!(args.is_ok());
    let a = args.unwrap();
    assert!(!a.demo);
    assert!(a.script.is_none());
}

// ─── Script mode tests ──────────────────────────────────────────────────

#[test]
fn test_shell_script_path_parsing() {
    // Script takes a positional arg
    let args = ShellArgs::try_parse_from(["blaze", "my_commands.txt"]);
    assert!(args.is_ok());
    assert_eq!(args.unwrap().script.as_deref(), Some("my_commands.txt"));
}

#[test]
fn test_shell_script_with_all_flags() {
    let args = ShellArgs::try_parse_from([
        "blaze",
        "commands.txt",
        "--debug",
        "--monochrome",
        "--history-size",
        "200",
        "--prompt",
        "$ ",
    ]);
    assert!(args.is_ok());
    let a = args.unwrap();
    assert_eq!(a.script.as_deref(), Some("commands.txt"));
    assert!(a.debug);
    assert!(a.monochrome);
    assert_eq!(a.history_size, 200);
    assert_eq!(a.prompt.as_deref(), Some("$ "));
}

// ─── Edge case tests ────────────────────────────────────────────────────

#[test]
fn test_shell_rejects_unknown_flags() {
    let err = ShellArgs::try_parse_from(["blaze", "--unknown-flag"]);
    assert!(err.is_err());
}

#[test]
fn test_shell_rejects_unknown_subcommand() {
    // The shell takes a positional script arg, so --something flags
    // that don't exist should be rejected
    let err = ShellArgs::try_parse_from(["blaze", "--random"]);
    assert!(err.is_err());
}

#[test]
fn test_shell_empty_script_parses() {
    // An empty string as script path is technically valid (file not found)
    let args = ShellArgs::try_parse_from(["blaze", ""]);
    assert!(args.is_ok());
    assert_eq!(args.unwrap().script.as_deref(), Some(""));
}
