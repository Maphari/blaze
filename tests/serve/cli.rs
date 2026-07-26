use blazetools::serve::cli::ServeArgs;
use clap::Parser;

#[test]
fn test_serve_defaults() {
    let args = ServeArgs::try_parse_from(["serve"]).expect("should parse");
    assert_eq!(args.port, 8080);
    assert_eq!(args.host, "127.0.0.1");
    assert_eq!(args.dir, ".");
    assert!(!args.no_listing);
    assert!(!args.no_symlinks);
    assert!(!args.cors);
    assert!(!args.log);
    assert!(args.auth.is_none());
    assert!(!args.open);
}

#[test]
fn test_serve_custom_port() {
    let args = ServeArgs::try_parse_from(["serve", "-p", "3000"]).expect("should parse");
    assert_eq!(args.port, 3000);
}

#[test]
fn test_serve_custom_host() {
    let args = ServeArgs::try_parse_from(["serve", "-H", "0.0.0.0"]).expect("should parse");
    assert_eq!(args.host, "0.0.0.0");
}

#[test]
fn test_serve_custom_dir() {
    let args = ServeArgs::try_parse_from(["serve", "-d", "/var/www"]).expect("should parse");
    assert_eq!(args.dir, "/var/www");
}

#[test]
fn test_serve_no_listing() {
    let args = ServeArgs::try_parse_from(["serve", "--no-listing"]).expect("should parse");
    assert!(args.no_listing);
}

#[test]
fn test_serve_cors() {
    let args = ServeArgs::try_parse_from(["serve", "--cors"]).expect("should parse");
    assert!(args.cors);
}

#[test]
fn test_serve_log() {
    let args = ServeArgs::try_parse_from(["serve", "-l"]).expect("should parse");
    assert!(args.log);
}

#[test]
fn test_serve_auth() {
    let args = ServeArgs::try_parse_from(["serve", "-a", "admin:secret"]).expect("should parse");
    assert_eq!(args.auth, Some("admin:secret".to_string()));
}

#[test]
fn test_serve_open() {
    let args = ServeArgs::try_parse_from(["serve", "-o"]).expect("should parse");
    assert!(args.open);
}

#[test]
fn test_serve_long_flags() {
    let args = ServeArgs::try_parse_from([
        "serve",
        "--port",
        "9000",
        "--host",
        "0.0.0.0",
        "--dir",
        "/tmp",
        "--no-listing",
        "--no-symlinks",
        "--cors",
        "--log",
        "--auth",
        "user:pass",
        "--open",
    ])
    .expect("should parse");
    assert_eq!(args.port, 9000);
    assert_eq!(args.host, "0.0.0.0");
    assert_eq!(args.dir, "/tmp");
    assert!(args.no_listing);
    assert!(args.no_symlinks);
    assert!(args.cors);
    assert!(args.log);
    assert_eq!(args.auth, Some("user:pass".to_string()));
    assert!(args.open);
}
