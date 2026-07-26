# blaze ps — Process Viewer

> **A `procs`/`ps`-compatible process viewer with filtering, sorting, tree view, watch mode, and customizable columns.**

blaze ps displays running system processes with rich filtering, dynamic column selection, tree view, and real-time watch mode. Uses `sysinfo` for cross-platform process information.

---

## Overview

```bash
blaze ps                          # Show all processes (sorted by CPU)
blaze ps ssh firefox              # Filter by keywords (OR match)
blaze ps --and postgres idle      # AND mode: all keywords must match
blaze ps -t                       # Tree view (parent-child)
blaze ps -w 3                     # Watch mode, refresh every 3 seconds
blaze ps -l                       # Long format (all columns)
blaze ps -o pid,cpu,mem,command   # Custom columns
blaze ps -U root                  # Filter by user
```

---

## Features

### Process Listing

Default view shows PID, CPU%, MEM%, State, User, and Command columns, sorted by CPU usage (descending).

```
  PID  CPU%  MEM% STATE USER  COMMAND
 2345  12.3   4.5 sleep john  /usr/bin/firefox
 1234   8.1   2.3 sleep root  /usr/lib/systemd
 3456   5.7   1.2 run   jane  /usr/bin/code
```

### Keyword Search

By default, multiple keywords act as **OR** (processes matching any keyword):

```bash
blaze ps ssh firefox      # Processes named 'ssh' OR 'firefox'
```

Use `--and` for **AND** mode (processes must match all keywords):

```bash
blaze ps --and postgres idle   # Postgres processes in idle state
```

### PID Filtering

```bash
blaze ps -p 1234,5678    # Show specific PIDs
blaze ps -p 1             # Show PID 1 (init/systemd)
```

### User Filtering

```bash
blaze ps -U root          # Show root's processes
blaze ps -U jane          # Show Jane's processes
```

### Tree View

Display processes in a hierarchical tree showing parent-child relationships:

```bash
blaze ps -t
```

```
  PID  CPU%  COMMAND
 1     0.0  systemd
├─ 123   0.0  ├─ systemd-journald
├─ 456   0.0  ├─ systemd-logind
├─ 789   2.1  ├─ firefox
│ ├─ 790   0.5  │ ├─ firefox --contentproc
│ └─ 791   0.3  │ └─ firefox --gpuproc
```

### Watch Mode

Continuously refresh the process list:

```bash
blaze ps -w              # Refresh every 2 seconds (default)
blaze ps -w 5            # Refresh every 5 seconds
```

### Custom Columns

Use `-o` / `--columns` to select which columns to display:

```bash
blaze ps -o pid,cpu,mem,command
blaze ps -o pid,ppid,state,user,start,command
```

Available columns and aliases:

| Column | Aliases | Description |
|--------|---------|-------------|
| `pid` | — | Process ID |
| `ppid` | — | Parent process ID |
| `cpu` | — | CPU usage percentage |
| `mem` | `memory` | Memory usage percentage |
| `thr` | `thread`, `threads` | Thread count |
| `state` | `status`, `stat` | Process state |
| `user` | `uid` | Process owner |
| `start` | `stime`, `time` | Process start time |
| `command` | `cmd`, `comm`, `args` | Command line |

### Long Mode

Show all columns at once:

```bash
blaze ps -l
# Shows: PID, PPID, CPU%, MEM%, THR, STATE, USER, START, COMMAND
```

### Summary Mode

Show system-wide process summary:

```bash
blaze ps -S
# Processes: 342  |  CPUs: 8  |  Memory: 45.2% (18.5GiB/42.0GiB)
```

### Sort Direction

Use `-r` / `--reverse` to reverse sort order:

```bash
blaze ps -s pid -r      # PIDs descending
blaze ps -s mem         # Memory ascending
```

---

## Process States

| State | Meaning |
|-------|---------|
| `idle` | Idle |
| `run` | Running |
| `sleep` | Sleeping |
| `stop` | Stopped |
| `zomb` | Zombie |
| `trace` | Tracing |
| `dead` | Dead |
| `wkill` | Wakekill |
| `waking` | Waking |
| `park` | Parked |
| `lock` | Lock blocked |
| `unint` | Uninterruptible disk sleep |
| `?` | Unknown |

---

## Configuration File

Located at `~/.config/blaze/ps.toml`:

```toml
columns = ["pid", "cpu", "mem", "state", "user", "command"]
sort = "cpu"
tree = false
long = false
no_header = false
limit = 100
watch_interval = 2.0
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `KEYWORDS...` | | Search keywords (default: show all) |
| `-s` | `--sort COLUMN` | Sort by: `pid`, `user`, `cpu`, `mem`, `state`, `time`, `name` |
| `-r` | `--reverse` | Reverse sort order |
| `-t` | `--tree` | Show process tree |
| `-w` | `--watch SECONDS` | Watch mode refresh interval |
| `-l` | `--long` | Show all columns |
| `-p` | `--pid PIDS` | Filter by PID(s) |
| `-U` | `--user USER` | Filter by user |
| `-S` | `--summary` | Show system summary |
| `-o` | `--columns COLUMNS` | Custom columns |
| | `--no-header` | Hide header row |
| | `--limit N` | Limit number of processes |
| | `--and` | AND mode for keywords |
| | `--list-columns` | List available columns |
| | `--config-file` | Print config file path |
| | `--config-dir` | Print config directory |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `ps/cli.rs` | CLI argument parsing, `ColumnSelection` enum, `default_columns()` |
| `ps/config.rs` | Config file loading and merging |
| `ps/run.rs` | Orchestrator, filtering, sorting, rendering |
| `ps/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `sysinfo` | Cross-platform process information |
| `toml` | Config file parsing |
| `serde` | Config file deserialization |
