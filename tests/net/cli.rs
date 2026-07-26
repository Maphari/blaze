use blazetools::net::cli::NetArgs;
use clap::Parser;

#[test]
fn test_net_scan() {
    let args = NetArgs::try_parse_from(["net", "scan", "localhost"]).expect("should parse");
    let cmd = args.command.unwrap();
    match cmd {
        blazetools::net::cli::NetCommands::Scan {
            host,
            ports,
            timeout,
        } => {
            assert_eq!(host, "localhost");
            assert_eq!(ports, "1-1024");
            assert_eq!(timeout, 1000);
        }
        _ => panic!("Expected Scan command"),
    }
}

#[test]
fn test_net_scan_custom_ports() {
    let args = NetArgs::try_parse_from(["net", "scan", "localhost", "-p", "80,443,8080"])
        .expect("should parse");
    let cmd = args.command.unwrap();
    match cmd {
        blazetools::net::cli::NetCommands::Scan { host, ports, .. } => {
            assert_eq!(host, "localhost");
            assert_eq!(ports, "80,443,8080");
        }
        _ => panic!("Expected Scan command"),
    }
}

#[test]
fn test_net_dns() {
    let args = NetArgs::try_parse_from(["net", "dns", "example.com"]).expect("should parse");
    let cmd = args.command.unwrap();
    match cmd {
        blazetools::net::cli::NetCommands::Dns { hostname, server } => {
            assert_eq!(hostname, "example.com");
            assert!(server.is_none());
        }
        _ => panic!("Expected Dns command"),
    }
}

#[test]
fn test_net_ping() {
    let args =
        NetArgs::try_parse_from(["net", "ping", "https://example.com"]).expect("should parse");
    let cmd = args.command.unwrap();
    match cmd {
        blazetools::net::cli::NetCommands::Ping { url, .. } => {
            assert_eq!(url, "https://example.com");
        }
        _ => panic!("Expected Ping command"),
    }
}
