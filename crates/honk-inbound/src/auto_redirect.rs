//! Cross-platform `tun.auto_redirect` firewall rules (Linux `nftables`, Android `iptables`).
//!
//! TCP traffic matched by the TUN routing scope is redirected straight to the
//! local `SO_ORIGINAL_DST` listener (`crate::redirect::spawn_ephemeral`) so it
//! bypasses L3 packet parsing in the TUN device while UDP keeps using TUN.
//! Owned tables/chains are removed atomically on drop (fail-closed on setup error).

use honk_tun::TunOptions;

/// Linux `auto_redirect` fwmark (matches `sing-tun/redirect.go:15-17`).
#[cfg(target_os = "linux")]
const AUTO_REDIRECT_OUTPUT_MARK: u32 = 0x2024;
/// Android `auto_redirect` fwmark kept clear of `netd` lower bits (`sing-tun/redirect.go:18-20`).
#[cfg(target_os = "android")]
const AUTO_REDIRECT_OUTPUT_MARK: u32 = 0x200000;

#[cfg(target_os = "linux")]
const NFT_TABLE: &str = "honk_tun_redirect";
#[cfg(target_os = "android")]
const IPTABLES_CHAIN: &str = "HONK_REDIRECT";

#[cfg(any(target_os = "linux", target_os = "android", test))]
fn validate_iface_name(name: &str) -> anyhow::Result<&str> {
    let trimmed = name.trim();
    anyhow::ensure!(
        !trimmed.is_empty()
            && trimmed.len() <= 15
            && trimmed
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')),
        "invalid interface name '{name}' for tun.auto_redirect"
    );
    Ok(trimmed)
}

#[cfg(any(target_os = "linux", target_os = "android", test))]
fn split_cidrs(prefixes: &[honk_tun::Prefix]) -> (Vec<String>, Vec<String>) {
    let mut v4 = Vec::new();
    let mut v6 = Vec::new();
    for prefix in prefixes {
        let formatted = format!("{}/{}", prefix.addr(), prefix.len());
        if prefix.is_ipv4() {
            v4.push(formatted);
        } else {
            v6.push(formatted);
        }
    }
    (v4, v6)
}

#[cfg(target_os = "linux")]
fn format_uid_set(ranges: &[honk_tun::IdRange]) -> String {
    ranges
        .iter()
        .map(|r| {
            if r.start == r.end {
                r.start.to_string()
            } else {
                format!("{}-{}", r.start, r.end)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(target_os = "linux")]
pub(crate) fn build_nft_script(
    tun_name: &str,
    options: &TunOptions,
    redirect_port: u16,
    dns_redirect_port: Option<u16>,
) -> anyhow::Result<String> {
    let tun = validate_iface_name(tun_name)?;
    let (excludes_v4, excludes_v6) = split_cidrs(&options.route_exclude_address);
    let (routes_v4, routes_v6) = split_cidrs(&options.route_address);
    // What a packet bridge forwards has been through the rules already.
    let [inside_v4, inside_v6] = honk_tun::bridge::INSIDE;
    let mut lines = vec![
        format!("delete table inet {NFT_TABLE}"),
        format!("add table inet {NFT_TABLE}"),
        format!(
            "add chain inet {NFT_TABLE} prerouting {{ type nat hook prerouting priority dstnat; policy accept; }}"
        ),
        format!("add rule inet {NFT_TABLE} prerouting iifname \"{tun}\" return"),
        format!("add rule inet {NFT_TABLE} prerouting iifname \"lo\" return"),
        format!("add rule inet {NFT_TABLE} prerouting ip saddr {inside_v4} return"),
        format!("add rule inet {NFT_TABLE} prerouting ip6 saddr {inside_v6} return"),
    ];
    for iface in &options.exclude_interface {
        let iface = validate_iface_name(iface)?;
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting iifname \"{iface}\" return"
        ));
    }
    if !excludes_v4.is_empty() {
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting ip daddr {{ {} }} return",
            excludes_v4.join(", ")
        ));
    }
    if !excludes_v6.is_empty() {
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting ip6 daddr {{ {} }} return",
            excludes_v6.join(", ")
        ));
    }
    if !routes_v4.is_empty() {
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting ip daddr != {{ {} }} return",
            routes_v4.join(", ")
        ));
    }
    if !routes_v6.is_empty() {
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting ip6 daddr != {{ {} }} return",
            routes_v6.join(", ")
        ));
    }
    if !options.exclude_uid.is_empty() {
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting meta skuid {{ {} }} return",
            format_uid_set(&options.exclude_uid)
        ));
    }
    if !options.include_uid.is_empty() {
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting meta skuid != {{ {} }} return",
            format_uid_set(&options.include_uid)
        ));
    }
    lines.push(format!(
        "add rule inet {NFT_TABLE} prerouting meta mark and 0x{AUTO_REDIRECT_OUTPUT_MARK:x} == 0x{AUTO_REDIRECT_OUTPUT_MARK:x} return"
    ));
    if options.include_interface.is_empty() {
        if let Some(dns_port) = dns_redirect_port {
            lines.push(format!(
                "add rule inet {NFT_TABLE} prerouting meta nfproto ipv4 udp dport 53 redirect to :{dns_port}"
            ));
        }
        lines.push(format!(
            "add rule inet {NFT_TABLE} prerouting meta l4proto tcp redirect to :{redirect_port}"
        ));
    } else {
        for iface in &options.include_interface {
            let iface = validate_iface_name(iface)?;
            if let Some(dns_port) = dns_redirect_port {
                lines.push(format!(
                    "add rule inet {NFT_TABLE} prerouting iifname \"{iface}\" meta nfproto ipv4 udp dport 53 redirect to :{dns_port}"
                ));
            }
            lines.push(format!(
                "add rule inet {NFT_TABLE} prerouting iifname \"{iface}\" meta l4proto tcp redirect to :{redirect_port}"
            ));
        }
    }
    Ok(lines.join("\n") + "\n")
}

#[cfg(any(target_os = "android", test))]
pub(crate) fn build_android_iptables_cmds(
    tun_name: &str,
    options: &TunOptions,
    redirect_port: u16,
    dns_redirect_port: Option<u16>,
    output_mark: u32,
) -> anyhow::Result<Vec<Vec<String>>> {
    let tun = validate_iface_name(tun_name)?;
    let (excludes, excludes_v6) = split_cidrs(&options.route_exclude_address);
    anyhow::ensure!(
        excludes_v6.is_empty(),
        "Android tun.auto_redirect (IPv4 iptables) does not support IPv6 route_exclude_address"
    );
    anyhow::ensure!(
        options.route_address.is_empty(),
        "Android tun.auto_redirect (iptables) does not support route_address scoping yet"
    );
    anyhow::ensure!(
        options.include_uid.is_empty() && options.exclude_uid.is_empty(),
        "Android tun.auto_redirect (PREROUTING iptables) does not support include_uid/exclude_uid"
    );
    let mark_arg = format!("0x{output_mark:x}/0x{output_mark:x}");
    let port_arg = redirect_port.to_string();
    let chain = "HONK_REDIRECT";

    let mut cmds = vec![
        vec!["-N".into(), chain.into()],
        vec![
            "-A".into(),
            chain.into(),
            "-i".into(),
            tun.into(),
            "-j".into(),
            "RETURN".into(),
        ],
        vec![
            "-A".into(),
            chain.into(),
            "-i".into(),
            "lo".into(),
            "-j".into(),
            "RETURN".into(),
        ],
        vec![
            "-A".into(),
            chain.into(),
            "-s".into(),
            honk_tun::bridge::INSIDE[0].into(),
            "-j".into(),
            "RETURN".into(),
        ],
    ];
    for iface in &options.exclude_interface {
        let iface = validate_iface_name(iface)?;
        cmds.push(vec![
            "-A".into(),
            chain.into(),
            "-i".into(),
            iface.into(),
            "-j".into(),
            "RETURN".into(),
        ]);
    }
    for cidr in excludes {
        cmds.push(vec![
            "-A".into(),
            chain.into(),
            "-d".into(),
            cidr,
            "-j".into(),
            "RETURN".into(),
        ]);
    }
    cmds.push(vec![
        "-A".into(),
        chain.into(),
        "-m".into(),
        "mark".into(),
        "--mark".into(),
        mark_arg,
        "-j".into(),
        "RETURN".into(),
    ]);
    if options.include_interface.is_empty() {
        if let Some(dns_port) = dns_redirect_port {
            cmds.push(vec![
                "-A".into(),
                chain.into(),
                "-p".into(),
                "udp".into(),
                "--dport".into(),
                "53".into(),
                "-j".into(),
                "REDIRECT".into(),
                "--to-ports".into(),
                dns_port.to_string(),
            ]);
        }
        cmds.push(vec![
            "-A".into(),
            chain.into(),
            "-p".into(),
            "tcp".into(),
            "-j".into(),
            "REDIRECT".into(),
            "--to-ports".into(),
            port_arg,
        ]);
    } else {
        for iface in &options.include_interface {
            let iface = validate_iface_name(iface)?;
            if let Some(dns_port) = dns_redirect_port {
                cmds.push(vec![
                    "-A".into(),
                    chain.into(),
                    "-i".into(),
                    iface.into(),
                    "-p".into(),
                    "udp".into(),
                    "--dport".into(),
                    "53".into(),
                    "-j".into(),
                    "REDIRECT".into(),
                    "--to-ports".into(),
                    dns_port.to_string(),
                ]);
            }
            cmds.push(vec![
                "-A".into(),
                chain.into(),
                "-i".into(),
                iface.into(),
                "-p".into(),
                "tcp".into(),
                "-j".into(),
                "REDIRECT".into(),
                "--to-ports".into(),
                port_arg.clone(),
            ]);
        }
    }
    cmds.push(vec![
        "-I".into(),
        "PREROUTING".into(),
        "1".into(),
        "-j".into(),
        chain.into(),
    ]);
    Ok(cmds)
}

#[cfg(target_os = "linux")]
pub(crate) struct AutoRedirectGuard;

#[cfg(target_os = "linux")]
impl AutoRedirectGuard {
    pub(crate) fn install(
        tun_name: &str,
        options: &TunOptions,
        redirect_port: u16,
        dns_redirect_port: Option<u16>,
    ) -> anyhow::Result<Self> {
        use std::io::Write as _;
        use std::process::{Command, Stdio};

        let script = build_nft_script(tun_name, options, redirect_port, dns_redirect_port)?;
        // First delete any stale owned table (best-effort), then apply the fresh script atomically.
        let _ = Command::new("nft")
            .args(["delete", "table", "inet", NFT_TABLE])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let body = script.lines().skip(1).collect::<Vec<_>>().join("\n") + "\n";
        let mut child = Command::new("nft")
            .args(["-f", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| anyhow::anyhow!("failed to spawn 'nft' for tun.auto_redirect: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(body.as_bytes())?;
        }
        let output = child.wait_with_output()?;
        if !output.status.success() {
            let _ = Command::new("nft")
                .args(["delete", "table", "inet", NFT_TABLE])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!(
                "nftables setup for tun.auto_redirect failed: {}",
                stderr.trim()
            );
        }
        Ok(Self)
    }
}

#[cfg(target_os = "linux")]
impl Drop for AutoRedirectGuard {
    fn drop(&mut self) {
        let _ = std::process::Command::new("nft")
            .args(["delete", "table", "inet", NFT_TABLE])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
}

#[cfg(target_os = "android")]
pub(crate) struct AutoRedirectGuard;

#[cfg(target_os = "android")]
fn run_iptables(args: &[String]) -> anyhow::Result<()> {
    let output = std::process::Command::new("iptables")
        .args(["-w", "-t", "nat"])
        .args(args)
        .output()
        .map_err(|e| anyhow::anyhow!("failed to run iptables for tun.auto_redirect: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("iptables {:?} failed: {}", args, stderr.trim());
    }
    Ok(())
}

#[cfg(target_os = "android")]
fn cleanup_android_chain() {
    let _ = run_iptables(&[
        "-D".into(),
        "PREROUTING".into(),
        "-j".into(),
        IPTABLES_CHAIN.into(),
    ]);
    let _ = run_iptables(&["-F".into(), IPTABLES_CHAIN.into()]);
    let _ = run_iptables(&["-X".into(), IPTABLES_CHAIN.into()]);
}

#[cfg(target_os = "android")]
impl AutoRedirectGuard {
    pub(crate) fn install(
        tun_name: &str,
        options: &TunOptions,
        redirect_port: u16,
        dns_redirect_port: Option<u16>,
    ) -> anyhow::Result<Self> {
        let cmds = build_android_iptables_cmds(
            tun_name,
            options,
            redirect_port,
            dns_redirect_port,
            AUTO_REDIRECT_OUTPUT_MARK,
        )?;
        cleanup_android_chain();
        for cmd in &cmds {
            if let Err(err) = run_iptables(cmd) {
                cleanup_android_chain();
                return Err(err);
            }
        }
        Ok(Self)
    }
}

#[cfg(target_os = "android")]
impl Drop for AutoRedirectGuard {
    fn drop(&mut self) {
        cleanup_android_chain();
    }
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
pub(crate) struct AutoRedirectGuard;

#[cfg(not(any(target_os = "linux", target_os = "android")))]
impl AutoRedirectGuard {
    pub(crate) fn install(
        _tun_name: &str,
        _options: &TunOptions,
        _redirect_port: u16,
        _dns_redirect_port: Option<u16>,
    ) -> anyhow::Result<Self> {
        anyhow::bail!("tun.auto_redirect is only supported on Linux and Android")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_tun::Prefix;

    #[test]
    fn rejects_invalid_interface_names() {
        assert!(validate_iface_name("p_lan0").is_ok());
        assert!(validate_iface_name("bad;name").is_err());
        assert!(validate_iface_name("").is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_nft_script_scopes_interface_and_excludes() {
        let opts = TunOptions {
            include_interface: vec!["p_lan0".into()],
            route_exclude_address: vec![Prefix::parse("10.201.1.0/24").unwrap()],
            ..TunOptions::default()
        };
        let script = build_nft_script("honk_tun0", &opts, 12345, Some(5353)).unwrap();
        assert!(script.contains("add table inet honk_tun_redirect"));
        assert!(
            script.contains("iifname \"p_lan0\" meta nfproto ipv4 udp dport 53 redirect to :5353")
        );
        assert!(script.contains("iifname \"p_lan0\" meta l4proto tcp redirect to :12345"));
        assert!(script.contains("ip daddr { 10.201.1.0/24 } return"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_nft_script_scopes_v6_excludes_routes_and_uids() {
        let opts = TunOptions {
            route_exclude_address: vec![
                Prefix::parse("10.0.0.0/8").unwrap(),
                Prefix::parse("fd00::/8").unwrap(),
            ],
            route_address: vec![
                Prefix::parse("198.51.100.0/24").unwrap(),
                Prefix::parse("2001:db8::/32").unwrap(),
            ],
            include_uid: vec![honk_tun::IdRange::single(1000)],
            exclude_uid: vec![honk_tun::IdRange::parse("0:99").unwrap()],
            ..TunOptions::default()
        };
        let script = build_nft_script("honk_tun0", &opts, 12345, None).unwrap();
        assert!(script.contains("ip daddr { 10.0.0.0/8 } return"));
        assert!(script.contains("ip6 daddr { fd00::/8 } return"));
        assert!(script.contains("ip daddr != { 198.51.100.0/24 } return"));
        assert!(script.contains("ip6 daddr != { 2001:db8::/32 } return"));
        assert!(script.contains("meta skuid { 0-99 } return"));
        assert!(script.contains("meta skuid != { 1000 } return"));
    }

    #[test]
    fn android_iptables_uses_non_netd_mark() {
        let opts = TunOptions {
            include_interface: vec!["wlan0".into()],
            route_exclude_address: vec![Prefix::parse("192.168.0.0/16").unwrap()],
            ..TunOptions::default()
        };
        let cmds = build_android_iptables_cmds("tun0", &opts, 12345, Some(5353), 0x200000).unwrap();
        assert!(
            cmds.iter()
                .any(|c| c.contains(&"0x200000/0x200000".to_string()))
        );
        assert!(cmds.iter().any(|c| c.contains(&"5353".to_string())));
        assert!(cmds.iter().any(|c| c.contains(&"REDIRECT".to_string())));
    }

    #[test]
    fn android_iptables_rejects_v6_excludes_and_route_address() {
        let v6_opts = TunOptions {
            route_exclude_address: vec![Prefix::parse("fd00::/8").unwrap()],
            ..TunOptions::default()
        };
        assert!(build_android_iptables_cmds("tun0", &v6_opts, 12345, None, 0x200000).is_err());

        let route_opts = TunOptions {
            route_address: vec![Prefix::parse("198.51.100.0/24").unwrap()],
            ..TunOptions::default()
        };
        assert!(build_android_iptables_cmds("tun0", &route_opts, 12345, None, 0x200000).is_err());
    }
}
