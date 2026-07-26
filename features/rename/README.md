# blaze rename — Batch File Renamer

> **A batch file renamer with regex support, dry-run preview, recursive mode, and backup files.**

blaze rename renames multiple files at once using regex pattern matching and replacement, with support for capture groups, recursive renaming, and safe dry-run previews.

---

## Overview

```bash
blaze rename PATTERN REPLACEMENT [files...]
```

```bash
blaze rename 'screenshot_' 'img_' *.png     # Rename PNG files
blaze rename '(.+)\.jpg$' '$1_old.jpg' *.jpg  # Capture group
blaze rename '.+\.png$' 'img.png' -R        # Recursive
blaze rename -d 'DSC_' 'photo_' *.jpg       # Dry-run preview
blaze rename -i 'report' 'REPORT' *.txt     # Case-insensitive
blaze rename '(.+)' '$1_backup' -n          # No backups, verbose
```

---

## Features

### Basic Renaming

Rename files by replacing a pattern with a replacement string:

```bash
blaze rename 'old_' 'new_' *.txt
# Before: old_file1.txt, old_file2.txt
# After:  new_file1.txt, new_file2.txt
```

### Regex Capture Groups

Use `$1`, `$2`, etc. to reference captured groups:

```bash
blaze rename '(.+)_(\d+)\.(.+)' '$2_$1.$3'  *.jpg
# Before: photo_01.jpg, screenshot_02.jpg
# After:  01_photo.jpg, 02_screenshot.jpg
```

### Recursive Mode (`-R`, `--recursive`)

Recurse into subdirectories to rename files:

```bash
blaze rename '.+' 'backup_&' -R
# Renames all files recursively, preserving directory structure
```

### Dry-run (`-d`, `--dry-run`)

Preview changes without actually renaming files:

```bash
blaze rename -d 'IMG_' 'photo_' *.jpg
# Would rename: IMG_001.jpg → photo_001.jpg
# Would rename: IMG_002.jpg → photo_002.jpg
# (no files changed)
```

### Case-insensitive (`-i`, `--ignore-case`)

Match patterns case-insensitively:

```bash
blaze rename -i 'report' 'REPORT' *.txt
# Matches: Report, REPORT, report
```

### Backup Files

By default, `.bak` backup files are created before renaming. Use `-n` / `--no-backup` to skip:

```bash
blaze rename '(.+)\.txt$' '$1.bak' *.txt     # Creates .bak files
blaze rename -n '(.+)\.txt$' '$1.bak' *.txt  # No backups
```

### Verbose Mode (`--verbose`)

Show detailed rename operations:

```bash
blaze rename --verbose '(.+)' '$1_test' *.rs
# Renaming: src/main.rs → src/main_test.rs
# Renaming: src/lib.rs → src/lib_test.rs
```

### Default File Selection

If no files are specified, blaze renames all files in the current directory:

```bash
blaze rename ' ' '_'                         # Replace spaces with underscores
# (operates on all files in current directory)
```

---

## Examples

```bash
# Replace spaces with underscores in all text files
blaze rename ' ' '_' *.txt

# Add prefix to image files
blaze rename '(.+)\.png$' 'vacation_$1.png' *.png

# Change file extensions
blaze rename '(.+)\.htm$' '$1.html' *.htm

# Remove date prefix from files
blaze rename '\d{4}-\d{2}-\d{2}_(.+)' '$1' *.log

# Normalize filenames to lowercase
blaze rename -i '(.+)\.JPG$' '$1.jpg' *.JPG

# Preview before renaming
blaze rename -d '(.+)' 'bak_$1' *.rs

# Recursive renaming with preview
blaze rename -d -R '(.+)\.config$' '$1.settings'
```

---

## Safety

blaze rename prioritizes safety with:

1. **Dry-run mode** (`-d`): Preview all changes before executing
2. **Backup files** (default): Original files are backed up as `.bak` before renaming
3. **No-overwrite protection**: Will not rename if the target filename already exists
4. **Verbose output** (`--verbose`): See exactly what was renamed

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `PATTERN` | | Regex pattern to match in filenames |
| `REPLACEMENT` | | Replacement string (supports `$1`, `$2`) |
| `FILE...` | | Files to rename (default: all in current dir) |
| `-R` | `--recursive` | Recurse into subdirectories |
| `-d` | `--dry-run` | Preview without renaming |
| `-i` | `--ignore-case` | Case-insensitive matching |
| `-n` | `--no-backup` | Skip creating `.bak` backups |
| | `--verbose` | Show detailed operations |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `rename/cli.rs` | CLI argument parsing (`RenameArgs`) |
| `rename/run.rs` | Pattern matching, file renaming, dry-run, backup |
| `rename/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `regex` | Regex pattern matching and capture groups |
