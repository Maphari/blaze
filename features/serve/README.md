# blaze serve — HTTP File Server

> **A lightweight HTTP file server with directory listing, CORS support, basic authentication, request logging, and a search API.**

blaze serve is an embedded HTTP server that serves static files over HTTP with a dark-themed directory listing, optional authentication, and a file search API.

---

## Overview

```bash
blaze serve                          # Start on port 8080
blaze serve -p 3000 -o              # Port 3000 + open browser
blaze serve -d /var/www             # Custom root directory
blaze serve --cors -l               # CORS enabled with logging
blaze serve -a admin:secret         # Password-protected
blaze serve -H 0.0.0.0              # Listen on all interfaces
```

---

## Features

### Static File Serving

Serves files from the specified root directory with correct MIME types:

```bash
blaze serve -d ./public              # Serve from public/
blaze serve                          # Serve from current directory
```

### Directory Listing

When a directory is requested without an `index.html`, blaze serves a dark-themed directory listing page with breadcrumbs, file sizes, and modification dates.

```
Index of /src
┌──────────────────────────────────────────────┐
│ ↑ Parent directory                           │
│ 📄 cli.rs          3.2 KB  2024-01-15 10:30 │
│ 📄 lib.rs         12.1 KB  2024-01-15 11:45 │
│ 📁 core/               -   2024-01-14 09:20 │
│ 📁 ui/                 -   2024-01-13 16:00 │
└──────────────────────────────────────────────┘
```

The listing page is inspired by GitHub Dark theme with:
- File/directory icons (📄/📁)
- Breadcrumb navigation
- Sorted entries (directories first, then files, both alphabetical)
- Human-readable file sizes
- Formatted timestamps

### CORS Support

Enable CORS headers for cross-origin requests:

```bash
blaze serve --cors
# Adds: Access-Control-Allow-Origin: *
#       Access-Control-Allow-Methods: GET, OPTIONS
```

### Basic Authentication

Protect the server with username:password authentication:

```bash
blaze serve -a admin:mysecret
# All requests require Authorization header with Basic auth
# Server returns 401 Unauthorized if missing/invalid
```

### Request Logging

Enable request logging to stderr:

```bash
blaze serve -l
# GET /index.html HTTP/1.1
# GET /api/search?q=rust HTTP/1.1
```

### Browser Auto-open

Automatically open the server URL in the default browser:

```bash
blaze serve -o
# Opens http://127.0.0.1:8080 in browser
```

### Directory Listing Toggle

```bash
blaze serve --no-listing           # Return 403 for directories without index.html
```

### Symlinks

```bash
blaze serve --no-symlinks          # Don't follow symbolic links
```

---

## API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/path/to/file` | GET | Serve static files |
| `/path/to/dir/` | GET | Directory listing or index.html |
| `/api/health` | GET | Health check |
| `/api/search?q=PATTERN&max=N&hidden=true` | GET | File search |

### Health Check

```
GET /api/health
→ 200 OK
→ Content-Type: application/json
→ {"status":"ok","service":"blaze serve"}
```

### Search API

```
GET /api/search?q=config
→ 200 OK
→ Content-Type: application/json
→ {
→   "query": "config",
→   "total": 3,
→   "results": [
→     {"name": "config.rs",       "path": "/config.rs",       "size": 2048, "is_dir": false, "modified": "2024-01-15 10:30"},
→     {"name": "serve.toml",      "path": "/serve.toml",      "size": 128,  "is_dir": false, "modified": "2024-01-14 09:20"},
→     {"name": "config",          "path": "/config",          "size": 0,    "is_dir": true,  "modified": "2024-01-13 16:00"}
→   ]
→ }
```

Query parameters:
| Param | Default | Description |
|-------|---------|-------------|
| `q` | `""` | Search pattern (case-insensitive substring match) |
| `max` | `50` | Maximum results to return |
| `hidden` | `false` | Include hidden files (dotfiles) |

---

## Configuration File

Located at `~/.config/blaze/serve.toml`:

```toml
port = 8080
host = "127.0.0.1"
dir = "/var/www"
cors = true
log = false
```

---

## CLI Flags Reference

| Flag | Long | Description |
|------|------|-------------|
| `-p` | `--port PORT` | Port (default: 8080) |
| `-H` | `--host HOST` | Host (default: 127.0.0.1) |
| `-d` | `--dir DIR` | Root directory (default: `.`) |
| | `--no-listing` | Disable directory listing |
| | `--no-symlinks` | Don't follow symlinks |
| | `--cors` | Enable CORS headers |
| `-l` | `--log` | Enable request logging |
| `-a` | `--auth CREDENTIALS` | Basic auth (username:password) |
| `-o` | `--open` | Open browser on start |
| | `--config-file` | Print config file path |
| | `--config-dir` | Print config directory |

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `serve/cli.rs` | CLI argument parsing (`ServeArgs`) |
| `serve/config.rs` | Config file loading and merging |
| `serve/run.rs` | HTTP server, routing, static serving, search API, auth |
| `serve/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| `tiny_http` | HTTP server |
| `mime_guess` | MIME type detection |
| `serde_json` | Search API JSON responses |
