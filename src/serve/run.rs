//! Core HTTP server logic for `blaze serve`.
//!
//! Serves static files with directory listing, MIME types, CORS, logging,
//! and an optional search API endpoint.

use anyhow::Result;
use clap::Parser;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tiny_http::{Header, Method, Response, Server};

use crate::serve::cli::ServeArgs;
use crate::serve::config::{load_config_file, merge_config, ServeConfig};

// ─── Public API ──────────────────────────────────────────────────────────

/// Run `blaze serve` with arguments parsed from the environment.
pub fn run() -> Result<()> {
    let args = ServeArgs::parse();
    run_with_args(args)
}

/// Run `blaze serve` with already-parsed arguments.
pub fn run_with_args(args: ServeArgs) -> Result<()> {
    let config_file = load_config_file();

    // Handle meta commands
    if args.config_file {
        if let Some(path) = dirs::config_dir().map(|p| p.join("blaze").join("serve.toml")) {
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

    let config = merge_config(&args, &config_file);

    // Canonicalize the root directory
    let root = if config.dir.is_relative() {
        std::env::current_dir()?.join(&config.dir)
    } else {
        config.dir.clone()
    };
    let root = root.canonicalize()?;

    if !root.exists() {
        anyhow::bail!("Root directory does not exist: {}", root.display());
    }
    if !root.is_dir() {
        anyhow::bail!("Root is not a directory: {}", root.display());
    }

    let addr = format!("{}:{}", config.host, config.port);
    let server =
        Server::http(&addr).map_err(|e| anyhow::anyhow!("Failed to bind HTTP server: {}", e))?;

    println!("──────────────────────────────────────────────────────");
    println!("  blaze serve — HTTP file server");
    println!("  Serving:  {}", root.display());
    println!("  Listening: http://{}", addr);
    if config.auth.is_some() {
        println!("  Auth:     Basic authentication enabled");
    }
    if config.cors {
        println!("  CORS:     Enabled");
    }
    println!("──────────────────────────────────────────────────────");

    // Open browser if requested
    if config.open {
        let url = format!("http://{}", addr);
        #[cfg(target_os = "macos")]
        let _ = std::process::Command::new("open").arg(&url).spawn();
        #[cfg(target_os = "linux")]
        let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
        #[cfg(target_os = "windows")]
        let _ = std::process::Command::new("cmd")
            .args(["/c", "start", &url])
            .spawn();
    }

    let config = Arc::new(config);
    let root = Arc::new(root);

    for request in server.incoming_requests() {
        let config = Arc::clone(&config);
        let root = Arc::clone(&root);

        // Log request
        if config.log {
            eprintln!(
                "  {} {} {:?}",
                request.method(),
                request.url(),
                request.http_version()
            );
        }

        // Check authentication
        if let Some(ref expected_auth) = config.auth {
            let authorized = request
                .headers()
                .iter()
                .find(|h| h.field.to_string() == "Authorization")
                .and_then(|h| {
                    h.value
                        .to_string()
                        .strip_prefix("Basic ")
                        .map(|s| s.to_string())
                })
                .and_then(|encoded| simple_base64_decode(&encoded))
                .map(|decoded| decoded == *expected_auth)
                .unwrap_or(false);

            if !authorized {
                let resp = Response::from_string(render_error(401, "Unauthorized"))
                    .with_status_code(401)
                    .with_header(
                        "WWW-Authenticate: Basic realm=\"blaze serve\""
                            .parse::<Header>()
                            .unwrap(),
                    );
                let _ = request.respond(resp);
                continue;
            }
        }

        let url = request.url().to_string();
        let method = request.method().clone();

        match (method, url.as_str()) {
            // API: Health check
            (Method::Get, "/api/health") => {
                let json = r#"{"status":"ok","service":"blaze serve"}"#;
                let response = Response::from_string(json)
                    .with_header("Content-Type: application/json".parse::<Header>().unwrap());
                let response = add_cors(response, &config);
                let _ = request.respond(response);
            }

            // API: Search files using blaze's built-in search
            (Method::Get, url_str) if url_str.starts_with("/api/search") => {
                handle_search_api(request, url_str, &root, &config);
            }

            // Static file serving
            _ => {
                handle_static(request, &url, &root, &config);
            }
        }
    }

    Ok(())
}

// ─── Static file handler ────────────────────────────────────────────────

fn handle_static(request: tiny_http::Request, url: &str, root: &Path, config: &ServeConfig) {
    let sanitized = sanitize_path(url);
    let file_path = root.join(&sanitized);

    // Security: ensure the resolved path is within the root
    let canonical = match file_path.canonicalize() {
        Ok(p) => p,
        Err(_) => {
            let resp = Response::from_string(render_error(404, "Not Found")).with_status_code(404);
            let _ = request.respond(resp);
            return;
        }
    };

    if !canonical.starts_with(root) {
        let resp = Response::from_string(render_error(403, "Forbidden")).with_status_code(403);
        let _ = request.respond(resp);
        return;
    }

    // Handle directories
    if canonical.is_dir() {
        // Check for index files
        for index in &["index.html", "index.htm"] {
            let index_path = canonical.join(index);
            if index_path.exists() {
                serve_file(request, &index_path, config);
                return;
            }
        }

        // Directory listing
        if config.no_listing {
            let resp = Response::from_string(render_error(403, "Directory listing disabled"))
                .with_status_code(403);
            let _ = request.respond(resp);
            return;
        }

        let relative_path = sanitized.to_string_lossy();
        let relative_path = relative_path.strip_prefix('/').unwrap_or(&relative_path);
        let listing = render_directory_listing(&canonical, relative_path, root);
        let resp = Response::from_string(listing).with_header(
            "Content-Type: text/html; charset=utf-8"
                .parse::<Header>()
                .unwrap(),
        );
        let resp = add_cors(resp, config);
        let _ = request.respond(resp);
        return;
    }

    // Serve file
    serve_file(request, &canonical, config);
}

fn serve_file(request: tiny_http::Request, path: &Path, config: &ServeConfig) {
    let data = match fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            let (code, msg) = match e.kind() {
                std::io::ErrorKind::NotFound => (404, "File not found".to_string()),
                std::io::ErrorKind::PermissionDenied => {
                    (403, "Permission denied: cannot read file".to_string())
                }
                _ => (500, format!("Error reading file: {}", e)),
            };
            let resp = Response::from_string(render_error(code, &msg)).with_status_code(code);
            let _ = request.respond(resp);
            return;
        }
    };

    // Determine MIME type
    let mime_type = mime_guess::from_path(path)
        .first_or_octet_stream()
        .to_string();

    let size = data.len();
    let mut response = Response::from_data(data)
        .with_header(
            format!("Content-Type: {}", mime_type)
                .parse::<Header>()
                .unwrap(),
        )
        .with_header(
            format!("Content-Length: {}", size)
                .parse::<Header>()
                .unwrap(),
        );

    // Add caching headers for static files
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let is_cacheable = matches!(
        ext,
        "css" | "js" | "png" | "jpg" | "jpeg" | "gif" | "ico" | "svg" | "woff" | "woff2" | "ttf"
    );
    if is_cacheable {
        response = response.with_header(
            "Cache-Control: public, max-age=3600"
                .parse::<Header>()
                .unwrap(),
        );
    }

    response = add_cors(response, config);
    let _ = request.respond(response);
}

// ─── Directory listing ──────────────────────────────────────────────────

fn render_directory_listing(dir: &Path, relative_path: &str, _root: &Path) -> String {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return render_error(500, "Cannot read directory"),
    };

    let mut files: Vec<DirEntry> = Vec::new();
    let mut dirs: Vec<DirEntry> = Vec::new();

    for entry in entries {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };

        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') {
            continue;
        }

        let path = entry.path();
        let is_dir = path.is_dir();
        let size = if is_dir {
            0
        } else {
            fs::metadata(&path).map(|m| m.len()).unwrap_or(0)
        };
        let modified = fs::metadata(&path)
            .and_then(|m| m.modified())
            .ok()
            .map(|t| {
                let secs = t
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_secs();
                format_timestamp(secs)
            })
            .unwrap_or_else(|| "".to_string());

        let item = DirEntry {
            name,
            size,
            modified,
        };

        if is_dir {
            dirs.push(item);
        } else {
            files.push(item);
        }
    }

    dirs.sort_by(|a, b| a.name.cmp(&b.name));
    files.sort_by(|a, b| a.name.cmp(&b.name));

    let parent_link = if relative_path.is_empty() || relative_path == "." {
        String::new()
    } else {
        let parent = Path::new(relative_path).parent().unwrap_or(Path::new(""));
        let parent_str = parent.to_string_lossy();
        format!(
            "<tr><td colspan=\"4\"><a href=\"/{}/\">↑ Parent directory</a></td></tr>",
            if parent_str.is_empty() {
                ""
            } else {
                &parent_str
            }
        )
    };

    let breadcrumb = build_breadcrumbs(relative_path);

    let rows: String = dirs
        .iter()
        .map(|d| {
            let href = if relative_path.is_empty() {
                format!("/{}/", d.name)
            } else {
                format!("/{}/{}/", relative_path, d.name)
            };
            format!(
                "<tr><td class=\"icon-dir\">📁</td><td><a href=\"{}\">{}/</a></td><td class=\"size\">-</td><td>{}</td></tr>",
                href, d.name, d.modified
            )
        })
        .chain(files.iter().map(|f| {
            let href = if relative_path.is_empty() {
                format!("/{}", f.name)
            } else {
                format!("/{}/{}", relative_path, f.name)
            };
            format!(
                "<tr><td class=\"icon-file\">📄</td><td><a href=\"{}\">{}</a></td><td class=\"size\">{}</td><td>{}</td></tr>",
                href,
                f.name,
                format_size(f.size),
                f.modified
            )
        }))
        .collect();

    let page_title = if relative_path.is_empty() {
        "Index of /".to_string()
    } else {
        format!("Index of /{}", relative_path)
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>{page_title} — blaze serve</title>
<style>
  * {{ margin: 0; padding: 0; box-sizing: border-box; }}
  body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; background: #0d1117; color: #c9d1d9; padding: 20px; }}
  h1 {{ font-size: 1.1em; font-weight: 600; margin-bottom: 16px; color: #58a6ff; }}
  .breadcrumb {{ font-size: 0.9em; margin-bottom: 12px; color: #8b949e; }}
  .breadcrumb a {{ color: #58a6ff; text-decoration: none; }}
  .breadcrumb a:hover {{ text-decoration: underline; }}
  table {{ width: 100%; border-collapse: collapse; font-size: 0.85em; }}
  th {{ text-align: left; padding: 8px 12px; border-bottom: 2px solid #30363d; color: #8b949e; font-weight: 600; }}
  td {{ padding: 6px 12px; border-bottom: 1px solid #21262d; }}
  tr:hover td {{ background: #161b22; }}
  .icon-dir, .icon-file {{ width: 24px; text-align: center; }}
  a {{ color: #58a6ff; text-decoration: none; }}
  a:hover {{ text-decoration: underline; }}
  .size {{ color: #8b949e; font-variant-numeric: tabular-nums; }}
  .footer {{ margin-top: 24px; font-size: 0.8em; color: #484f58; text-align: center; }}
  .footer a {{ color: #484f58; }}
</style>
</head>
<body>
<h1>{page_title}</h1>
<div class="breadcrumb">{breadcrumb}</div>
<table>
<thead><tr><th></th><th>Name</th><th>Size</th><th>Modified</th></tr></thead>
<tbody>
{parent_link}
{rows}
</tbody>
</table>
<div class="footer"><a href="https://github.com/maphari/blaze">blaze serve</a></div>
</body>
</html>"#,
    )
}

#[derive(Debug)]
struct DirEntry {
    name: String,
    size: u64,
    modified: String,
}

// ─── Search API ─────────────────────────────────────────────────────────

fn handle_search_api(
    request: tiny_http::Request,
    url_str: &str,
    root: &Path,
    config: &ServeConfig,
) {
    let query = url_str.split('?').nth(1).unwrap_or("");
    let params: std::collections::HashMap<String, String> = query
        .split('&')
        .filter_map(|pair| {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next()?.to_string();
            let value = parts.next().unwrap_or("").to_string();
            let value = simple_url_decode(&value);
            Some((key, value))
        })
        .collect();

    let query_pattern = params.get("q").map(|s| s.as_str()).unwrap_or("");
    let max_results: usize = params.get("max").and_then(|s| s.parse().ok()).unwrap_or(50);
    let include_hidden = params.get("hidden").map(|s| s == "true").unwrap_or(false);

    let results = search_files(root, query_pattern, max_results, include_hidden);

    let json = serde_json::json!({
        "query": query_pattern,
        "total": results.len(),
        "results": results,
    });

    let body = serde_json::to_string_pretty(&json).unwrap_or_else(|_| "{}".to_string());
    let response = Response::from_string(body)
        .with_header("Content-Type: application/json".parse::<Header>().unwrap());
    let response = add_cors(response, config);
    let _ = request.respond(response);
}

fn search_files(
    root: &Path,
    pattern: &str,
    max_results: usize,
    include_hidden: bool,
) -> Vec<serde_json::Value> {
    if pattern.is_empty() {
        return vec![];
    }

    let pattern_lower = pattern.to_lowercase();
    let mut results = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(root.to_path_buf(), 0)];

    while let Some((dir, depth)) = stack.pop() {
        if results.len() >= max_results {
            break;
        }
        if depth > 10 {
            continue;
        }

        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };

        for entry in entries.filter_map(Result::ok) {
            if results.len() >= max_results {
                break;
            }

            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if !include_hidden && name.starts_with('.') {
                continue;
            }

            if path.is_dir() {
                stack.push((path.clone(), depth + 1));
            }

            if name.to_lowercase().contains(&pattern_lower) {
                let full_path = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .to_string();
                let meta = fs::metadata(&path).ok();
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let is_dir = path.is_dir();
                let modified = meta
                    .and_then(|m| m.modified().ok())
                    .map(|t| {
                        let secs = t
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap_or_default()
                            .as_secs();
                        format_timestamp(secs)
                    })
                    .unwrap_or_default();

                results.push(serde_json::json!({
                    "name": name,
                    "path": full_path,
                    "size": size,
                    "is_dir": is_dir,
                    "modified": modified,
                }));
            }
        }
    }

    results
}

// ─── Helpers ────────────────────────────────────────────────────────────

fn add_cors<R: std::io::Read>(mut response: Response<R>, config: &ServeConfig) -> Response<R> {
    if config.cors {
        response =
            response.with_header("Access-Control-Allow-Origin: *".parse::<Header>().unwrap());
        response = response.with_header(
            "Access-Control-Allow-Methods: GET, OPTIONS"
                .parse::<Header>()
                .unwrap(),
        );
    }
    response
}

/// Sanitize a URL path to prevent directory traversal.
fn sanitize_path(url: &str) -> PathBuf {
    let url = url.split('?').next().unwrap_or("");
    let url = url.split('#').next().unwrap_or("");
    let mut clean = PathBuf::new();

    for component in url.split('/') {
        match component {
            "" | "." => continue,
            ".." => { /* skip parent traversal */ }
            _ => clean.push(component),
        }
    }

    clean
}

/// Build an HTML breadcrumb trail from a path.
fn build_breadcrumbs(relative_path: &str) -> String {
    let parts: Vec<&str> = relative_path.split('/').filter(|p| !p.is_empty()).collect();
    let mut crumbs = String::from("<a href=\"/\">~</a>");
    let mut accum = String::new();

    for part in &parts {
        accum.push('/');
        accum.push_str(part);
        crumbs.push_str(&format!(" / <a href=\"{}/\">{}</a>", accum, part));
    }

    crumbs
}

/// Format a Unix timestamp to a human-readable date string.
fn format_timestamp(secs: u64) -> String {
    use chrono::DateTime;
    DateTime::from_timestamp(secs as i64, 0)
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Format bytes to human-readable string.
fn format_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < UNITS.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[idx])
    } else {
        format!("{:.1} {}", size, UNITS[idx])
    }
}

/// Simple Base64 decoder (RFC 4648) for basic auth.
fn simple_base64_decode(input: &str) -> Option<String> {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let clean: Vec<u8> = input
        .bytes()
        .filter(|&b| b != b'\n' && b != b'\r' && b != b' ')
        .collect();

    if clean.is_empty() {
        return None;
    }

    // Count padding
    let padding = clean.iter().filter(|&&b| b == b'=').count();
    let data_len = clean.len() - padding;

    let mut decoded = Vec::with_capacity(data_len * 3 / 4);
    let mut buf = [0u8; 4];

    for (i, &byte) in clean.iter().enumerate() {
        if byte == b'=' {
            break;
        }
        let idx = CHARS.iter().position(|&c| c == byte)?;
        buf[i % 4] = idx as u8;

        if i % 4 == 3 {
            decoded.push((buf[0] << 2) | (buf[1] >> 4));
            decoded.push((buf[1] << 4) | (buf[2] >> 2));
            decoded.push((buf[2] << 6) | buf[3]);
        }
    }

    // Handle remaining bytes
    let rem = data_len % 4;
    if rem == 2 {
        decoded.push((buf[0] << 2) | (buf[1] >> 4));
    } else if rem == 3 {
        decoded.push((buf[0] << 2) | (buf[1] >> 4));
        decoded.push((buf[1] << 4) | (buf[2] >> 2));
    }

    String::from_utf8(decoded).ok()
}

/// Simple URL percent-decoding.
fn simple_url_decode(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hi = from_hex(bytes[i + 1]).unwrap_or(0);
            let lo = from_hex(bytes[i + 2]).unwrap_or(0);
            result.push((hi << 4 | lo) as char);
            i += 3;
        } else if bytes[i] == b'+' {
            result.push(' ');
            i += 1;
        } else {
            result.push(bytes[i] as char);
            i += 1;
        }
    }

    result
}

fn from_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Render an HTML error page.
fn render_error(code: u16, message: &str) -> String {
    let title = match code {
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Error",
    };

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<title>{code} {title} — blaze serve</title>
<style>
  * {{ margin: 0; padding: 0; box-sizing: border-box; }}
  body {{ font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif; background: #0d1117; color: #c9d1d9; display: flex; align-items: center; justify-content: center; height: 100vh; }}
  .error {{ text-align: center; }}
  .error h1 {{ font-size: 4em; color: #f85149; margin-bottom: 8px; }}
  .error p {{ font-size: 1.1em; color: #8b949e; }}
  .error a {{ color: #58a6ff; text-decoration: none; }}
</style>
</head>
<body>
<div class="error">
<h1>{code}</h1>
<p>{message}</p>
<p style="margin-top: 16px;"><a href="/">← Back to home</a></p>
</div>
</body>
</html>"#,
        code = code,
        title = title,
        message = message
    )
}
