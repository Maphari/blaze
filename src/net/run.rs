use anyhow::Result;
use clap::Parser;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use crate::net::cli::{NetArgs, NetCommands};

pub fn run() -> Result<()> {
    let args = NetArgs::parse();
    run_with_args(args)
}

pub fn run_with_args(args: NetArgs) -> Result<()> {
    match args.command {
        Some(NetCommands::Scan {
            host,
            ports,
            timeout,
        }) => scan_ports(&host, &ports, timeout),
        Some(NetCommands::Dns { hostname, server }) => dns_lookup(&hostname, server.as_deref()),
        Some(NetCommands::Ping { url, timeout }) => http_ping(&url, timeout),
        None => {
            anyhow::bail!("Usage: blaze net <scan|dns|ping> ...\n  blaze net scan <host>    # Port scan\n  blaze net dns <hostname> # DNS lookup\n  blaze net ping <url>     # HTTP ping");
        }
    }
}

fn scan_ports(host: &str, ports: &str, timeout_ms: u64) -> Result<()> {
    let port_list = parse_port_range(ports);
    let timeout = Duration::from_millis(timeout_ms);
    let mut open_ports: Vec<u16> = Vec::new();

    println!("Scanning {} for {} ports...", host, port_list.len());

    for &port in &port_list {
        let addr = format!("{}:{}", host, port);
        let connected = try_connect(&addr, timeout);
        if connected {
            println!("  Port {}: OPEN", port);
            open_ports.push(port);
        }
    }

    println!(
        "\nScan complete: {}/{} ports open",
        open_ports.len(),
        port_list.len()
    );
    Ok(())
}

fn try_connect(addr: &str, timeout: Duration) -> bool {
    match addr.to_socket_addrs() {
        Ok(mut addrs) => {
            if let Some(sock_addr) = addrs.next() {
                TcpStream::connect_timeout(&sock_addr, timeout).is_ok()
            } else {
                false
            }
        }
        Err(_) => false,
    }
}

fn parse_port_range(input: &str) -> Vec<u16> {
    let mut ports = Vec::new();
    for part in input.split(',') {
        let part = part.trim();
        if let Some((start, end)) = part.split_once('-') {
            let start: u16 = start.trim().parse().unwrap_or(1);
            let end: u16 = end.trim().parse().unwrap_or(1024);
            for p in start..=end {
                ports.push(p);
            }
        } else if let Ok(p) = part.parse::<u16>() {
            ports.push(p);
        }
    }
    ports
}

fn dns_lookup(hostname: &str, _server: Option<&str>) -> Result<()> {
    println!("DNS lookup for: {}", hostname);

    match (hostname, 0u16).to_socket_addrs() {
        Ok(addrs) => {
            let mut found = false;
            for addr in addrs {
                println!("  {}", addr.ip());
                found = true;
            }
            if !found {
                println!("  No addresses found");
            }
        }
        Err(e) => {
            println!("  Failed: {}", e);
        }
    }

    // Reverse DNS
    if let Ok(ip) = hostname.parse::<std::net::IpAddr>() {
        if let Ok(addrs) = dns_lookup_reverse(ip) {
            println!("Reverse: {}", addrs);
        }
    }

    Ok(())
}

fn dns_lookup_reverse(ip: std::net::IpAddr) -> std::io::Result<String> {
    // Simple reverse DNS via /etc/hosts or system resolver
    let addrs = (ip, 0).to_socket_addrs()?;
    if let Some(addr) = addrs.into_iter().next() {
        return Ok(addr.to_string());
    }
    Ok(ip.to_string())
}

fn http_ping(url: &str, timeout_secs: u64) -> Result<()> {
    let timeout = Duration::from_secs(timeout_secs);
    println!("Pinging: {}", url);

    let url_str = url.to_string();
    let https = url_str.starts_with("https://");
    let host_path = url_str
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    let (host, _path) = host_path.split_once('/').unwrap_or((host_path, ""));

    let port = if https { 443 } else { 80 };
    let addr = format!("{}:{}", host, port);

    let start = std::time::Instant::now();
    let stream = match addr.to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(sock_addr) => TcpStream::connect_timeout(&sock_addr, timeout),
            None => {
                println!("  Could not resolve: {}", host);
                return Ok(());
            }
        },
        Err(e) => {
            println!("  DNS resolution failed for {}: {}", host, e);
            return Ok(());
        }
    };

    match stream {
        Ok(mut stream) => {
            let connect_time = start.elapsed();
            let request = format!(
                "HEAD / HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n",
                host
            );
            let _ = stream.write_all(request.as_bytes());

            let mut response = String::new();
            let _ = stream.read_to_string(&mut response);
            let total_time = start.elapsed();
            let status = response.lines().next().unwrap_or("unknown");

            println!("  Status: {}", status);
            println!("  Connected: {:.2}ms", connect_time.as_secs_f64() * 1000.0);
            println!("  Total:    {:.2}ms", total_time.as_secs_f64() * 1000.0);
        }
        Err(e) => {
            println!("  Failed: {} ({:.2}s)", e, start.elapsed().as_secs_f64());
        }
    }

    Ok(())
}
