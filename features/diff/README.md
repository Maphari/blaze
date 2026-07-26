# blaze diff — File Comparison Tool

> **A file comparison tool with unified and side-by-side views, git diff integration, and directory comparison.**

blaze diff compares two files or directories and shows differences in unified or side-by-side format. It also supports viewing unstaged git changes.

---

## Overview

```bash
blaze diff file1.txt file2.txt        # Unified diff
blaze diff --side-by-side a.txt b.txt # Side-by-side view
blaze diff --git                       # Git unstaged changes
blaze diff -c 5 file1.txt file2.txt   # 5 context lines
blaze diff -w file1.txt file2.txt     # Ignore whitespace
```

---

## Modes

### File Comparison

Compare two files with line-level diffs:

```bash
blaze diff old.txt new.txt
blaze diff --side-by-side left.rs right.rs
```

Output uses LCS (Longest Common Subsequence) to compute minimal differences. Lines are shown with markers:
- ` ` — Unchanged line
- `+` — Added line (in file2 but not file1)
- `-` — Removed line (in file1 but not file2)

### Git Diff Mode

View unstaged changes in the working directory:

```bash
blaze diff --git                        # All unstaged changes
blaze diff --git src/main.rs            # Single file git diff
```

Shows per-file stats and patch content:
```
3 files changed, 42 insertions(+), 15 deletions(-)
--- a/src/main.rs
+++ b/src/main.rs
@@ -10,6 +10,8 @@
 fn main() {
     println!("Hello");
+    println!("New line");
 }
```

### Directory Comparison

Compare directory listings (lists contents of both directories):

```bash
blaze diff dir1/ dir2/
```

---

## Output Formats

### Unified (default)

Standard `---`/`+++` format:

```
--- a.txt
+++ b.txt
  line 1
  line 2
- old content
+ new content
  line 5
```

### Side-by-side

Two-column layout with `│` separator:

```
old.txt            │ new.txt
─────────────────────────────────────────────
line 1             │ line 1
line 2             │ line 2
old content        │ new content
line 5             │ line 5
```

When lines differ, the separator changes from ` ` to `│`.

---

## Options

### Context Lines (`-c`, `--context`)

Control how many lines of context surround each change:

```bash
blaze diff -c 1 old.txt new.txt     # 1 line of context
blaze diff -c 5 old.txt new.txt     # 5 lines of context
```

### Ignore Whitespace (`-w`, `--ignore-whitespace`)

Ignore whitespace differences when comparing lines:

```bash
blaze diff -w old.txt new.txt       # Ignores trailing spaces, tabs, etc.
```

### Color (`--color`)

Control color output:

```bash
blaze diff --color always           # Always use color
blaze diff --color never            # Never use color
blaze diff --color auto             # Use color based on terminal (default)
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `FILE1` `FILE2` | | Files or directories to compare |
| `-g` | `--git` | Show git diff (unstaged changes) |
| `-c` | `--context NUM` | Context lines (default: 3) |
| | `--side-by-side` | Side-by-side view |
| | `--color WHEN` | Color: `auto`, `always`, `never` |
| `-w` | `--ignore-whitespace` | Ignore whitespace |

---

## Examples

```bash
# Basic file diff
blaze diff a.txt b.txt

# Side-by-side
blaze diff --side-by-side a.txt b.txt

# Git diff - all unstaged changes
blaze diff --git

# Git diff - single file
blaze diff --git src/main.rs

# Custom context
blaze diff -c 5 a.txt b.txt

# Ignore whitespace
blaze diff -w a.txt b.txt
```

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `diff/cli.rs` | CLI argument parsing (`DiffArgs`) |
| `diff/run.rs` | LCS diff engine, unified/side-by-side rendering, git diff |
| `diff/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `git2` | Git diff integration |
| `terminal_size` | Terminal dimensions for side-by-side |
