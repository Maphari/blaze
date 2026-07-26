# blaze net — Network Diagnostic Tools

> **A collection of network diagnostic tools with port scanning, DNS lookup, and HTTP ping capabilities.**

blaze net provides three subcommands for network diagnostics — port scanning, DNS resolution, and HTTP ping — all in a single unified interface.

---

## Overview

```bash
blaze net scan <host>                     # Port scan a host
blaze net dns <domain>                    # DNS lookup
blaze net ping <url>                      # HTTP ping
blaze net scan localhost -p 1-1024        # Scan common ports
blaze net dns example.com -t mx           # MX record lookup
blaze net ping https://example.com -n 10  # 10 pings
```

---

## Commands

### scan — Port Scanner

Scans a host for open TCP ports with configurable port ranges, timeouts, and concurrency.

```bash
blaze net scan example.com                # Default port range
blaze net scan 192.168.1.1 -p 80,443     # Specific ports
blaze net scan localhost -p 1-1024        # Port range
blaze net scan example.com -p 80,443,8080-8090  # Mixed
blaze net scan example.com -t 500         # 500ms timeout
blaze net scan example.com -T 100         # 100 concurrent threads
```

**Port Range Syntax:**

| Format | Example | Description |
|--------|---------|-------------|
| Single | `80` | A single port |
| Range | `1-1024` | Inclusive range |
| List | `80,443,8080` | Comma-separated list |
| Mixed | `80,443,8000-9000` | Combination |

**Output:**
```
Scanning example.com for 1024 ports...
  Port 22: OPEN
  Port 80: OPEN
  Port 443: OPEN

Scan complete: 3/1024 ports open
```

### dns — DNS Lookup

Performs DNS resolution for a given hostname.

```bash
blaze net dns example.com                 # Standard A record lookup
blaze net dns example.com -t aaaa         # IPv6 lookup
blaze net dns example.com -t mx           # MX records
blaze net dns example.com -t txt          # TXT records
blaze net dns example.com -t cname        # CNAME lookup
blaze net dns example.com -s 8.8.8.8      # Custom DNS server
```

**Output:**
```
DNS lookup for: example.com
  93.184.216.34
  2606:2800:220:1:248:1893:25c8:1946
Reverse: example.com
```

### ping — HTTP Ping

Pings a URL by establishing a TCP connection and measuring response time.

```bash
blaze net ping https://example.com        # Basic ping
blaze net ping example.com -n 10          # 10 pings
blaze net ping example.com -i 500         # 500ms between pings
```

**Output:**
```
Pinging: https://example.com
  Status: HTTP/1.1 200 OK
  Connected: 42.31ms
  Total:    87.45ms
```

---

## CLI Flags Reference

### scan

| Flag | Long | Description |
|------|------|-------------|
| `HOST` | | Hostname or IP to scan |
| `-p` | `--port PORTS` | Port(s): `80`, `1-1024`, `80,443,8080` |
| `-t` | `--timeout MS` | Connection timeout in ms (default: 1000) |
| `-T` | `--threads NUM` | Concurrent threads (default: 50) |

### dns

| Flag | Long | Description |
|------|------|-------------|
| `DOMAIN` | | Domain name to look up |
| `-t` | `--type TYPE` | Record type: `a`, `aaaa`, `mx`, `txt`, `cname` |
| `-s` | `--server SERVER` | Custom DNS server |

### ping

| Flag | Long | Description |
|------|------|-------------|
| `URL` | | URL to ping |
| `-n` | `--count NUM` | Number of pings (default: 4) |
| `-i` | `--interval MS` | Interval in ms (default: 1000) |

---

## Examples

```bash
# Scan a local server
blaze net scan 192.168.1.100 -p 1-1000

# Check if web server is running
blaze net scan example.com -p 80,443

# DNS troubleshooting
blaze net dns myapp.internal.local

# Email server lookup
blaze net dns example.com -t mx

# Test website latency
blaze net ping https://myapp.com -n 5

# Quick health check
blaze net ping https://api.example.com/health
```

---

## Module Architecture

| Module | Responsibility |
|--------|---------------|
| `net/cli.rs` | CLI argument parsing (`NetArgs`, `NetCommands` enum) |
| `net/run.rs` | Port scanning, DNS lookup, HTTP ping |
| `net/mod.rs` | Module root and re-exports |

## Dependencies

| Crate | Purpose |
|-------|---------|
| (none) | Pure std — uses `std::net::TcpStream`, `ToSocketAddrs`, `std::time` |
