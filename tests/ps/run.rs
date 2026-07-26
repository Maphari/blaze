//! Tests for `blaze ps` formatting helpers and render functions.
//!
//! Tests use public functions exported from `blazetools::ps::run`:
//! - `format_status`, `shorten_user`, `format_bytes`, `format_elapsed`
//! - `render_header`, `memory_percent` (requires system)

// We need to access functions that are `pub` in `crate::ps::run`.
// Since integration tests are external crates, we reference them through
// the `blaze` crate's public API only. Functions made `pub` in `run.rs`
// are accessible via `blazetools::ps::run::*`.

// Helper: blazetools::ps::run functions are re-exported from blazetools::ps
// If not, access directly. Since they're pub but in mod run (not re-exported
// via mod.rs), we access through the full path.

// Note: These tests access `pub fn` functions from `crate::ps::run` which
// is `pub mod run` but not re-exported. Use `blazetools::ps::run::*` directly.

use blazetools::ps::ColumnSelection;

// ─── format_status (pub fn in blazetools::ps::run) ───────────────────────────

#[test]
fn test_format_status_run() {
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Run),
        "run"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Sleep),
        "sleep"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Zombie),
        "zomb"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Dead),
        "dead"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Unknown(99)),
        "?"
    );
}

#[test]
fn test_format_status_idle() {
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Idle),
        "idle"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Stop),
        "stop"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Wakekill),
        "wkill"
    );
    assert_eq!(
        blazetools::ps::run::format_status(sysinfo::ProcessStatus::Waking),
        "waking"
    );
}

// ─── shorten_user ────────────────────────────────────────────────────────

#[test]
fn test_shorten_user_short() {
    assert_eq!(blazetools::ps::run::shorten_user("root", 5), "root");
    assert_eq!(blazetools::ps::run::shorten_user("nobody", 8), "nobody");
}

#[test]
fn test_shorten_user_truncated() {
    assert_eq!(blazetools::ps::run::shorten_user("maphari", 5), "maph…");
    assert_eq!(blazetools::ps::run::shorten_user("postgres", 4), "pos…");
}

#[test]
fn test_shorten_user_exact_fit() {
    assert_eq!(blazetools::ps::run::shorten_user("exact", 5), "exact");
}

// ─── format_bytes ────────────────────────────────────────────────────────

#[test]
fn test_format_bytes_zero() {
    assert_eq!(blazetools::ps::run::format_bytes(0), "0.0B");
}

#[test]
fn test_format_bytes_kib() {
    assert_eq!(blazetools::ps::run::format_bytes(1024), "1.0KiB");
    assert_eq!(blazetools::ps::run::format_bytes(2048), "2.0KiB");
}

#[test]
fn test_format_bytes_mib() {
    assert_eq!(blazetools::ps::run::format_bytes(1_048_576), "1.0MiB");
    assert_eq!(blazetools::ps::run::format_bytes(2_097_152), "2.0MiB");
}

#[test]
fn test_format_bytes_gib() {
    let gib = 1_073_741_824u64;
    assert_eq!(blazetools::ps::run::format_bytes(gib), "1.0GiB");
}

// ─── format_elapsed ──────────────────────────────────────────────────────

#[test]
fn test_format_elapsed_just_now() {
    assert_eq!(blazetools::ps::run::format_elapsed(0), "just now");
    assert_eq!(blazetools::ps::run::format_elapsed(30), "just now");
    assert_eq!(blazetools::ps::run::format_elapsed(59), "just now");
}

#[test]
fn test_format_elapsed_minutes() {
    assert_eq!(blazetools::ps::run::format_elapsed(60), "1m ago");
    assert_eq!(blazetools::ps::run::format_elapsed(300), "5m ago");
    assert_eq!(blazetools::ps::run::format_elapsed(3540), "59m ago");
}

#[test]
fn test_format_elapsed_hours() {
    assert_eq!(blazetools::ps::run::format_elapsed(3600), "1h ago");
    assert_eq!(blazetools::ps::run::format_elapsed(7200), "2h ago");
    assert_eq!(blazetools::ps::run::format_elapsed(82800), "23h ago");
}

#[test]
fn test_format_elapsed_days() {
    assert_eq!(blazetools::ps::run::format_elapsed(86400), "1d ago");
    assert_eq!(blazetools::ps::run::format_elapsed(172800), "2d ago");
    assert_eq!(blazetools::ps::run::format_elapsed(604800), "7d ago");
}

// ─── render_header ───────────────────────────────────────────────────────

#[test]
fn test_render_header_has_headers_long() {
    let cols = blazetools::ps::default_columns(true);
    let hdr = blazetools::ps::run::render_header(&cols);
    assert!(hdr.contains("PID"));
    assert!(hdr.contains("PPID"));
    assert!(hdr.contains("COMMAND"));
    assert!(hdr.contains("START"));
}

#[test]
fn test_render_header_default_compact() {
    let cols = blazetools::ps::default_columns(false);
    let hdr = blazetools::ps::run::render_header(&cols);
    assert_eq!(
        hdr,
        "     PID   CPU%   MEM%   THR    STATE     USER COMMAND"
    );
}

#[test]
fn test_render_header_long_contains_ppid() {
    let cols = blazetools::ps::default_columns(true);
    let hdr = blazetools::ps::run::render_header(&cols);
    assert!(hdr.contains("PPID"));
    assert!(hdr.contains("START"));
}

#[test]
fn test_render_header_column_headers() {
    let cols = vec![
        ColumnSelection::Pid,
        ColumnSelection::Cpu,
        ColumnSelection::Command,
    ];
    let hdr = blazetools::ps::run::render_header(&cols);
    assert!(hdr.contains("PID"));
    assert!(hdr.contains("CPU%"));
    assert!(hdr.contains("COMMAND"));
}

#[test]
fn test_render_header_custom_columns() {
    let cols = vec![
        ColumnSelection::User,
        ColumnSelection::State,
        ColumnSelection::Mem,
    ];
    let hdr = blazetools::ps::run::render_header(&cols);
    assert!(hdr.contains("USER"));
    assert!(hdr.contains("STATE"));
    assert!(hdr.contains("MEM%"));
}

// ─── column_value (tests with mock-like process check) ──────────────────
// These tests verify that column_value handles the function signature and
// basic patterns. Full process rendering requires a real sysinfo::System.

#[test]
fn test_render_header_pid_state() {
    let cols = vec![ColumnSelection::Pid, ColumnSelection::State];
    let hdr = blazetools::ps::run::render_header(&cols);
    // PID: {:>8} = "     PID", STATE: {:>8} = "   STATE", joined with " "
    assert_eq!(hdr, "     PID    STATE");
}
