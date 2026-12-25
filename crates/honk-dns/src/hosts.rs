//! Runtime lookup table for `DnsServer::Hosts` (`"type": "hosts"`).

use std::collections::HashMap;
use std::fs;
use std::io;
use std::net::IpAddr;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use anyhow::Context as _;
use honk_config::dns::{DnsRcode, DnsUpstream, HostsDnsPredefinedValue, HostsDnsServer};
use honk_config::types::DnsProtocol;

use crate::forwarder::response::{
    append_edns, make_address_response, make_rcode_response, response_prefix,
};
use crate::query::QueryContext;

/// Maximum number of alias hops followed in a single lookup.
pub const MAX_ALIAS_DEPTH: usize = 8;

const QTYPE_A: u16 = 1;
const QTYPE_AAAA: u16 = 28;
const NXDOMAIN: u8 = 3;
/// sing-box's default DNS TTL.
const HOSTS_TTL_SECS: u32 = 600;
/// How long [`SystemHosts`] trusts its last look at the file, as in sing-box.
const SYSTEM_HOSTS_RECHECK: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq)]
enum HostsEntry {
    Addresses(Vec<IpAddr>),
    Alias(String),
}

#[derive(Debug, thiserror::Error)]
pub enum HostsError {
    #[error("failed to read hosts file {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: io::Error,
    },
    #[error("hosts alias cycle detected at {0}")]
    AliasCycle(String),
    #[error("hosts alias chain exceeded max depth {MAX_ALIAS_DEPTH} at {0}")]
    AliasDepthExceeded(String),
}

/// Static hosts lookup table built from [`HostsDnsServer`].
///
#[derive(Debug, Default, Clone)]
pub struct HostsTable {
    predefined: HashMap<String, HostsEntry>,
    file_entries: HashMap<String, Vec<IpAddr>>,
}

impl HostsTable {
    /// Build a [`HostsTable`] from a [`HostsDnsServer`] config.
    pub fn from_config(server: &HostsDnsServer) -> Result<Self, HostsError> {
        let mut table = Self::default();
        for raw_path in server.source_paths() {
            let path = honk_config::paths::resolve_dependency_path(&raw_path);
            let content = fs::read_to_string(&path).map_err(|source| HostsError::Io {
                path: path.display().to_string(),
                source,
            })?;
            table.load_hosts_content(&content);
        }
        for (domain, value) in &server.predefined {
            let key = normalize_domain(domain);
            if key.is_empty() {
                continue;
            }
            let entry = match value {
                HostsDnsPredefinedValue::Address(addr) => HostsEntry::Addresses(vec![*addr]),
                HostsDnsPredefinedValue::Addresses(addrs) => HostsEntry::Addresses(addrs.clone()),
                HostsDnsPredefinedValue::Domain(target) => {
                    HostsEntry::Alias(normalize_domain(target))
                }
            };
            table.predefined.insert(key, entry);
        }
        table.validate_aliases()?;
        Ok(table)
    }

    /// Parse `/etc/hosts`-style content into the file entry table.
    pub fn load_hosts_content(&mut self, content: &str) {
        parse_hosts_content(&mut self.file_entries, content);
    }

    fn validate_aliases(&self) -> Result<(), HostsError> {
        for (domain, entry) in &self.predefined {
            if matches!(entry, HostsEntry::Alias(_)) {
                self.lookup(domain)?;
            }
        }
        Ok(())
    }

    /// Whether an entry names `domain`, whatever it points to.
    pub fn contains(&self, domain: &str) -> bool {
        let name = normalize_domain(domain);
        self.predefined.contains_key(&name) || self.file_entries.contains_key(&name)
    }

    /// Addresses of `domain`, `None` when no entry names it. `predefined`
    /// entries win over the files.
    pub fn lookup(&self, domain: &str) -> Result<Option<&[IpAddr]>, HostsError> {
        let mut current = normalize_domain(domain);
        let mut visited = vec![current.clone()];
        for depth in 0..=MAX_ALIAS_DEPTH {
            match self.predefined.get(&current) {
                Some(HostsEntry::Addresses(addrs)) => return Ok(Some(addrs)),
                Some(HostsEntry::Alias(target)) => {
                    if visited.contains(target) {
                        return Err(HostsError::AliasCycle(target.clone()));
                    }
                    if depth == MAX_ALIAS_DEPTH {
                        return Err(HostsError::AliasDepthExceeded(current));
                    }
                    visited.push(target.clone());
                    current.clone_from(target);
                }
                None => return Ok(self.file_entries.get(&current).map(Vec::as_slice)),
            }
        }
        Err(HostsError::AliasDepthExceeded(current))
    }
}

/// Names of the system hosts file, which may change while honk runs.
#[derive(Default)]
pub(crate) struct SystemHosts(parking_lot::Mutex<Option<SystemHostsRead>>);

struct SystemHostsRead {
    checked: Instant,
    modified: Option<SystemTime>,
    table: HostsTable,
}

impl SystemHosts {
    pub(crate) fn contains(&self, path: &Path, domain: &str) -> bool {
        let mut read = self.0.lock();
        if let Some(read) = read.as_ref()
            && read.checked.elapsed() < SYSTEM_HOSTS_RECHECK
        {
            return read.table.contains(domain);
        }
        let mut modified = fs::metadata(path).and_then(|meta| meta.modified()).ok();
        let table = match read.take() {
            Some(old) if modified.is_some() && old.modified == modified => old.table,
            old => match fs::read_to_string(path) {
                Ok(content) => {
                    let mut table = HostsTable::default();
                    table.load_hosts_content(&content);
                    table
                }
                // Without a time the next check reads the file again.
                Err(_) => {
                    modified = None;
                    old.map(|old| old.table).unwrap_or_default()
                }
            },
        };
        let found = table.contains(domain);
        *read = Some(SystemHostsRead {
            checked: Instant::now(),
            modified,
            table,
        });
        found
    }
}

/// Answers of a DNS server that needs no network.
#[derive(Debug)]
pub enum FixedAnswers {
    Hosts(HostsTable),
    Rcode(DnsRcode),
}

impl FixedAnswers {
    /// `None` for a server that forwards queries.
    pub fn from_upstream(upstream: &DnsUpstream) -> anyhow::Result<Option<Self>> {
        Ok(Some(match upstream.protocol {
            DnsProtocol::Hosts => Self::Hosts(HostsTable::from_config(&serde_json::from_str(
                &upstream.address,
            )?)?),
            DnsProtocol::Rcode => Self::Rcode(
                DnsRcode::from_name(&upstream.address)
                    .with_context(|| format!("unknown rcode '{}'", upstream.address))?,
            ),
            _ => return Ok(None),
        }))
    }

    /// As in sing-box, a hosts server has A and AAAA records only: any other
    /// type, like an unknown name, is NXDOMAIN.
    pub fn answer(&self, raw_query: &[u8]) -> anyhow::Result<Vec<u8>> {
        let query = QueryContext::parse(raw_query)?;
        let table = match self {
            Self::Rcode(rcode) => return Ok(make_rcode_response(raw_query, &query, *rcode)),
            Self::Hosts(table) => table,
        };
        let is_address = matches!(
            query.qtype().map(|qtype| qtype.get()),
            Some(QTYPE_A | QTYPE_AAAA)
        );
        let name = query.qname().and_then(|name| name.to_domain_name());
        let found = match name {
            Some(name) if is_address => table.lookup(&name)?,
            _ => None,
        };
        Ok(match found {
            Some(addresses) => make_address_response(raw_query, &query, addresses, HOSTS_TTL_SECS),
            None => {
                let (mut response, _) = response_prefix(raw_query, &query, NXDOMAIN, 0);
                append_edns(&mut response, &query, u16::from(NXDOMAIN));
                response
            }
        })
    }
}

fn normalize_domain(domain: &str) -> String {
    let mut name = domain.trim_end_matches('.').to_owned();
    name.make_ascii_lowercase();
    name
}

fn parse_hosts_content(entries: &mut HashMap<String, Vec<IpAddr>>, content: &str) {
    for line in content.lines() {
        let record = line.split_once('#').map_or(line, |(head, _)| head);
        let mut fields = record.split_whitespace();
        let Some(addr) = fields.next().and_then(|s| s.parse::<IpAddr>().ok()) else {
            continue;
        };
        for host in fields {
            let name = normalize_domain(host);
            if name.is_empty() {
                continue;
            }
            let list = entries.entry(name).or_default();
            if !list.contains(&addr) {
                list.push(addr);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use HostsDnsPredefinedValue as Val;
    use std::collections::BTreeMap;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn build(
        entries: impl IntoIterator<Item = (&'static str, Val)>,
    ) -> Result<HostsTable, HostsError> {
        let predefined = entries
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v))
            .collect::<BTreeMap<_, _>>();
        HostsTable::from_config(&HostsDnsServer {
            predefined,
            path: vec!["/dev/null".to_owned()],
            ..Default::default()
        })
    }

    fn look(t: &HostsTable, name: &str) -> Vec<IpAddr> {
        t.lookup(name).unwrap().unwrap_or_default().to_vec()
    }

    #[test]
    fn predefined_single_and_multiple_addresses() {
        let t = build([
            ("One.Example.COM.", Val::Address(ip("10.0.0.1"))),
            (
                "dual.example.com",
                Val::Addresses(vec![ip("10.0.0.2"), ip("2001:db8::2")]),
            ),
        ])
        .unwrap();
        assert_eq!(look(&t, "one.example.com"), [ip("10.0.0.1")]);
        assert_eq!(
            look(&t, "DUAL.EXAMPLE.COM."),
            [ip("10.0.0.2"), ip("2001:db8::2")]
        );
    }

    #[test]
    fn predefined_alias_chain_and_cycle_rejection() {
        let mut t = build([
            ("a.example", Val::Domain("B.EXAMPLE.".into())),
            ("b.example", Val::Domain("c.example".into())),
        ])
        .unwrap();
        t.load_hosts_content("192.0.2.9 c.example\n");
        assert_eq!(look(&t, "a.example"), [ip("192.0.2.9")]);

        let err = build([
            ("x.example", Val::Domain("y.example".into())),
            ("y.example", Val::Domain("x.example".into())),
        ])
        .unwrap_err();
        assert!(matches!(err, HostsError::AliasCycle(_)));
    }

    #[test]
    fn hosts_file_parsing_and_predefined_precedence() {
        let mut t = build([("override.local", Val::Address(ip("127.0.0.99")))]).unwrap();
        t.load_hosts_content(
            "# full line comment\n\n\
             127.0.0.1 LocalHost. override.local  # inline comment\n\
             ::1       LOCALHOST\n\
             not-an-ip ignored.local\n\
             127.0.0.1 localhost\n",
        );
        assert_eq!(look(&t, "localhost."), [ip("127.0.0.1"), ip("::1")]);
        assert_eq!(look(&t, "override.local"), [ip("127.0.0.99")]);
        assert!(t.lookup("ignored.local").unwrap().is_none());
    }

    #[test]
    fn system_hosts_picks_up_a_changed_file() {
        let file = tempfile::NamedTempFile::new().unwrap();
        fs::write(file.path(), "192.0.2.1 old.test\n").unwrap();
        let hosts = SystemHosts::default();
        assert!(hosts.contains(file.path(), "old.test"));

        fs::write(file.path(), "192.0.2.1 new.test\n").unwrap();
        file.as_file()
            .set_modified(SystemTime::now() + Duration::from_secs(60))
            .unwrap();
        assert!(!hosts.contains(file.path(), "new.test"), "checked just now");
        let earlier = Instant::now().checked_sub(SYSTEM_HOSTS_RECHECK).unwrap();
        hosts.0.lock().as_mut().unwrap().checked = earlier;
        assert!(hosts.contains(file.path(), "new.test"));
        assert!(!hosts.contains(file.path(), "old.test"));

        fs::write(file.path(), b"\xff").unwrap();
        file.as_file()
            .set_modified(SystemTime::now() + Duration::from_secs(120))
            .unwrap();
        hosts.0.lock().as_mut().unwrap().checked = earlier;
        assert!(
            hosts.contains(file.path(), "new.test"),
            "an unreadable file keeps the names"
        );
    }
}
