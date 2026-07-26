# blaze jq — JSON Processor

> **A `jq`-compatible JSON processor for querying and transforming JSON data.**

blaze jq uses `jaq-core` to provide jq-compatible filter expressions — slice, map, filter, and transform JSON data from files or stdin with the same syntax as `jq`.

---

## Overview

```bash
blaze jq <filter> [file...]         # Apply filter to JSON file(s) or stdin
echo '{"name":"blaze"}' | blaze jq .name     # Pipe JSON via stdin
blaze jq '.dependencies | keys' Cargo.toml   # Query fields
```

---

## Filters

### Basic Filters

```bash
blaze jq '.' Cargo.toml                       # Pretty-print
blaze jq '.package.name' Cargo.toml            # Key lookup
blaze jq '.dependencies' Cargo.toml            # Object value
blaze jq '.dependencies | keys' Cargo.toml     # Pipeline
```

### Array Operations

```bash
blaze jq '.[]' data.json                       # Iterate array elements
blaze jq '.[0:3]' data.json                    # Slice (first 3 elements)
blaze jq '.[] | select(.active == true)'       # Filter array
```

### Object Construction

```bash
blaze jq '{name: .package.name, version: .package.version}' Cargo.toml
```

---

## Output Formats

### Pretty-printed (default)
```bash
blaze jq '.' data.json
# {
#   "name": "blaze",
#   "version": "0.1.0"
# }
```

### Compact (`-c`)
Single-line JSON output:
```bash
blaze jq -c '.' data.json
# {"name":"blaze","version":"0.1.0"}
```

### Raw (`-r`)
Print strings without JSON quoting:
```bash
blaze jq -r '.package.name' Cargo.toml
# blaze
```

### Monochrome (`--monochrome`)
Disable colored error output:
```bash
blaze jq --monochrome '.invalid' data.json
```

---

## Slurp Mode (`-s`)

When `--slurp` is used, `blaze jq` reads all input JSON values into a single array before applying the filter — matching `jq --slurp` behavior:

```bash
# Input (JSON Lines):
# {"a": 1}
# {"b": 2}
# {"c": 3}

blaze jq -s '.' data.jsonl
# [
#   {"a": 1},
#   {"b": 2},
#   {"c": 3}
# ]
```

---

## Null Input Mode (`-n`)

Construct values from scratch without any input:

```bash
blaze jq -n '{test: 42}'
# {
#   "test": 42
# }
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `FILTER` | | jq filter expression |
| `FILE...` | | Input JSON file(s) (default: stdin) |
| `-r` | `--raw-output` | Print strings without JSON quoting |
| `-c` | `--compact-output` | Single-line JSON output |
| `-s` | `--slurp` | Read all input into an array, apply filter once |
| `-n` | `--null-input` | Use `null` as input value |
| | `--monochrome` | Disable colored error output |

---

## Examples

```bash
# Extract a field
blaze jq '.version' Cargo.toml

# Format a package.json
blaze jq '{name, version, dependencies}' package.json

# Count array elements
blaze jq '.workspace.members | length' Cargo.toml

# Compact streaming output
tail -f logs.json | blaze jq -c '.message'

# Slurp multiple JSON objects
cat data/*.json | blaze jq -s '.[] | {id, name}'
```

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `jq/cli.rs` | CLI argument parsing (`JqArgs`) |
| `jq/run.rs` | Orchestrator, filter execution, output formatting |
| `jq/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `jaq-core` | jq filter engine |
| `jaq-json` | JSON value types |
| `jaq-std` | Standard jq library (select, map, etc.) |
| `serde_json` | JSON serialization |
