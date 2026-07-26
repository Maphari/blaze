//! Orchestrator for `blaze ps`.
//!
//! Collects system process information via `sysinfo`, filters and sorts
//! it according to CLI arguments, and renders a table (or tree) view
//! with dynamically selectable columns.

use anyhow::Result;
use clap::Parser;
use std::time::Duration;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, Users};

use std::cmp::Reverse;

use crate::ps::cli::{default_columns, ColumnSelection, PsArgs};
use crate::ps::config::{load_config_file, merge_config, resolve_columns, PsConfigFile};

/// Run `blaze ps` with arguments parsed from the environment.
pub fn run() -> Result<()> {
    let args = PsArgs::parse();
    run_with_args(args)
}

/// Run `blaze ps` with already-parsed arguments.
pub fn run_with_args(args: PsArgs) -> Result<()> {
    let system = System::new();

    // Load config file
    let config_file: PsConfigFile = load_config_file();

    // Handle meta commands
    if args.list_columns {
        for name in &[
            "pid", "ppid", "cpu", "mem", "thr", "state", "user", "start", "command",
        ] {
            println!("{name}");
        }
        return Ok(());
    }
    if args.config_file {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze").join("ps.toml")) {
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

    run_with_system(system, args, config_file)
}

fn run_with_system(mut system: System, args: PsArgs, config_file: PsConfigFile) -> Result<()> {
    let users = Users::new_with_refreshed_list();
    let merged = merge_config(&args, &config_file);
    let columns: Vec<ColumnSelection> =
        resolve_columns(&args, &config_file).unwrap_or_else(|| default_columns(args.long));

    loop {
        // Refresh process list (skip disks, networks, etc. for speed)
        system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            false,
            ProcessRefreshKind::everything(),
        );

        // Collect and filter processes
        let all_processes: Vec<&sysinfo::Process> = system.processes().values().collect();
        let mut filtered = apply_filters(all_processes, &args, &users);

        // Sort
        apply_sort(&mut filtered, &users, &args);

        // Apply limit
        if let Some(limit) = merged.limit {
            filtered.truncate(limit);
        }

        // Print
        if args.summary {
            print_summary(&system);
        }

        let show_header = !merged.no_header;

        if args.tree {
            print_tree(&filtered, &system, &args, &users, &columns, show_header);
        } else {
            print_table(&filtered, &system, &users, &columns, show_header);
        }

        // Watch mode: sleep and repeat, or exit
        if let Some(interval) = args.watch {
            std::thread::sleep(Duration::from_secs_f32(interval));
            print!("\x1b[2J\x1b[H");
        } else {
            break;
        }
    }

    Ok(())
}

/// Apply PID, user, and keyword filters.
fn apply_filters<'a>(
    processes: Vec<&'a sysinfo::Process>,
    args: &PsArgs,
    users: &Users,
) -> Vec<&'a sysinfo::Process> {
    let mut filtered = processes;

    // Filter by PID
    if let Some(ref pid_str) = args.pids {
        let wanted: Vec<u32> = pid_str
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        filtered.retain(|p| wanted.contains(&p.pid().as_u32()));
    }

    // Filter by user
    if let Some(ref user) = args.user {
        let user_lower = user.to_lowercase();
        filtered.retain(|p| {
            p.user_id()
                .and_then(|uid| users.get_user_by_id(uid))
                .map(|u| u.name().to_lowercase() == user_lower)
                .unwrap_or(false)
        });
    }

    // Filter by keywords (match against user and command)
    if !args.keywords.is_empty() {
        filtered.retain(|p| {
            let cmd = p
                .cmd()
                .iter()
                .map(|os| os.to_string_lossy())
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            let p_name = p.name().to_string_lossy().to_lowercase();
            let p_user = p
                .user_id()
                .and_then(|uid| users.get_user_by_id(uid))
                .map(|u| u.name().to_lowercase())
                .unwrap_or_default();

            if args.and_mode {
                args.keywords.iter().all(|kw| {
                    let kw = kw.to_lowercase();
                    cmd.contains(&kw) || p_name.contains(&kw) || p_user.contains(&kw)
                })
            } else {
                args.keywords.iter().any(|kw| {
                    let kw = kw.to_lowercase();
                    cmd.contains(&kw) || p_name.contains(&kw) || p_user.contains(&kw)
                })
            }
        });
    }

    filtered
}

/// Sort processes by the given column.
fn apply_sort(filtered: &mut Vec<&sysinfo::Process>, users: &Users, args: &PsArgs) {
    let sort_key = args.sort.to_lowercase();
    match sort_key.as_str() {
        "pid" => filtered.sort_by_key(|p| Reverse(p.pid().as_u32())),
        "user" => {
            filtered.sort_by(|a, b| {
                let a_u = a
                    .user_id()
                    .and_then(|uid| users.get_user_by_id(uid))
                    .map(|u| u.name())
                    .unwrap_or("");
                let b_u = b
                    .user_id()
                    .and_then(|uid| users.get_user_by_id(uid))
                    .map(|u| u.name())
                    .unwrap_or("");
                a_u.cmp(b_u)
            });
        }
        "mem" => filtered.sort_by(|a, b| {
            b.memory()
                .partial_cmp(&a.memory())
                .unwrap_or(std::cmp::Ordering::Equal)
        }),
        "state" => filtered.sort_by(|a, b| {
            let a_s = format!("{:?}", a.status());
            let b_s = format!("{:?}", b.status());
            a_s.cmp(&b_s)
        }),
        "time" => {
            filtered.sort_by(|a, b| {
                b.cpu_usage()
                    .partial_cmp(&a.cpu_usage())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        "name" => filtered.sort_by(|a, b| {
            a.name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.name().to_string_lossy().to_lowercase())
        }),
        _ => {
            filtered.sort_by(|a, b| {
                b.cpu_usage()
                    .partial_cmp(&a.cpu_usage())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        }
    }

    // Reverse if requested
    if args.reverse_sort {
        filtered.reverse();
    }
}

/// Print a summary line with total process count, CPU, and memory.
fn print_summary(system: &System) {
    let total = system.processes().len();
    let cpu_count = system.cpus().len();
    let memory = system.total_memory();
    let used_memory = system.used_memory();
    let mem_pct = if memory > 0 {
        used_memory as f64 / memory as f64 * 100.0
    } else {
        0.0
    };

    println!(
        "Processes: {total}  |  CPUs: {cpu_count}  |  Memory: {:.1}% ({}/{})",
        mem_pct,
        format_bytes(used_memory),
        format_bytes(memory)
    );
    println!();
}

// ─── Dynamic column rendering ────────────────────────────────────────────

/// Render a formatted value for a given column.
pub fn column_value(
    process: &sysinfo::Process,
    col: &ColumnSelection,
    system: &System,
    users: &Users,
) -> String {
    match col {
        ColumnSelection::Pid => format!("{}", process.pid().as_u32()),
        ColumnSelection::Ppid => format!("{}", process.parent().map(|pp| pp.as_u32()).unwrap_or(0)),
        ColumnSelection::Cpu => format!("{:.1}", process.cpu_usage()),
        ColumnSelection::Mem => format!("{:.1}", memory_percent(process, system)),
        ColumnSelection::Thr => format!("{}", process.tasks().map(|t| t.len()).unwrap_or(0)),
        ColumnSelection::State => format_status(process.status()),
        ColumnSelection::User => process
            .user_id()
            .and_then(|uid| users.get_user_by_id(uid))
            .map(|u| shorten_user(u.name(), 5))
            .unwrap_or_else(|| "?".to_string()),
        ColumnSelection::Start => format_start_time(process),
        ColumnSelection::Command => format_command(process, 60),
    }
}

/// Render the header row for a column set.
pub fn render_header(columns: &[ColumnSelection]) -> String {
    columns
        .iter()
        .map(|col| {
            let w = col.width();
            if w > 0 {
                format!("{:>width$}", col.header(), width = w)
            } else {
                col.header().to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Render a data row for a process.
pub fn render_row(
    process: &sysinfo::Process,
    columns: &[ColumnSelection],
    system: &System,
    users: &Users,
) -> String {
    columns
        .iter()
        .map(|col| {
            let val = column_value(process, col, system, users);
            let w = col.width();
            if w > 0 {
                format!("{:>width$}", val, width = w)
            } else {
                val
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Print processes as a table.
fn print_table(
    processes: &[&sysinfo::Process],
    system: &System,
    users: &Users,
    columns: &[ColumnSelection],
    show_header: bool,
) {
    if processes.is_empty() {
        println!("No matching processes found.");
        return;
    }

    if show_header {
        println!("{}", render_header(columns));
    }

    for p in processes {
        println!("{}", render_row(p, columns, system, users));
    }
}

/// Print processes as a tree (parent-child relationships).
fn print_tree(
    processes: &[&sysinfo::Process],
    system: &System,
    _args: &PsArgs,
    users: &Users,
    columns: &[ColumnSelection],
    show_header: bool,
) {
    if processes.is_empty() {
        println!("No matching processes found.");
        return;
    }

    let pid_set: std::collections::HashSet<u32> =
        processes.iter().map(|p| p.pid().as_u32()).collect();

    if show_header {
        println!("{}", render_header(columns));
    }

    let mut sorted = processes.to_vec();
    sorted.sort_by_key(|a| a.pid().as_u32());

    // Build children map once for O(n) lookups
    let mut children_map: std::collections::HashMap<u32, Vec<&sysinfo::Process>> =
        std::collections::HashMap::new();
    for p in &sorted {
        if let Some(parent) = p.parent() {
            let ppid = parent.as_u32();
            children_map.entry(ppid).or_default().push(*p);
        }
    }

    for root in &sorted {
        let parent_pid = root.parent().map(|pp| pp.as_u32());
        if parent_pid.map(|pp| !pid_set.contains(&pp)).unwrap_or(true) {
            print_tree_node(root, 0, &children_map, system, users, columns);
        }
    }
}

fn print_tree_node<'a>(
    process: &'a sysinfo::Process,
    depth: usize,
    children_map: &std::collections::HashMap<u32, Vec<&'a sysinfo::Process>>,
    system: &System,
    users: &Users,
    columns: &[ColumnSelection],
) {
    let prefix = "  ".repeat(depth);
    let connector = if depth == 0 { "" } else { "├─" };

    let row = render_row(process, columns, system, users);
    println!("{}{}{}", prefix, connector, row);

    if let Some(children) = children_map.get(&process.pid().as_u32()) {
        for child in children {
            print_tree_node(child, depth + 1, children_map, system, users, columns);
        }
    }
}

/// Format process status into a short string.
pub fn format_status(status: sysinfo::ProcessStatus) -> String {
    match status {
        sysinfo::ProcessStatus::Idle => "idle".into(),
        sysinfo::ProcessStatus::Run => "run".into(),
        sysinfo::ProcessStatus::Sleep => "sleep".into(),
        sysinfo::ProcessStatus::Stop => "stop".into(),
        sysinfo::ProcessStatus::Zombie => "zomb".into(),
        sysinfo::ProcessStatus::Tracing => "trace".into(),
        sysinfo::ProcessStatus::Dead => "dead".into(),
        sysinfo::ProcessStatus::Wakekill => "wkill".into(),
        sysinfo::ProcessStatus::Waking => "waking".into(),
        sysinfo::ProcessStatus::Parked => "park".into(),
        sysinfo::ProcessStatus::LockBlocked => "lock".into(),
        sysinfo::ProcessStatus::UninterruptibleDiskSleep => "unint".into(),
        sysinfo::ProcessStatus::Unknown(_) => "?".into(),
    }
}

/// Calculate memory percentage for a process.
pub fn memory_percent(process: &sysinfo::Process, system: &System) -> f64 {
    let total_memory = system.total_memory();
    if total_memory > 0 {
        process.memory() as f64 / total_memory as f64 * 100.0
    } else {
        0.0
    }
}

/// Format process command, truncating if too long.
pub fn format_command(process: &sysinfo::Process, max_len: usize) -> String {
    let cmd = process
        .cmd()
        .iter()
        .map(|os| os.to_string_lossy())
        .collect::<Vec<_>>()
        .join(" ");
    if cmd.len() > max_len {
        format!("{}…", &cmd[..max_len.saturating_sub(1)])
    } else {
        cmd
    }
}

/// Shorten a user name to a given max width.
pub fn shorten_user(user: &str, max: usize) -> String {
    if user.len() > max {
        format!("{}…", &user[..max.saturating_sub(1)])
    } else {
        user.to_string()
    }
}

/// Format elapsed seconds into a human-readable duration string.
pub fn format_elapsed(seconds: u64) -> String {
    if seconds < 60 {
        "just now".into()
    } else if seconds < 3600 {
        format!("{}m ago", seconds / 60)
    } else if seconds < 86400 {
        format!("{}h ago", seconds / 3600)
    } else {
        format!("{}d ago", seconds / 86400)
    }
}

/// Format process start time.
fn format_start_time(process: &sysinfo::Process) -> String {
    let start = process.start_time();
    if start == 0 {
        return "??:??:??".into();
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format_elapsed(now.saturating_sub(start))
}

/// Format bytes to human-readable string.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    format!("{:.1}{}", size, UNITS[unit_idx])
}
