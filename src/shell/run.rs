//! Interactive REPL shell for blaze.
//!
//! Provides [`run_with_args`] for entering an interactive shell session
//! where users can run any blaze subcommand. Also provides a [`run_demo`]
//! mode for guided walkthroughs.

use anyhow::{Context, Result};
use clap::Parser;
use rustyline::completion::{Completer, Pair};
use rustyline::config::Builder;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::FileHistory;
use rustyline::validate::Validator;
use rustyline::{Editor, Helper};

use std::borrow::Cow;

use crate::shell::cli::ShellArgs;
use crate::shell::config::{load_config_file, merge_config, MergedShellConfig};

// ─── Public API ──────────────────────────────────────────────────────────

/// Run `blaze shell` with already-parsed arguments.
pub fn run_with_args(args: ShellArgs) -> Result<()> {
    // Handle meta commands that don't need a full REPL session
    if args.config_file {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze").join("shell.toml")) {
            println!("{}", path.display());
        }
        return Ok(());
    }
    if args.config_dir {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze")) {
            println!("{}", path.display());
        }
        return Ok(());
    }

    // Load and merge config
    let config_file = load_config_file();
    let merged = merge_config(&args, &config_file);

    if let Some(script_path) = &args.script {
        return run_script(script_path, &merged);
    }
    if args.demo {
        return run_demo(&merged);
    }
    run_repl(&merged)
}

// ─── Completer ───────────────────────────────────────────────────────────

/// Completion helper for rustyline.
struct ShellCompleter;

impl Completer for ShellCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let prefix = &line[..pos];
        let parts: Vec<&str> = prefix.split_whitespace().collect();

        let candidates: Vec<Pair> = if parts.len() <= 1 {
            // Completing the command name
            let partial = parts.first().copied().unwrap_or("");
            ALL_COMMANDS
                .iter()
                .filter(|cmd| cmd.starts_with(partial))
                .map(|cmd| Pair {
                    display: cmd.to_string(),
                    replacement: format!("{} ", cmd),
                })
                .collect()
        } else {
            // Completing flags/args for a subcommand
            let cmd = parts[0];
            let partial = parts.last().copied().unwrap_or("");
            let flags = get_flags_for(cmd);
            flags
                .iter()
                .filter(|f| f.starts_with(partial) && !parts.contains(&f.as_str()))
                .map(|f| Pair {
                    display: f.clone(),
                    replacement: format!("{} ", f),
                })
                .collect()
        };

        // Sort so -- flags come after - short flags
        let mut sorted = candidates;
        sorted.sort_by(|a, b| {
            let a_short = a.replacement.starts_with('-') && !a.replacement.starts_with("--");
            let b_short = b.replacement.starts_with('-') && !b.replacement.starts_with("--");
            b_short
                .cmp(&a_short)
                .then(a.replacement.cmp(&b.replacement))
        });

        Ok((0, sorted))
    }
}

impl Hinter for ShellCompleter {
    type Hint = String;
    fn hint(&self, _line: &str, _pos: usize, _ctx: &rustyline::Context<'_>) -> Option<String> {
        None
    }
}

impl Highlighter for ShellCompleter {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        Cow::Borrowed(line)
    }
    fn highlight_char(
        &self,
        _line: &str,
        _pos: usize,
        _kind: rustyline::highlight::CmdKind,
    ) -> bool {
        false
    }
}

impl Validator for ShellCompleter {
    fn validate(
        &self,
        _ctx: &mut rustyline::validate::ValidationContext,
    ) -> rustyline::Result<rustyline::validate::ValidationResult> {
        Ok(rustyline::validate::ValidationResult::Valid(None))
    }
    fn validate_while_typing(&self) -> bool {
        false
    }
}

impl Helper for ShellCompleter {}

/// All commands available in the shell (blaze subcommands + builtins).
const ALL_COMMANDS: &[&str] = &[
    "bench", "diff", "du", "jq", "log", "net", "ps", "rename", "serve", "stats", "view", "search",
    "help", "exit", "quit", "history", "clear", "demo", "debug",
];

/// Get CLI flags for a given subcommand.
fn get_flags_for(cmd: &str) -> Vec<String> {
    match cmd {
        "bench" => vec!["-c", "--count", "-w", "--warmup", "--json", "--csv"]
            .into_iter()
            .map(String::from)
            .collect(),
        "diff" => vec![
            "-g",
            "--git",
            "-C",
            "--context",
            "-s",
            "--side-by-side",
            "--color",
            "-w",
            "--ignore-whitespace",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "du" => vec![
            "-a",
            "--all",
            "-d",
            "--max-depth",
            "--min-depth",
            "-S",
            "--max-size",
            "-s",
            "--min-size",
            "-E",
            "--exclude",
            "--sort",
            "-r",
            "--reverse",
            "--tree",
            "--summary",
            "--json",
            "--csv",
            "--si",
            "--apparent-size",
            "--no-header",
            "-L",
            "--limit",
            "--follow",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "jq" => vec![
            "-r",
            "--raw-output",
            "-c",
            "--compact-output",
            "-s",
            "--slurp",
            "-n",
            "--null-input",
            "--monochrome",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "log" => vec![
            "-f",
            "--follow",
            "-n",
            "--tail",
            "-F",
            "--filter",
            "-H",
            "--highlight",
            "-v",
            "--invert-match",
            "--output",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "net" => vec!["scan", "dns", "ping"]
            .into_iter()
            .map(String::from)
            .collect(),
        "ps" => vec![
            "-s",
            "--sort",
            "-r",
            "--reverse",
            "-t",
            "--tree",
            "-w",
            "--watch",
            "-l",
            "--long",
            "-p",
            "--pid",
            "-U",
            "--user",
            "-S",
            "--summary",
            "-o",
            "--columns",
            "--no-header",
            "--limit",
            "--and",
            "--list-columns",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "rename" => vec![
            "-n",
            "--dry-run",
            "-r",
            "--regex",
            "-R",
            "--recursive",
            "-f",
            "--force",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "serve" => vec![
            "-p",
            "--port",
            "-H",
            "--host",
            "-d",
            "--dir",
            "--no-listing",
            "--no-symlinks",
            "--cors",
            "-l",
            "--log",
            "-a",
            "--auth",
            "-o",
            "--open",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "stats" => vec![
            "-t",
            "--type",
            "-s",
            "--sort",
            "-f",
            "--files",
            "--cocomo",
            "--json",
            "-H",
            "--hidden",
            "-n",
            "--no-ignore",
            "-E",
            "--exclude",
            "--salary",
            "--git",
            "--list-languages",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "view" => vec![
            "-l",
            "--language",
            "-t",
            "--theme",
            "--theme-dark",
            "--theme-light",
            "--style",
            "-r",
            "--line-range",
            "--no-line-numbers",
            "--plain",
            "-A",
            "--show-all",
            "--paging",
            "--pager",
            "--color",
            "-H",
            "--highlight-line",
            "--file-name",
            "-s",
            "--squeeze-blank",
            "-d",
            "--diff",
            "--diff-context",
            "-S",
            "--chop-long-lines",
            "--list-themes",
            "--list-languages",
            "--tabs",
            "--wrap",
            "--cache",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        "search" => vec![
            "-g",
            "--glob",
            "-F",
            "--fixed-strings",
            "-r",
            "--regex",
            "-p",
            "--full-path",
            "-t",
            "--type",
            "-e",
            "--extension",
            "-S",
            "--size",
            "-E",
            "--exclude",
            "-s",
            "--case-sensitive",
            "-i",
            "--ignore-case",
            "-H",
            "--hidden",
            "-n",
            "--no-ignore",
            "-u",
            "--unrestricted",
            "-a",
            "--absolute-path",
            "-l",
            "--list",
            "-L",
            "--long",
            "-0",
            "--print0",
            "--color",
            "-m",
            "--modified",
            "-d",
            "--max-depth",
            "--max-results",
            "-q",
            "--quiet",
            "-x",
            "--exec",
            "-X",
            "--exec-batch",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        _ => vec![],
    }
}

// ─── REPL ────────────────────────────────────────────────────────────────

fn run_repl(merged: &MergedShellConfig) -> Result<()> {
    let config = Builder::new()
        .auto_add_history(true)
        .history_ignore_dups(true)?
        .max_history_size(merged.history_size)?
        .build();

    let mut rl = Editor::<ShellCompleter, FileHistory>::with_config(config)
        .map_err(|e| anyhow::anyhow!("Failed to create editor: {e}"))?;
    rl.set_helper(Some(ShellCompleter));

    let colored_prompt = merged.colored_prompt();
    let cyan = merged.cyan();
    let reset = merged.reset();
    let error_color = merged.error_color();

    println!();
    println!("  {}🔥 Blaze Shell v1.0.0{}", cyan, reset);
    println!("  Type 'help' for commands, 'exit' to quit.");
    println!();

    loop {
        let readline = rl.readline(&colored_prompt);
        match readline {
            Ok(line) => {
                let trimmed = line.trim().to_string();
                if trimmed.is_empty() {
                    continue;
                }
                if let Err(e) = handle_command(&trimmed, &mut rl, merged) {
                    eprintln!("  {error_color}Error:{reset} {:#}", e);
                }
            }
            Err(rustyline::error::ReadlineError::Interrupted)
            | Err(rustyline::error::ReadlineError::Eof) => {
                println!();
                break;
            }
            Err(e) => {
                eprintln!("  Readline error: {e}");
                break;
            }
        }
    }

    Ok(())
}

// ─── Shared Command Dispatch ────────────────────────────────────────────

/// Dispatch a blaze subcommand with the given arguments.
///
/// This is the single source of truth for mapping command names to
/// subcommand dispatch. Both [`handle_command`] (REPL) and
/// [`execute_demo_command`] (demo mode) call this function, so adding a
/// new subcommand only requires updating one place.
fn dispatch_subcommand(cmd: &str, args: &[&str]) -> Result<()> {
    match cmd {
        "search" => {
            let blaze_args = build_blaze_search_args(args)?;
            crate::run_from_shell(blaze_args)?;
        }
        "bench" => {
            let bench_args = crate::bench::cli::BenchArgs::try_parse_from(
                std::iter::once("blaze-bench").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::bench::run_with_args(bench_args)?;
        }
        "diff" => {
            let diff_args = crate::diff::cli::DiffArgs::try_parse_from(
                std::iter::once("blaze-diff").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::diff::run_with_args(diff_args)?;
        }
        "du" => {
            let du_args = crate::du::cli::DuArgs::try_parse_from(
                std::iter::once("blaze-du").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::du::run_with_args(du_args)?;
        }
        "jq" => {
            let jq_args = crate::jq::cli::JqArgs::try_parse_from(
                std::iter::once("blaze-jq").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::jq::run_with_args(jq_args)?;
        }
        "log" => {
            let log_args = crate::log::cli::LogArgs::try_parse_from(
                std::iter::once("blaze-log").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::log::run_with_args(log_args)?;
        }
        "net" => {
            let net_args = crate::net::cli::NetArgs::try_parse_from(
                std::iter::once("blaze-net").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::net::run_with_args(net_args)?;
        }
        "ps" => {
            let ps_args = crate::ps::cli::PsArgs::try_parse_from(
                std::iter::once("blaze-ps").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::ps::run_with_args(ps_args)?;
        }
        "rename" => {
            let rename_args = crate::rename::cli::RenameArgs::try_parse_from(
                std::iter::once("blaze-rename").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::rename::run_with_args(rename_args)?;
        }
        "serve" => {
            let serve_args = crate::serve::cli::ServeArgs::try_parse_from(
                std::iter::once("blaze-serve").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::serve::run_with_args(serve_args)?;
        }
        "stats" => {
            let stats_args = crate::stats::cli::StatsArgs::try_parse_from(
                std::iter::once("blaze-stats").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::stats::run_with_args(stats_args)?;
        }
        "view" => {
            let view_args = crate::viewer::cli::ViewArgs::try_parse_from(
                std::iter::once("blaze-view").chain(args.iter().copied()),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;
            crate::viewer::run_with_args(view_args)?;
        }
        _ => anyhow::bail!("Unknown command: '{cmd}'. Type 'help' for available commands."),
    }
    Ok(())
}

/// Build Args for blaze search from shell command parts.
///
/// Returns an error if the arguments cannot be parsed (e.g., invalid flags).
fn build_blaze_search_args(parts: &[&str]) -> Result<crate::cli::Args> {
    let mut args =
        crate::cli::Args::try_parse_from(std::iter::once("blaze").chain(parts.iter().copied()))
            .map_err(|e| anyhow::anyhow!("{}", e))?;
    // Prevent the search parser from trying to interpret subcommand names as flags
    args.command = None;
    Ok(args)
}

// ─── REPL Command Handling ──────────────────────────────────────────────

/// Handle a single command line in the REPL.
///
/// Built-in commands (help, exit, history, etc.) are handled directly.
/// Blaze subcommands are dispatched to [`dispatch_subcommand`].
fn handle_command(
    line: &str,
    rl: &mut Editor<ShellCompleter, FileHistory>,
    merged: &MergedShellConfig,
) -> Result<()> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(());
    }

    let cmd = parts[0].to_lowercase();

    match cmd.as_str() {
        // Built-in commands
        "exit" | "quit" => {
            std::process::exit(0);
        }
        "help" => {
            print_help(parts.get(1).copied());
        }
        "history" => {
            for (i, entry) in rl.history().iter().enumerate() {
                println!("  {:>4}  {}", i + 1, entry);
            }
        }
        "clear" => {
            print!("\x1b[2J\x1b[H");
        }
        "demo" => {
            run_demo(merged)?;
        }
        "debug" => {
            eprintln!("  Parsed command: {cmd:?}");
            eprintln!("  Raw line: {line}");
        }

        // Blaze subcommands — dispatch to the shared handler
        _ => {
            dispatch_subcommand(&cmd, &parts[1..])?;
        }
    }

    Ok(())
}

// ─── Help ────────────────────────────────────────────────────────────────

#[allow(clippy::print_literal)]
fn print_help(topic: Option<&str>) {
    match topic {
        None => {
            println!("  Available commands:\n");
            println!(
                "  {:<12}  Find files by pattern (default command)",
                "search"
            );
            println!("  {:<12}  Display files with syntax highlighting", "view");
            println!("  {:<12}  Count lines of code per language", "stats");
            println!("  {:<12}  Query and transform JSON", "jq");
            println!("  {:<12}  List and filter system processes", "ps");
            println!("  {:<12}  Analyze disk usage", "du");
            println!("  {:<12}  Start an HTTP file server", "serve");
            println!("  {:<12}  Compare files", "diff");
            println!("  {:<12}  Benchmark command execution", "bench");
            println!("  {:<12}  Network diagnostics", "net");
            println!("  {:<12}  Watch and filter log files", "log");
            println!("  {:<12}  Batch rename files", "rename");
            println!();
            println!("  Built-in commands:\n");
            println!("  {:<12}  Show help for a command", "help [cmd]");
            println!("  {:<12}  Show command history", "history");
            println!("  {:<12}  Clear the screen", "clear");
            println!("  {:<12}  Interactive demo of all features", "demo");
            println!("  {:<12}  Exit the shell", "exit / quit");
            println!();
            println!("  Tips:");
            println!("  - Use Tab for auto-completion of commands and flags");
            println!("  - Press ↑/↓ to navigate command history");
            println!("  - Type '<command> --help' for subcommand-specific flags");
        }
        Some(topic) => {
            let cmd_list = ALL_COMMANDS
                .iter()
                .filter(|c| c.starts_with(topic))
                .copied()
                .collect::<Vec<&str>>();
            if cmd_list.is_empty() {
                println!("  No help found for '{topic}'.");
            } else {
                println!("  Commands matching '{topic}':");
                for c in cmd_list {
                    println!("    {c}");
                }
                println!();
                println!("  Use '<command> --help' for detailed flag information.");
            }
        }
    }
}

// ─── Demo Mode ───────────────────────────────────────────────────────────

fn run_demo(merged: &MergedShellConfig) -> Result<()> {
    let green = if merged.monochrome { "" } else { "\x1b[32m" };
    let cyan = merged.cyan();
    let yellow = if merged.monochrome { "" } else { "\x1b[33m" };
    let reset = merged.reset();

    println!();
    println!("  {green}🔥 Blaze Demo — Interactive Tour{reset}");
    println!("  {yellow}Press ENTER after each step to continue...{reset}");
    println!();

    let steps: Vec<(&str, &str)> = vec![
        ("search -g '*.rs'", "🔍 Find all Rust files"),
        (
            "search 'fn main' -t f",
            "🔍 Search for 'fn main' in files only",
        ),
        ("view src/main.rs --plain", "👁️  View a file (plain mode)"),
        ("stats .", "📊 Code statistics"),
        ("stats --cocomo", "📊 COCOMO cost estimation"),
        ("jq -n 42", "🔧 JSON query (null-input + arithmetic)"),
        ("du -d 2 .", "💾 Disk usage (depth 2)"),
        ("ps -l", "⚙️  Process viewer (long mode)"),
        ("ps -t", "⚙️  Process tree view"),
        (
            "diff Cargo.toml Cargo.lock --unified",
            "📝 Compare two files",
        ),
        ("rename -n 'test_' 'demo_' *.md", "✏️  Dry-run rename"),
        ("log Cargo.toml -F 'blaze'", "📋 Filter log file"),
        ("net ping https://example.com", "🌍 Ping a URL"),
    ];

    for (cmd, description) in &steps {
        println!("  {cyan}── {description} ──{reset}");
        println!("  {yellow}${reset} blaze {cmd}");
        println!();
        pause();
        match execute_demo_command(cmd) {
            Ok(()) => {}
            Err(e) => {
                eprintln!("  {e}");
            }
        }
        println!();
    }

    println!("  {green}✅ Demo complete! Type 'exit' to quit, or try any command.{reset}");
    println!();
    Ok(())
}

/// Execute a demo step command.
///
/// Parses the command string into a subcommand name and arguments, then
/// delegates to [`dispatch_subcommand`] for execution.
fn execute_demo_command(cmd: &str) -> Result<()> {
    let parts: Vec<&str> = cmd.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(());
    }
    let subcmd = parts[0];
    let args = &parts[1..];
    dispatch_subcommand(subcmd, args)
}

fn pause() {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap_or(0);
}

// ─── Script Mode ─────────────────────────────────────────────────────────

fn run_script(path: &str, merged: &MergedShellConfig) -> Result<()> {
    let content =
        std::fs::read_to_string(path).with_context(|| format!("Failed to read script: {path}"))?;

    let mut rl = Editor::<ShellCompleter, FileHistory>::new()
        .map_err(|e| anyhow::anyhow!("Failed to create editor: {e}"))?;
    rl.set_helper(Some(ShellCompleter));

    for (line_num, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if merged.debug {
            eprintln!("  [{:>4}] {}", line_num + 1, trimmed);
        }
        if let Err(e) = handle_command(trimmed, &mut rl, merged) {
            eprintln!("  Script error at line {}: {:#}", line_num + 1, e);
        }
    }

    Ok(())
}
