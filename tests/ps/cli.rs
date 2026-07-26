//! CLI argument parsing tests for `blaze ps`.
//!
//! Tests the `PsArgs` derive struct via `try_parse_from`, the
//! `ColumnSelection` enum, and `default_columns()`.

use blazetools::ps::{default_columns, ColumnSelection, PsArgs};
use clap::Parser;

// ─── PsArgs parsing ────────────────────────────────────────────────────

#[test]
fn test_ps_args_defaults() {
    let args = PsArgs::try_parse_from(["blaze"]).expect("should parse");
    assert_eq!(args.sort, "cpu");
    assert!(!args.tree);
    assert!(!args.long);
    assert!(!args.summary);
    assert!(!args.and_mode);
    assert!(!args.reverse_sort);
    assert!(args.keywords.is_empty());
    assert!(args.columns.is_empty());
    assert!(!args.no_header);
    assert!(args.limit.is_none());
}

#[test]
fn test_ps_args_sort_by_mem() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "--sort", "mem"]).expect("should parse");
    assert_eq!(args.sort, "mem");
}

#[test]
fn test_ps_args_tree() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-t"]).expect("should parse");
    assert!(args.tree);
}

#[test]
fn test_ps_args_long() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-l"]).expect("should parse");
    assert!(args.long);
}

#[test]
fn test_ps_args_with_keywords() {
    let args = PsArgs::try_parse_from(["blaze", "firefox", "chrome"]).expect("should parse");
    assert_eq!(args.keywords, vec!["firefox", "chrome"]);
}

#[test]
fn test_ps_args_pid_filter() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-p", "123,456"]).expect("should parse");
    assert_eq!(args.pids.as_deref(), Some("123,456"));
}

#[test]
fn test_ps_args_user_filter() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-U", "root"]).expect("should parse");
    assert_eq!(args.user.as_deref(), Some("root"));
}

#[test]
fn test_ps_args_summary() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-S"]).expect("should parse");
    assert!(args.summary);
}

#[test]
fn test_ps_args_with_watch() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-w", "5"]).expect("should parse");
    assert_eq!(args.watch, Some(5.0));
}

#[test]
fn test_ps_args_custom_columns() {
    let args =
        PsArgs::try_parse_from(["blaze", "ps", "-o", "pid,cpu,mem,command"]).expect("should parse");
    assert_eq!(args.columns, vec!["pid", "cpu", "mem", "command"]);
}

#[test]
fn test_ps_args_no_header() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "--no-header"]).expect("should parse");
    assert!(args.no_header);
}

#[test]
fn test_ps_args_limit() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "--limit", "10"]).expect("should parse");
    assert_eq!(args.limit, Some(10));
}

#[test]
fn test_ps_args_and_mode() {
    let args = PsArgs::try_parse_from(["blaze", "--and", "ssh", "systemd"]).expect("should parse");
    assert!(args.and_mode);
    assert_eq!(args.keywords, vec!["ssh", "systemd"]);
}

#[test]
fn test_ps_args_reverse_sort() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "-r"]).expect("should parse");
    assert!(args.reverse_sort);
}

#[test]
fn test_ps_args_reverse_sort_long() {
    let args = PsArgs::try_parse_from(["blaze", "ps", "--reverse"]).expect("should parse");
    assert!(args.reverse_sort);
}

// ─── ColumnSelection ────────────────────────────────────────────────────

#[test]
fn test_column_selection_from_name_pid() {
    assert_eq!(
        ColumnSelection::from_name("PID"),
        Some(ColumnSelection::Pid)
    );
}

#[test]
fn test_column_selection_from_name_ppid() {
    assert_eq!(
        ColumnSelection::from_name("ppid"),
        Some(ColumnSelection::Ppid)
    );
}

#[test]
fn test_column_selection_from_name_cpu() {
    assert_eq!(
        ColumnSelection::from_name("cpu"),
        Some(ColumnSelection::Cpu)
    );
}

#[test]
fn test_column_selection_from_name_mem() {
    assert_eq!(
        ColumnSelection::from_name("mem"),
        Some(ColumnSelection::Mem)
    );
    assert_eq!(
        ColumnSelection::from_name("memory"),
        Some(ColumnSelection::Mem)
    );
}

#[test]
fn test_column_selection_from_name_thr() {
    assert_eq!(
        ColumnSelection::from_name("thread"),
        Some(ColumnSelection::Thr)
    );
    assert_eq!(
        ColumnSelection::from_name("thr"),
        Some(ColumnSelection::Thr)
    );
}

#[test]
fn test_column_selection_from_name_state() {
    assert_eq!(
        ColumnSelection::from_name("state"),
        Some(ColumnSelection::State)
    );
    assert_eq!(
        ColumnSelection::from_name("status"),
        Some(ColumnSelection::State)
    );
}

#[test]
fn test_column_selection_from_name_user() {
    assert_eq!(
        ColumnSelection::from_name("user"),
        Some(ColumnSelection::User)
    );
    assert_eq!(
        ColumnSelection::from_name("uid"),
        Some(ColumnSelection::User)
    );
}

#[test]
fn test_column_selection_from_name_start() {
    assert_eq!(
        ColumnSelection::from_name("start"),
        Some(ColumnSelection::Start)
    );
    assert_eq!(
        ColumnSelection::from_name("stime"),
        Some(ColumnSelection::Start)
    );
}

#[test]
fn test_column_selection_from_name_command() {
    assert_eq!(
        ColumnSelection::from_name("CMD"),
        Some(ColumnSelection::Command)
    );
    assert_eq!(
        ColumnSelection::from_name("args"),
        Some(ColumnSelection::Command)
    );
}

#[test]
fn test_column_selection_from_name_invalid() {
    assert_eq!(ColumnSelection::from_name("bogus"), None);
    assert_eq!(ColumnSelection::from_name(""), None);
}

// ─── default_columns ─────────────────────────────────────────────────────

#[test]
fn test_default_columns_long() {
    let cols = default_columns(true);
    assert_eq!(cols.len(), 9);
    assert_eq!(cols[0], ColumnSelection::Pid);
    assert_eq!(cols[8], ColumnSelection::Command);
}

#[test]
fn test_default_columns_compact() {
    let cols = default_columns(false);
    assert_eq!(cols.len(), 7);
    assert_eq!(cols[0], ColumnSelection::Pid);
    assert_eq!(cols[6], ColumnSelection::Command);
}

#[test]
fn test_default_columns_long_contains_ppid_and_start() {
    let cols = default_columns(true);
    assert!(cols.contains(&ColumnSelection::Ppid));
    assert!(cols.contains(&ColumnSelection::Start));
}

#[test]
fn test_default_columns_compact_no_ppid_or_start() {
    let cols = default_columns(false);
    assert!(!cols.contains(&ColumnSelection::Ppid));
    assert!(!cols.contains(&ColumnSelection::Start));
}
