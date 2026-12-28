//! Pure CLI `--tun` synthesis into an effective `InboundConfig::Tun` entry.
//!
//! Keeps source configs untouched while normalizing CLI `--tun` startup and
//! reload candidates into a single effective `Config` view. `--tun-dns` is
//! resolver-only and never participates in synthesis or compatibility checks.

use std::fmt;
use std::net::Ipv4Addr;

use ipnet::{IpNet, Ipv4Net};

use super::{InboundConfig, TunInboundConfig};
use crate::Config;

/// Fixed tag used when `--tun` synthesizes a TUN inbound with zero explicit TUNs.
pub const CLI_TUN_TAG: &str = "honk-cli-tun";
/// Default jumbo MTU matching `honk-tun` and the legacy Windows TUN bridge.
pub const CLI_TUN_DEFAULT_MTU: u32 = 9000;
/// Default IPv4 prefix length paired with `--tun-ip`.
pub const CLI_TUN_DEFAULT_PREFIX_LEN: u8 = 24;

/// CLI `--tun` synthesis inputs (`--tun-dns` is intentionally excluded).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliTunOptions {
    pub name: String,
    pub ip: Ipv4Addr,
    pub auto_route: bool,
}

impl CliTunOptions {
    /// Expected CIDR string (`{ip}/24`).
    pub fn expected_address(&self) -> String {
        format!("{}/{CLI_TUN_DEFAULT_PREFIX_LEN}", self.ip)
    }

    fn expected_net(&self) -> IpNet {
        IpNet::V4(Ipv4Net::new(self.ip, CLI_TUN_DEFAULT_PREFIX_LEN).expect("/24 is valid"))
    }

    fn normalized_name(&self) -> &str {
        self.name.trim()
    }
}

/// Explicit conflict returned before any device or route setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliTunConflict {
    message: String,
}

impl CliTunConflict {
    fn new(message: String) -> Self {
        Self { message }
    }
}

impl fmt::Display for CliTunConflict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliTunConflict {}

fn iface_names_eq(a: &str, b: &str) -> bool {
    #[cfg(windows)]
    {
        a.eq_ignore_ascii_case(b)
    }
    #[cfg(not(windows))]
    {
        a == b
    }
}

fn names_match(explicit: Option<&str>, expected: &str) -> bool {
    let actual = explicit.map(str::trim).unwrap_or("");
    if actual.is_empty() {
        return false;
    }
    iface_names_eq(actual, expected)
}

fn effective_addresses(tun: &TunInboundConfig) -> Result<Vec<IpNet>, String> {
    let raw_iter: Box<dyn Iterator<Item = &str>> = if !tun.address.is_empty() {
        Box::new(tun.address.iter().map(String::as_str))
    } else {
        Box::new(
            tun.inet4_address
                .iter()
                .chain(tun.inet6_address.iter())
                .map(String::as_str),
        )
    };
    let mut nets = Vec::new();
    for raw in raw_iter {
        let net = raw
            .trim()
            .parse::<IpNet>()
            .map_err(|err| format!("invalid address '{raw}': {err}"))?;
        nets.push(net);
    }
    Ok(nets)
}

fn compatibility_mismatches(tun: &TunInboundConfig, opts: &CliTunOptions) -> Vec<String> {
    let mut mismatches = Vec::new();
    let expected_name = opts.normalized_name();
    if !names_match(tun.interface_name.as_deref(), expected_name) {
        let actual = tun.interface_name.as_deref().unwrap_or("<unset>");
        mismatches.push(format!(
            "interface_name (expected '{expected_name}', got '{actual}')"
        ));
    }
    let expected_net = opts.expected_net();
    match effective_addresses(tun) {
        Ok(actual) if actual == [expected_net] => {}
        Ok(actual) => {
            let rendered: Vec<_> = actual.iter().map(ToString::to_string).collect();
            mismatches.push(format!(
                "address (expected ['{expected_net}'], got [{}])",
                rendered.join(", ")
            ));
        }
        Err(err) => mismatches.push(format!("address ({err})")),
    }
    if tun.mtu != CLI_TUN_DEFAULT_MTU {
        mismatches.push(format!(
            "mtu (expected {CLI_TUN_DEFAULT_MTU}, got {})",
            tun.mtu
        ));
    }
    if tun.auto_route != opts.auto_route {
        mismatches.push(format!(
            "auto_route (expected {}, got {})",
            opts.auto_route, tun.auto_route
        ));
    }
    if tun.strict_route != opts.auto_route {
        mismatches.push(format!(
            "strict_route (expected {}, got {})",
            opts.auto_route, tun.strict_route
        ));
    }
    mismatches
}

/// Apply pure CLI `--tun` synthesis onto `cfg.inbounds`.
///
/// - `cli_tun == None`: leaves `cfg.inbounds` completely untouched.
/// - 0 explicit TUN inbounds: appends synthesized `InboundConfig::Tun` with tag
///   `"honk-cli-tun"` (fails if any existing inbound already uses that tag).
/// - 1 compatible explicit TUN inbound: reuses that whole item and its original
///   `tag` without modifying any fields or reordering other inbounds.
/// - Otherwise (0 compatible or >1 compatible): returns an explicit conflict
///   error naming the conflicting inbound tags and fields.
pub fn synthesize_cli_tun(
    cfg: &mut Config,
    cli_tun: Option<&CliTunOptions>,
) -> Result<(), CliTunConflict> {
    let Some(opts) = cli_tun else {
        return Ok(());
    };
    let name = opts.normalized_name();
    if name.is_empty() {
        return Err(CliTunConflict::new(
            "CLI --tun conflict: interface_name (--tun-name) must not be empty".to_owned(),
        ));
    }

    let explicit_tuns: Vec<&TunInboundConfig> = cfg
        .inbounds
        .iter()
        .filter_map(InboundConfig::as_tun)
        .collect();

    if explicit_tuns.is_empty() {
        if let Some(existing) = cfg.inbounds.iter().find(|ib| ib.tag() == CLI_TUN_TAG) {
            return Err(CliTunConflict::new(format!(
                "CLI --tun conflict: existing {} inbound already uses reserved tag '{CLI_TUN_TAG}' (field: tag)",
                existing.kind().as_str()
            )));
        }
        let tun = TunInboundConfig {
            tag: CLI_TUN_TAG.to_owned(),
            interface_name: Some(name.to_owned()),
            mtu: CLI_TUN_DEFAULT_MTU,
            address: vec![opts.expected_address()],
            auto_route: opts.auto_route,
            strict_route: opts.auto_route,
            ..Default::default()
        };
        tun.validate().map_err(CliTunConflict::new)?;
        cfg.inbounds.push(InboundConfig::Tun(Box::new(tun)));
        return Ok(());
    }

    let mut compatible_tags = Vec::new();
    let mut incompatible = Vec::new();
    for tun in explicit_tuns {
        let mismatches = compatibility_mismatches(tun, opts);
        if mismatches.is_empty() {
            compatible_tags.push(tun.tag.as_str());
        } else {
            incompatible.push(format!("'{}': {}", tun.tag, mismatches.join(", ")));
        }
    }

    match compatible_tags.len() {
        1 => Ok(()),
        0 => Err(CliTunConflict::new(format!(
            "CLI --tun conflict: no compatible explicit tun inbound found ({})",
            incompatible.join("; ")
        ))),
        _ => Err(CliTunConflict::new(format!(
            "CLI --tun conflict: multiple compatible explicit tun inbounds found ({}); keep at most one matching interface_name/address/mtu/auto_route/strict_route",
            compatible_tags
                .iter()
                .map(|tag| format!("'{tag}'"))
                .collect::<Vec<_>>()
                .join(", ")
        ))),
    }
}

/// Collect deduplicated effective TUN adapter names from `cfg.inbounds` for
/// default-interface monitoring exclusion.
pub fn effective_tun_excluded_ifaces(cfg: &Config, windows_unnamed_default: bool) -> Vec<String> {
    let mut excluded = Vec::new();
    for ib in &cfg.inbounds {
        let Some(tun) = ib.as_tun() else { continue };
        let name = match tun.interface_name.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => name,
            // shortcut: an unnamed adapter gets the first free `tunN`; ask the opened
            // device for its name if another program's `tun0` ever gets in the way.
            // Elsewhere `auto_route` leaves the main table alone, and excluding another
            // VPN's `tun0` would bind honk's own sockets outside that VPN.
            _ if windows_unnamed_default => "tun0",
            _ => continue,
        };
        if !excluded
            .iter()
            .any(|existing: &String| iface_names_eq(existing, name))
        {
            excluded.push(name.to_owned());
        }
    }
    excluded
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inbound::MixedInboundConfig;
    use crate::reload_policy::shared_restart_required_fields;

    fn cli(name: &str, ip: [u8; 4], auto_route: bool) -> CliTunOptions {
        CliTunOptions {
            name: name.to_owned(),
            ip: Ipv4Addr::from(ip),
            auto_route,
        }
    }

    fn mixed(tag: &str) -> InboundConfig {
        InboundConfig::Mixed(Box::new(MixedInboundConfig {
            tag: tag.to_owned(),
            ..Default::default()
        }))
    }

    fn explicit_tun(
        tag: &str,
        name: Option<&str>,
        addr: &str,
        mtu: u32,
        auto: bool,
    ) -> InboundConfig {
        InboundConfig::Tun(Box::new(TunInboundConfig {
            tag: tag.to_owned(),
            interface_name: name.map(str::to_owned),
            address: vec![addr.to_owned()],
            mtu,
            auto_route: auto,
            strict_route: auto,
            ..Default::default()
        }))
    }

    #[test]
    fn tun_absent_leaves_inbounds_untouched() {
        let mut cfg = Config {
            inbounds: vec![
                mixed("mixed-in"),
                explicit_tun("custom-tun", Some("my-tun"), "172.19.0.1/30", 1500, false),
            ],
            ..Default::default()
        };
        let before = cfg.inbounds.clone();
        synthesize_cli_tun(&mut cfg, None).unwrap();
        assert_eq!(cfg.inbounds, before);
    }

    #[test]
    fn synthesizes_default_cli_tun_without_dns_fields() {
        for auto_route in [false, true] {
            let mut cfg = Config {
                inbounds: vec![mixed("mixed-in")],
                ..Default::default()
            };
            synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], auto_route))).unwrap();
            assert_eq!(cfg.inbounds.len(), 2);
            assert_eq!(cfg.inbounds[0].tag(), "mixed-in");
            let tun = cfg.inbounds[1].as_tun().expect("synthesized tun");
            assert_eq!(tun.tag, CLI_TUN_TAG);
            assert_eq!(tun.interface_name.as_deref(), Some("honk"));
            assert_eq!(tun.address, vec!["198.18.0.1/24"]);
            assert_eq!(tun.mtu, 9000);
            assert_eq!(tun.auto_route, auto_route);
            assert_eq!(tun.strict_route, auto_route);
            assert_eq!(tun.dns_mode, None);
            assert!(tun.dns_address.is_empty());
        }
    }

    #[test]
    fn rejects_non_tun_inbound_with_reserved_cli_tun_tag() {
        let mut cfg = Config {
            inbounds: vec![mixed(CLI_TUN_TAG)],
            ..Default::default()
        };
        let err = synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], false)))
            .unwrap_err()
            .to_string();
        assert!(err.contains(CLI_TUN_TAG), "{err}");
        assert!(err.contains("tag"), "{err}");
    }

    #[test]
    fn reuses_single_compatible_explicit_tun_and_preserves_extra_fields_and_order() {
        let explicit = InboundConfig::Tun(Box::new(TunInboundConfig {
            tag: "corp-tun".to_owned(),
            interface_name: Some("honk".to_owned()),
            address: vec!["198.18.0.1/24".to_owned()],
            mtu: 9000,
            auto_route: true,
            strict_route: true,
            dns_hijack: vec!["any:53".to_owned()],
            route_exclude_address: vec!["10.0.0.0/8".to_owned()],
            disable_icmp_forwarding: true,
            udp_timeout: Some("2m".to_owned()),
            ..Default::default()
        }));
        let mut cfg = Config {
            inbounds: vec![mixed("first"), explicit.clone(), mixed("last")],
            ..Default::default()
        };
        synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], true))).unwrap();
        assert_eq!(cfg.inbounds.len(), 3);
        assert_eq!(cfg.inbounds[0].tag(), "first");
        assert_eq!(cfg.inbounds[1], explicit);
        assert_eq!(cfg.inbounds[2].tag(), "last");
    }

    #[test]
    fn rejects_mismatched_explicit_tun_fields_and_names_each_field() {
        let cases = [
            (
                "interface_name",
                explicit_tun("t1", Some("other"), "198.18.0.1/24", 9000, true),
            ),
            (
                "interface_name",
                explicit_tun("t1", None, "198.18.0.1/24", 9000, true),
            ),
            (
                "address",
                explicit_tun("t1", Some("honk"), "198.18.0.2/24", 9000, true),
            ),
            (
                "address",
                explicit_tun("t1", Some("honk"), "198.18.0.1/30", 9000, true),
            ),
            (
                "address",
                InboundConfig::Tun(Box::new(TunInboundConfig {
                    tag: "t1".to_owned(),
                    interface_name: Some("honk".to_owned()),
                    address: vec!["198.18.0.1/24".to_owned(), "fd00::1/126".to_owned()],
                    mtu: 9000,
                    auto_route: true,
                    strict_route: true,
                    ..Default::default()
                })),
            ),
            (
                "mtu",
                explicit_tun("t1", Some("honk"), "198.18.0.1/24", 1500, true),
            ),
            (
                "mtu",
                explicit_tun("t1", Some("honk"), "198.18.0.1/24", 0, true),
            ),
            (
                "auto_route",
                InboundConfig::Tun(Box::new(TunInboundConfig {
                    tag: "t1".to_owned(),
                    interface_name: Some("honk".to_owned()),
                    address: vec!["198.18.0.1/24".to_owned()],
                    mtu: 9000,
                    auto_route: false,
                    strict_route: true,
                    ..Default::default()
                })),
            ),
            (
                "strict_route",
                InboundConfig::Tun(Box::new(TunInboundConfig {
                    tag: "t1".to_owned(),
                    interface_name: Some("honk".to_owned()),
                    address: vec!["198.18.0.1/24".to_owned()],
                    mtu: 9000,
                    auto_route: true,
                    strict_route: false,
                    ..Default::default()
                })),
            ),
        ];

        for (field, ib) in cases {
            let mut cfg = Config {
                inbounds: vec![ib],
                ..Default::default()
            };
            let err = synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], true)))
                .unwrap_err()
                .to_string();
            assert!(err.contains("t1"), "expected tag for {field}: {err}");
            assert!(err.contains(field), "expected field '{field}': {err}");
        }
    }

    #[test]
    fn rejects_multiple_compatible_explicit_tuns() {
        let mut cfg = Config {
            inbounds: vec![
                explicit_tun("tun-a", Some("honk"), "198.18.0.1/24", 9000, false),
                explicit_tun("tun-b", Some("honk"), "198.18.0.1/24", 9000, false),
            ],
            ..Default::default()
        };
        let err = synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], false)))
            .unwrap_err()
            .to_string();
        assert!(err.contains("tun-a") && err.contains("tun-b"), "{err}");
    }

    #[test]
    fn tun_dns_does_not_affect_synthesis_or_compatibility() {
        // Explicit DNS fields on a matching TUN stay untouched; CLI --tun-dns is not even an input.
        let explicit = InboundConfig::Tun(Box::new(TunInboundConfig {
            tag: "explicit-tun".to_owned(),
            interface_name: Some("honk".to_owned()),
            address: vec!["198.18.0.1/24".to_owned()],
            mtu: 9000,
            auto_route: false,
            strict_route: false,
            dns_mode: Some("hijack".to_owned()),
            dns_address: vec!["8.8.8.8".to_owned()],
            ..Default::default()
        }));
        let mut cfg = Config {
            inbounds: vec![explicit.clone()],
            ..Default::default()
        };
        synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], false))).unwrap();
        assert_eq!(cfg.inbounds[0], explicit);
    }

    #[test]
    fn reload_equivalence_and_tag_change_detection() {
        let opts = cli("honk", [198, 18, 0, 1], true);

        // Baseline: raw S with no explicit TUN -> effective E has synthesized `honk-cli-tun`.
        let mut active = Config::default();
        synthesize_cli_tun(&mut active, Some(&opts)).unwrap();

        // Same S reloaded -> no restart required.
        let mut same = Config::default();
        synthesize_cli_tun(&mut same, Some(&opts)).unwrap();
        assert!(shared_restart_required_fields(&active, &same).is_empty());

        // S adds identical explicit `honk-cli-tun` -> E unchanged, no restart required.
        let mut explicit_same = Config {
            inbounds: vec![explicit_tun(
                CLI_TUN_TAG,
                Some("honk"),
                "198.18.0.1/24",
                9000,
                true,
            )],
            ..Default::default()
        };
        synthesize_cli_tun(&mut explicit_same, Some(&opts)).unwrap();
        assert!(shared_restart_required_fields(&active, &explicit_same).is_empty());

        // Generated `honk-cli-tun` -> compatible explicit item with different tag -> `inbounds.tun`.
        let mut different_tag = Config {
            inbounds: vec![explicit_tun(
                "custom-tun",
                Some("honk"),
                "198.18.0.1/24",
                9000,
                true,
            )],
            ..Default::default()
        };
        synthesize_cli_tun(&mut different_tag, Some(&opts)).unwrap();
        let diff: Vec<_> = shared_restart_required_fields(&active, &different_tag)
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(diff, vec!["inbounds.tun"]);

        // Explicit TUN tag rename -> `inbounds.tun`.
        let mut renamed = Config {
            inbounds: vec![explicit_tun(
                "renamed-tun",
                Some("honk"),
                "198.18.0.1/24",
                9000,
                true,
            )],
            ..Default::default()
        };
        synthesize_cli_tun(&mut renamed, Some(&opts)).unwrap();
        let diff: Vec<_> = shared_restart_required_fields(&different_tag, &renamed)
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(diff, vec!["inbounds.tun"]);
    }

    #[test]
    fn rejects_invalid_cli_tun_name() {
        for bad in ["", "   ", "bad/name"] {
            let mut cfg = Config::default();
            let err = synthesize_cli_tun(&mut cfg, Some(&cli(bad, [198, 18, 0, 1], false)))
                .unwrap_err()
                .to_string();
            assert!(err.contains("interface_name"), "for '{bad}': {err}");
        }
        #[cfg(not(windows))]
        {
            let mut cfg = Config::default();
            let err = synthesize_cli_tun(
                &mut cfg,
                Some(&cli("iface-name-too-long", [198, 18, 0, 1], false)),
            )
            .unwrap_err()
            .to_string();
            assert!(err.contains("interface_name"), "{err}");
        }
        #[cfg(windows)]
        {
            let mut cfg = Config::default();
            let err = synthesize_cli_tun(&mut cfg, Some(&cli("bad\"name", [198, 18, 0, 1], false)))
                .unwrap_err()
                .to_string();
            assert!(err.contains("interface_name"), "{err}");
        }
    }

    #[test]
    fn legacy_inet_address_fields_participate_in_compatibility_checks() {
        let matching = InboundConfig::Tun(Box::new(TunInboundConfig {
            tag: "legacy-ok".to_owned(),
            interface_name: Some("honk".to_owned()),
            mtu: 9000,
            inet4_address: vec!["198.18.0.1/24".to_owned()],
            auto_route: false,
            strict_route: false,
            ..Default::default()
        }));
        let mut cfg = Config {
            inbounds: vec![matching.clone()],
            ..Default::default()
        };
        synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], false))).unwrap();
        assert_eq!(cfg.inbounds[0], matching);

        let dual_stack = InboundConfig::Tun(Box::new(TunInboundConfig {
            tag: "legacy-dual".to_owned(),
            interface_name: Some("honk".to_owned()),
            mtu: 9000,
            inet4_address: vec!["198.18.0.1/24".to_owned()],
            inet6_address: vec!["fd00::1/126".to_owned()],
            auto_route: false,
            strict_route: false,
            ..Default::default()
        }));
        let mut cfg = Config {
            inbounds: vec![dual_stack],
            ..Default::default()
        };
        let err = synthesize_cli_tun(&mut cfg, Some(&cli("honk", [198, 18, 0, 1], false)))
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("legacy-dual") && err.contains("address"),
            "{err}"
        );
    }

    #[test]
    fn effective_tun_excluded_ifaces_uses_effective_adapter_name() {
        let mut cfg = Config {
            inbounds: vec![explicit_tun(
                "corp",
                Some("honk-corp"),
                "198.18.0.1/24",
                9000,
                false,
            )],
            ..Default::default()
        };
        synthesize_cli_tun(&mut cfg, Some(&cli("honk-corp", [198, 18, 0, 1], false))).unwrap();
        assert_eq!(
            effective_tun_excluded_ifaces(&cfg, false),
            vec!["honk-corp".to_owned()]
        );

        let unnamed = Config {
            inbounds: vec![InboundConfig::Tun(Box::new(TunInboundConfig {
                tag: "unnamed".to_owned(),
                interface_name: None,
                address: vec!["172.19.0.1/30".to_owned()],
                ..Default::default()
            }))],
            ..Default::default()
        };
        assert_eq!(
            effective_tun_excluded_ifaces(&unnamed, true),
            vec!["tun0".to_owned()]
        );
        assert!(effective_tun_excluded_ifaces(&unnamed, false).is_empty());
    }
}
