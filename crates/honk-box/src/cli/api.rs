//! `honk-box api` local eBPF and Tailscale commands
//! and `honk-box tools` network diagnostics (`connect`, `dns`).

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, ToSocketAddrs, UdpSocket};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};

pub fn run_api(args: &[String]) -> Result<()> {
    let Some(cmd) = args.first().map(String::as_str) else {
        print_api_usage();
        return Ok(());
    };
    match cmd {
        "ebpf" => {
            #[cfg(all(unix, feature = "ebpf"))]
            {
                let sub = &args[1..];
                if sub.is_empty() || (sub.len() == 1 && sub[0] == "--deep") {
                    let deep = sub.first().is_some_and(|s| s == "--deep");
                    let info = serde_json::json!({
                        "deep": deep,
                        "pin_root_exists": std::path::Path::new("/sys/fs/bpf").exists(),
                        "netns_daens_exists": std::path::Path::new("/var/run/netns/daens").exists(),
                        "veth_dae0_exists": std::path::Path::new("/sys/class/net/dae0").exists(),
                    });
                    println!("{}", serde_json::to_string_pretty(&info)?);
                    Ok(())
                } else {
                    super::tool::run_ebpf(sub)
                }
            }
            #[cfg(not(all(unix, feature = "ebpf")))]
            {
                bail!("api ebpf requires honk-box built with --features ebpf on Unix")
            }
        }
        "tailscale" => {
            #[cfg(all(unix, feature = "ebpf"))]
            {
                super::tool::run_tailscale(&args[1..])
            }
            #[cfg(not(all(unix, feature = "ebpf")))]
            {
                bail!("api tailscale requires honk-box built with --features ebpf on Unix")
            }
        }
        "-h" | "--help" | "help" => {
            print_api_usage();
            Ok(())
        }
        other => bail!("unknown api subcommand '{other}'"),
    }
}

pub fn run_tools(args: &[String]) -> Result<()> {
    let Some(cmd) = args.first().map(String::as_str) else {
        println!(
            "Usage:\n  honk-box tools connect <host:port>\n  honk-box tools dns <domain>\n  honk-box tools fetch <http://url>\n  honk-box tools stun [host:port]"
        );
        return Ok(());
    };
    match cmd {
        "fetch" => {
            let url = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("usage: honk-box tools fetch <http://url>"))?;
            let stripped = url
                .strip_prefix("http://")
                .ok_or_else(|| anyhow::anyhow!("tools fetch supports plain http:// URLs"))?;
            let (host_port, path) = match stripped.split_once('/') {
                Some((h, p)) => (h, format!("/{p}")),
                None => (stripped, "/".to_owned()),
            };
            let target = if host_port.contains(':') {
                host_port.to_owned()
            } else {
                format!("{host_port}:80")
            };
            let start = Instant::now();
            let body = http_get(&target, &path)?;
            println!(
                "Fetched {url} ({} bytes) in {:.2} ms",
                body.len(),
                start.elapsed().as_secs_f64() * 1000.0
            );
            Ok(())
        }
        "stun" => {
            let server = args
                .get(1)
                .map(String::as_str)
                .unwrap_or("stun.l.google.com:19302");
            let addr = server
                .to_socket_addrs()
                .with_context(|| format!("resolve STUN server {server}"))?
                .next()
                .ok_or_else(|| anyhow::anyhow!("no address for STUN server {server}"))?;
            let bind_addr: SocketAddr = match addr {
                SocketAddr::V4(_) => SocketAddr::new(IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0),
                SocketAddr::V6(_) => SocketAddr::new(IpAddr::V6(Ipv6Addr::UNSPECIFIED), 0),
            };
            let sock = UdpSocket::bind(bind_addr)?;
            sock.set_read_timeout(Some(Duration::from_secs(5)))?;
            // RFC 5389 Binding Request (20 bytes): type 0x0001, len 0, magic cookie 0x2112A442, 12-byte txn ID.
            let mut req = [0u8; 20];
            req[0] = 0x00;
            req[1] = 0x01;
            req[4..8].copy_from_slice(&0x2112_A442u32.to_be_bytes());
            req[8..20].copy_from_slice(b"honk-boxstun");
            let start = Instant::now();
            sock.send_to(&req, addr)?;
            let mut resp = [0u8; 512];
            let n = sock.recv(&mut resp).context("STUN response timed out")?;
            let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;
            let mapped = parse_stun_xor_mapped(&resp[..n])
                .ok_or_else(|| anyhow::anyhow!("STUN response missing XOR-MAPPED-ADDRESS"))?;
            println!("STUN {server}: mapped={mapped} rtt={rtt_ms:.2} ms");
            Ok(())
        }
        "connect" => {
            let target = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("usage: honk-box tools connect <host:port>"))?;
            let addr = target
                .to_socket_addrs()
                .with_context(|| format!("resolve {target}"))?
                .next()
                .ok_or_else(|| anyhow::anyhow!("no address resolved for {target}"))?;
            let start = Instant::now();
            let _stream = TcpStream::connect_timeout(&addr, Duration::from_secs(10))
                .with_context(|| format!("connect {addr}"))?;
            println!(
                "Connected to {target} ({addr}) in {:.2} ms",
                start.elapsed().as_secs_f64() * 1000.0
            );
            Ok(())
        }
        "dns" => {
            let domain = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("usage: honk-box tools dns <domain>"))?;
            let start = Instant::now();
            let addrs: Vec<_> = (domain.as_str(), 0)
                .to_socket_addrs()
                .with_context(|| format!("resolve {domain}"))?
                .map(|s| s.ip())
                .collect();
            for ip in &addrs {
                println!("{ip}");
            }
            println!(
                "Resolved {} record(s) in {:.2} ms",
                addrs.len(),
                start.elapsed().as_secs_f64() * 1000.0
            );
            Ok(())
        }
        other => bail!("unknown tools subcommand '{other}' (expected connect, dns, fetch, stun)"),
    }
}

fn parse_stun_xor_mapped(pkt: &[u8]) -> Option<SocketAddr> {
    if pkt.len() < 20 {
        return None;
    }
    let cookie = 0x2112_A442u32;
    let mut off = 20;
    while off + 4 <= pkt.len() {
        let attr_type = u16::from_be_bytes([pkt[off], pkt[off + 1]]);
        let attr_len = u16::from_be_bytes([pkt[off + 2], pkt[off + 3]]) as usize;
        off += 4;
        if off + attr_len > pkt.len() {
            break;
        }
        // XOR-MAPPED-ADDRESS (0x0020) or MAPPED-ADDRESS (0x0001)
        if attr_type == 0x0020 && attr_len >= 8 {
            let family = pkt[off + 1];
            let xport = u16::from_be_bytes([pkt[off + 2], pkt[off + 3]]) ^ (cookie >> 16) as u16;
            if family == 0x01 {
                let xip =
                    u32::from_be_bytes([pkt[off + 4], pkt[off + 5], pkt[off + 6], pkt[off + 7]])
                        ^ cookie;
                return Some(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(xip)), xport));
            } else if family == 0x02 && attr_len >= 20 {
                let mut ip = [0u8; 16];
                ip.copy_from_slice(&pkt[off + 4..off + 20]);
                let mut mask = [0u8; 16];
                mask[0..4].copy_from_slice(&cookie.to_be_bytes());
                mask[4..16].copy_from_slice(&pkt[8..20]);
                for (b, m) in ip.iter_mut().zip(mask.iter()) {
                    *b ^= *m;
                }
                return Some(SocketAddr::new(IpAddr::V6(Ipv6Addr::from(ip)), xport));
            }
        }
        off += (attr_len + 3) & !3;
    }
    None
}

fn print_api_usage() {
    println!(
        "Usage: honk-box api <command>\nCommands:\n  ebpf [--deep | diagnose | <map-cmd>]\n  tailscale <status|set-exit-node|reauth>"
    );
}

fn http_get(host_port: &str, path: &str) -> Result<String> {
    let addr = host_port
        .to_socket_addrs()
        .with_context(|| format!("resolve '{host_port}'"))?
        .next()
        .ok_or_else(|| anyhow::anyhow!("cannot resolve '{host_port}'"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(5))
        .with_context(|| format!("connect {addr}"))?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;

    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
    )?;
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw)?;
    let text = String::from_utf8_lossy(&raw);
    let (head, resp_body) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| anyhow::anyhow!("malformed HTTP response from {host_port}"))?;
    let status_line = head.lines().next().unwrap_or("");
    let status_code: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    if !(200..300).contains(&status_code) {
        bail!("GET {path} returned HTTP {status_code}: {resp_body}");
    }
    if head
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        Ok(decode_chunked(resp_body))
    } else {
        Ok(resp_body.to_owned())
    }
}

fn decode_chunked(mut input: &str) -> String {
    let mut out = String::new();
    while let Some((size_hex, rest)) = input.split_once("\r\n") {
        let Ok(size) = usize::from_str_radix(size_hex.trim(), 16) else {
            break;
        };
        if size == 0 || rest.len() < size {
            break;
        }
        out.push_str(&rest[..size]);
        input = rest[size..].strip_prefix("\r\n").unwrap_or(&rest[size..]);
    }
    out
}
