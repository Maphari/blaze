# blaze du — Disk Usage Analyzer

> **A `du`-compatible disk usage analyzer with tree view, summary, JSON/CSV output, sorting, filtering, and config file support.**

blaze du recursively scans directories, computes total disk usage, and presents results in multiple formats with rich filtering and sorting options.

---

## Overview

```bash
blaze du                          # Tree view of current directory
blaze du src/                     # Analyze a specific directory
blaze du -d 2 src                 # Max depth 2
blaze du --summary                # Summary per directory only
blaze du --json > report.json     # JSON output
blaze du --csv | head -10         # CSV output
blaze du -S 10M                   # Only entries larger than 10 MB
```

---

## Features

### Output Formats

**Tree View (default):** Hierarchical display with indentation and sizes:

```
  1.2 GiB .
├─ 500.0 MiB └─ src
│  ├─ 200.0 MiB ├─ core
│  ├─ 150.0 MiB ├─ api
│  └─ 100.0 MiB └─ ui
├─ 300.0 MiB └─ tests
└─ 400.0 MiB └─ target
```

**Summary (`--summary`):** One line per top-level directory:

```
  1.2 GiB .
  500.0 MiB src
  300.0 MiB tests
  400.0 MiB target
```

**JSON (`--json`):** Full tree serialized as JSON for analysis:

```bash
blaze du --json > du-report.json
```

**CSV (`--csv`):** Flat list with path, size, and type columns:

```bash
blaze du --csv | head -10
# path,size,type
# .,1234567890,directory
# ./src,524288000,directory
```

### Depth Control

```bash
blaze du -d 1                      # Show top-level directories only
blaze du -d 3 src                  # Descend up to 3 levels
blaze du --min-depth 2             # Start showing from depth 2
```

### Size Filtering

```bash
blaze du -s 10M                    # Only entries >= 10 MB (min size)
blaze du -S 100M                   # Only entries <= 100 MB (max size)
blaze du -s 1M -S 50M             # Entries between 1 MB and 50 MB
```

### Sorting

```bash
blaze du --sort size               # Sort by size (default, largest first)
blaze du --sort name               # Sort alphabetically
blaze du -r --sort size            # Reverse sort (smallest first)
```

### Unit Options

```bash
blaze du --si                      # SI units (1000-based): KB, MB, GB
blaze du --apparent-size           # Show apparent size, not disk usage
```

### Hidden Files

```bash
blaze du -a                        # Include hidden files and directories
```

### Exclude Patterns

```bash
blaze du -E 'node_modules'         # Exclude node_modules
blaze du -E '*.log' -E 'target'    # Multiple exclude patterns
```

### Symlinks

```bash
blaze du --follow                  # Follow symbolic links
```

---

## Limit

```bash
blaze du -L 10                     # Show only top 10 entries
blaze du -L 5 --sort name          # Top 5 by name
```

---

## Configuration File

Located at `~/.config/blaze/du.toml`:

```toml
max_depth = 3
all = false
si = false
apparent_size = false
sort = "size"
limit = 50
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `PATH...` | | Path(s) to analyze (default: current directory) |
| `-a` | `--all` | Include hidden files |
| `-d` | `--max-depth NUM` | Maximum depth |
| | `--min-depth NUM` | Minimum depth to display |
| `-s` | `--min-size SIZE` | Minimum size (e.g. `1M`, `500k`) |
| `-S` | `--max-size SIZE` | Maximum size |
| `-E` | `--exclude PATTERN` | Exclude glob pattern (repeatable) |
| | `--sort COLUMN` | Sort by: `name`, `size` |
| `-r` | `--reverse` | Reverse sort |
| | `--tree` | Tree view (default) |
| | `--summary` | Summary per top-level dir |
| | `--json` | JSON output |
| | `--csv` | CSV output |
| | `--si` | SI units (1000, not 1024) |
| | `--apparent-size` | Apparent size |
| | `--no-header` | Hide header |
| `-L` | `--limit N` | Limit entries |
| | `--follow` | Follow symlinks |
| | `--config-file` | Print config file path |
| | `--config-dir` | Print config directory |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `du/cli.rs` | CLI argument parsing (`DuArgs`) |
| `du/config.rs` | Config file loading and merging |
| `du/run.rs` | Orchestrator, scanning, sorting, filtering, formatting |
| `du/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `globset` | Glob pattern matching for excludes |
| `serde_json` | JSON output |
| `serde` | Config file deserialization |
| `toml` | Config file parsing |
