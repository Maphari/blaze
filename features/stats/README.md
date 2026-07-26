# blaze stats — Code Statistics with COCOMO & Git Insights

> **A `tokei`-compatible code statistics tool with COCOMO cost estimation and Git author/churn insights.**

blaze stats analyzes source code directories and produces detailed statistics per language — lines of code, comments, blanks, and file counts — with optional COCOMO project cost estimates and Git repository analysis.

---

## Overview

```bash
blaze stats                          # Stats for current directory
blaze stats src/                     # Stats for a specific directory
blaze stats src/ tests/              # Multiple directories
blaze stats --type Rust,Python       # Filter by language
blaze stats --json --cocomo          # JSON + cost estimation
blaze stats --git                     # Include Git insights
```

---

## Usage

### Basic Statistics

```bash
blaze stats .
```

Example output:
```
┌──────────────┬──────┬───────┬──────┬─────────┬──────────┐
│ Language     │ Files│ Lines │ Code │ Comments│ Blanks   │
├──────────────┼──────┼───────┼──────┼─────────┼──────────┤
│ Rust         │  42  │  5432 │ 4231 │   712   │   489    │
│ Python       │  12  │  1560 │ 1230 │   210   │   120    │
│ TOML         │   3  │   120 │   80 │    20   │    20    │
├──────────────┼──────┼───────┼──────┼─────────┼──────────┤
│ Total        │  57  │  7112 │ 5541 │   942   │   629    │
└──────────────┴──────┴───────┴──────┴─────────┴──────────┘
```

### Sorting

Sort results by different columns:
```bash
blaze stats -s files        # Sort by file count
blaze stats -s lines        # Sort by total lines
blaze stats -s code         # Sort by code lines
blaze stats -s comments     # Sort by comment lines
blaze stats -s blanks       # Sort by blank lines
blaze stats -s name         # Sort alphabetically (default)
```

### Per-file Statistics

```bash
blaze stats -f              # Show per-file breakdown
```

### Language Filtering

```bash
blaze stats -t Rust                    # Rust only
blaze stats -t Rust,Python,TypeScript  # Multiple languages
```

---

## COCOMO Cost Estimation

When `--cocomo` is passed, `blaze stats` computes **Basic COCOMO** (Constructive Cost Model, Boehm 1981) estimates across three project modes:

| Mode | Description | Effort Formula |
|------|-------------|----------------|
| **Organic** | Small teams, familiar environment | `PM = 2.4 × KLOC^1.05` |
| **Semi-detached** | Mixed experience, intermediate | `PM = 3.0 × KLOC^1.12` |
| **Embedded** | Tight constraints, high complexity | `PM = 3.6 × KLOC^1.20` |

Each mode computes:
- **Effort (PM)**: Person-months required
- **Duration (TDEV)**: `2.5 × PM^d` (calendar months)
- **Team Size**: PM / TDEV (average people)
- **Cost**: Based on average salary (`--salary`, default $120,000/year)

```bash
blaze stats --cocomo                              # Default salary
blaze stats --cocomo --salary 150000              # Custom salary
blaze stats --json --cocomo                       # Machine-readable
```

---

## Git Insights

When `--git` is passed inside a Git repository, `blaze stats` shows:

### Author Statistics

Top 15 contributors by commit count:

```
Author              Commits
────────────────────────────────────────
Alice Johnson          342
Bob Smith              189
Carol Davis             98
...                    ...
────────────────────────────────────────
Total                 1024
```

### Code Churn

Top 20 most frequently changed files:

```
Commits  File
────────────────────────────────────────
   125  src/core/engine.rs
    98  src/api/routes.rs
    76  src/lib.rs
```

Git history is limited to the most recent **1000 commits** for performance.

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `PATH...` | | Directories/files to analyze (default: current dir) |
| `-t` | `--type LANGUAGES` | Filter by language(s), comma-separated |
| `-s` | `--sort COLUMN` | Sort by: `name`, `files`, `lines`, `code`, `comments`, `blanks` |
| `-f` | `--files` | Show per-file statistics |
| `-H` | `--hidden` | Include hidden files |
| `-n` | `--no-ignore` | Don't respect `.gitignore` |
| `-E` | `--exclude PATTERN` | Exclude files matching pattern (repeatable) |
| | `--json` | Output in JSON format |
| | `--cocomo` | Show COCOMO cost estimates |
| | `--salary USD` | Average salary per year (default: 120000) |
| | `--git` | Show Git insights |
| | `--list-languages` | List supported languages |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `stats/cli.rs` | CLI argument parsing (`StatsArgs`) |
| `stats/run.rs` | Orchestrator — collects stats, filters, sorts, dispatches output |
| `stats/cocomo.rs` | COCOMO estimation logic |
| `stats/git.rs` | Git history analysis (authors, churn) |
| `stats/json.rs` | JSON output formatting |
| `stats/table.rs` | Table output formatting |
| `stats/languages.rs` | Language listing |
| `stats/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `tokei` | Code counting engine |
| `serde_json` | JSON output |
| `git2` | Git repository analysis |
| `anyhow` | Error handling |
