# blaze bench — Benchmark Tool

> **A command benchmarking tool that measures execution time with warmup runs and statistical reporting.**

blaze bench runs a command multiple times, collects timing data, and reports statistics including min, max, mean, and median execution times.

---

## Overview

```bash
blaze bench -- ls -la                    # Benchmark ls
blaze bench -n 20 -w 5 -- cargo build   # 20 runs, 5 warmup
blaze bench -- cargo test                # Benchmark tests
blaze bench --json -- curl example.com  # JSON output
blaze bench --csv -- grep foo bar.txt   # CSV output
```

---

## How It Works

1. **Warmup phase**: Runs the command `N` times (configurable) to warm up caches and I/O
2. **Measurement phase**: Runs the command `N` times, timing each execution
3. **Statistics**: Computes min, max, mean, median from timing data
4. **Output**: Formats results as text, JSON, or CSV

---

## Options

### Run Count (`-n`, `--count`)

Number of timed runs (default: 10):

```bash
blaze bench -n 5 -- ls              # 5 runs
blaze bench -n 100 -- mytool        # 100 runs for accuracy
```

### Warmup Runs (`-w`, `--warmup`)

Number of warmup runs before timing (default: 2):

```bash
blaze bench -w 5 -- cargo build     # 5 warmup runs
blaze bench -w 0 -- echo hi         # No warmup
```

---

## Output Formats

### Text (default)

```
Benchmark: curl example.com
10 iterations (2 warmup):
  Min:    0.3124s
  Max:    0.8912s
  Mean:   0.5432s
  Median: 0.5123s
  Total:  5.4321s
```

### JSON (`--json`)

```json
{
  "command": "curl example.com",
  "count": 10,
  "min": 0.3124,
  "max": 0.8912,
  "mean": 0.5432,
  "median": 0.5123,
  "times": [0.5123, 0.5432, ...]
}
```

### CSV (`--csv`)

```csv
iteration,time_seconds
1,0.5123
2,0.5432
...
min,0.3124
max,0.8912
mean,0.5432
median,0.5123
```

---

## Examples

```bash
# Basic benchmark
blaze bench -- ls -la

# Web server request
blaze bench -n 20 -- curl http://localhost:8080

# Build time
blaze bench -n 3 -w 1 -- cargo build

# Search performance
blaze bench -n 50 -- grep -r "pattern" src/

# Export data
blaze bench --json -- mycommand > results.json
blaze bench --csv -- mycommand > results.csv
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `CMD...` | | Command to benchmark (use `--` to separate) |
| `-n` | `--count NUM` | Number of runs (default: 10) |
| `-w` | `--warmup NUM` | Warmup runs (default: 2) |
| | `--json` | JSON output |
| | `--csv` | CSV output |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `bench/cli.rs` | CLI argument parsing (`BenchArgs`) |
| `bench/run.rs` | Command execution, timing, statistics, output |
| `bench/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| (none) | Pure std — uses `std::process::Command` and `std::time::Instant` |
