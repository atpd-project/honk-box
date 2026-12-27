//! The policy rules and routes that lead packets out of the bridge's TUN past the client's.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use futures_util::{Stream, StreamExt};
use rtnetlink::packet_route::address::{AddressAttribute, AddressMessage};
use rtnetlink::packet_route::link::LinkAttribute;
use rtnetlink::packet_route::route::{
    RouteAddress, RouteAttribute, RouteFlags, RouteMessage, RouteProtocol, RouteScope, RouteType,
};
use rtnetlink::packet_route::rule::{RuleAction, RuleAttribute, RuleMessage};
use rtnetlink::packet_route::{AddressFamily, RouteNetlinkMessage};
use rtnetlink::{Handle, IpVersion, LinkUnspec, RouteMessageBuilder};

const MAIN: u32 = 254;
const LOCAL: u32 = 255;
/// Marks the routes that are a bridge's own in a table others may use too.
const PROTOCOL: RouteProtocol = RouteProtocol::Other(0x48);
/// Whatever has no better route goes where these do. Asking sends nothing.
const PROBES: [IpAddr; 2] = [
    IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1)),
    IpAddr::V6(Ipv6Addr::new(0x2000, 0, 0, 0, 0, 0, 0, 0)),
];
/// netd's `protectedFromVpn` bit, which leads a lookup past the rules of a VPN.
const ANDROID_PROTECTED: u32 = 0x2_0000;

fn failed(error: rtnetlink::Error) -> io::Error {
    match error {
        rtnetlink::Error::NetlinkError(message) => {
            io::Error::from_raw_os_error(message.raw_code().abs())
        }
        other => io::Error::other(other),
    }
}

async fn collect<T>(
    messages: impl Stream<Item = Result<T, rtnetlink::Error>>,
) -> io::Result<Vec<T>> {
    let mut messages = std::pin::pin!(messages);
    let mut all = Vec::new();
    while let Some(message) = messages.next().await {
        all.push(message.map_err(failed)?);
    }
    Ok(all)
}

/// One route of the bridge's table, as far as it matters.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    dest: IpAddr,
    len: u8,
    /// `None` answers that there is no route.
    via: Option<(u32, Option<IpAddr>)>,
}

impl Entry {
    fn default(v6: bool, via: Option<(u32, Option<IpAddr>)>) -> Self {
        let dest = if v6 {
            Ipv6Addr::UNSPECIFIED.into()
        } else {
            Ipv4Addr::UNSPECIFIED.into()
        };
        Entry { dest, len: 0, via }
    }

    fn of(message: &RouteMessage) -> Self {
        let mut entry = Entry::default(message.header.address_family == AddressFamily::Inet6, None);
        entry.len = message.header.destination_prefix_length;
        let (mut interface, mut gateway) = (None, None);
        for attribute in &message.attributes {
            match attribute {
                RouteAttribute::Destination(RouteAddress::Inet(ip)) => entry.dest = (*ip).into(),
                RouteAttribute::Destination(RouteAddress::Inet6(ip)) => entry.dest = (*ip).into(),
                RouteAttribute::Gateway(RouteAddress::Inet(ip)) => gateway = Some((*ip).into()),
                RouteAttribute::Gateway(RouteAddress::Inet6(ip)) => gateway = Some((*ip).into()),
                RouteAttribute::Oif(index) => interface = Some(*index),
                _ => {}
            }
        }
        if message.header.kind == RouteType::Unicast {
            entry.via = interface.map(|index| (index, gateway));
        }
        entry
    }

    fn message(&self, table: u32, protocol: RouteProtocol) -> RouteMessage {
        let mut builder = RouteMessageBuilder::<IpAddr>::new()
            .table_id(table)
            .protocol(protocol);
        builder = match self.via {
            None => builder.kind(RouteType::Unreachable),
            Some((index, None)) if self.dest.is_ipv4() => {
                builder.output_interface(index).scope(RouteScope::Link)
            }
            Some((index, _)) => builder.output_interface(index),
        };
        let mut message = builder.build();
        message.header.address_family = if self.dest.is_ipv4() {
            AddressFamily::Inet
        } else {
            AddressFamily::Inet6
        };
        message.header.destination_prefix_length = self.len;
        if self.len > 0 {
            let dest = RouteAttribute::Destination(self.dest.into());
            message.attributes.push(dest);
        }
        if let Some((_, Some(gateway))) = self.via {
            message
                .attributes
                .push(RouteAttribute::Gateway(gateway.into()));
            message.header.flags |= RouteFlags::Onlink;
        }
        message
    }
}

fn table_of(message: &RouteMessage) -> u32 {
    let table = message
        .attributes
        .iter()
        .find_map(|attribute| match attribute {
            RouteAttribute::Table(table) => Some(*table),
            _ => None,
        });
    table.unwrap_or(message.header.table.into())
}

/// What the table should hold: the networks at the interface, taken from whichever table has them,
/// since Android has one for each interface, and the default route.
fn wanted(
    all: &[RouteMessage],
    table: u32,
    v6: bool,
    way: Option<(u32, Option<IpAddr>)>,
) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    if let Some((index, _)) = way {
        for message in all {
            let entry = Entry::of(message);
            let from = table_of(message);
            if from != LOCAL
                && from != table
                && message.header.protocol != PROTOCOL
                && entry.len > 0
                && entry.via == Some((index, None))
                && !entries.contains(&entry)
            {
                entries.push(entry);
            }
        }
    }
    entries.push(Entry::default(v6, way));
    entries
}

fn rule(v6: bool, priority: u32, table: u32, selector: RuleAttribute) -> RuleMessage {
    let mut message = RuleMessage::default();
    message.header.family = if v6 {
        AddressFamily::Inet6
    } else {
        AddressFamily::Inet
    };
    message.header.action = RuleAction::ToTable;
    if matches!(selector, RuleAttribute::Destination(_)) {
        message.header.dst_len = if v6 { 128 } else { 32 };
    }
    message.attributes = vec![
        RuleAttribute::Priority(priority),
        RuleAttribute::Table(table),
        selector,
    ];
    message
}

/// The bridge's TUN and how it is reached and left.
pub struct Routes {
    pub handle: Handle,
    /// The bridge's TUN.
    pub name: String,
    pub index: u32,
    pub interface: Option<String>,
    pub table: u32,
    pub priority: u32,
    pub mark: u32,
}

impl Routes {
    pub async fn index_of(handle: &Handle, name: &str) -> io::Result<u32> {
        let found = handle.link().get().match_name(name.to_owned()).execute();
        let first = collect(found).await?.into_iter().next();
        first
            .map(|link| link.header.index)
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }

    /// The addresses of every interface.
    pub async fn addresses(handle: &Handle) -> io::Result<Vec<IpAddr>> {
        let all: Vec<AddressMessage> = collect(handle.address().get().execute()).await?;
        let of = |message: &AddressMessage| {
            message
                .attributes
                .iter()
                .find_map(|attribute| match attribute {
                    AddressAttribute::Address(ip) => Some(*ip),
                    _ => None,
                })
        };
        Ok(all.iter().filter_map(of).collect())
    }

    pub async fn up(&self, mtu: u32) -> io::Result<()> {
        let up = LinkUnspec::new_with_index(self.index).mtu(mtu).up().build();
        self.handle.link().set(up).execute().await.map_err(failed)
    }

    /// Gives the TUN the address `own` and leads `source`, whose packets go in, back to it.
    pub async fn attach(&self, own: IpAddr, source: IpAddr) -> io::Result<()> {
        let v6 = own.is_ipv6();
        let bits = if v6 { 128 } else { 32 };
        let mut add = self.handle.address().add(self.index, own, bits);
        add.message_mut()
            .attributes
            .retain(|attribute| !matches!(attribute, AddressAttribute::Broadcast(_)));
        add.execute().await.map_err(failed)?;
        let back = Entry {
            dest: source,
            len: bits,
            via: Some((self.index, None)),
        };
        let route = self.handle.route().add(back.message(MAIN, PROTOCOL));
        route.execute().await.map_err(failed)?;

        // In this order at one priority, ahead of the rules that lead into the client's TUN.
        let came_in = || RuleAttribute::Iifname(self.name.clone());
        let mut rules = vec![rule(
            v6,
            self.priority,
            MAIN,
            RuleAttribute::Destination(source),
        )];
        if self.interface.is_none() {
            // The default route may be that of a VPN, which only the bridge's table has.
            let mut specific = rule(v6, self.priority, MAIN, came_in());
            let no_default = RuleAttribute::SuppressPrefixLen(0);
            specific.attributes.push(no_default);
            rules.push(specific);
        }
        rules.push(rule(v6, self.priority, self.table, came_in()));
        for message in rules {
            let mut add = self.handle.rule().add();
            *add.message_mut() = message;
            add.execute().await.map_err(failed)?;
        }
        Ok(())
    }

    /// Removes the rules and routes of a bridge of this name, also those of a process that was
    /// killed.
    pub async fn clear(&self, sources: &[IpAddr]) {
        for version in [IpVersion::V4, IpVersion::V6] {
            let rules = collect(self.handle.rule().get(version).execute()).await;
            for message in rules.unwrap_or_default() {
                let ours = message.attributes.iter().any(|attribute| match attribute {
                    RuleAttribute::Iifname(name) => *name == self.name,
                    RuleAttribute::Destination(ip) => sources.contains(ip),
                    _ => false,
                });
                if ours && let Err(error) = self.handle.rule().del(message).execute().await {
                    tracing::debug!(error = %failed(error), "bridge rule not removed");
                }
            }
        }
        for v6 in [false, true] {
            for entry in self.held(&self.dump(v6).await.unwrap_or_default()) {
                self.remove(&entry).await;
            }
        }
    }

    async fn dump(&self, v6: bool) -> io::Result<Vec<RouteMessage>> {
        let request = if v6 {
            RouteMessageBuilder::<Ipv6Addr>::new().build()
        } else {
            RouteMessageBuilder::<Ipv4Addr>::new().build()
        };
        collect(self.handle.route().get(request).execute()).await
    }

    /// The bridge's own routes in its table.
    fn held(&self, all: &[RouteMessage]) -> Vec<Entry> {
        all.iter()
            .filter(|route| table_of(route) == self.table && route.header.protocol == PROTOCOL)
            .map(Entry::of)
            .collect()
    }

    async fn remove(&self, entry: &Entry) {
        let message = entry.message(self.table, PROTOCOL);
        if let Err(error) = self.handle.route().del(message).execute().await {
            tracing::debug!(error = %failed(error), "bridge route not removed");
        }
    }

    /// The interface and gateway that the host's routes give what has no better one.
    async fn way(&self, v6: bool) -> Option<(u32, Option<IpAddr>)> {
        let [v4, probe] = PROBES;
        let dest = if v6 { probe } else { v4 };
        let selector = match &self.interface {
            Some(name) => RouteAttribute::Oif(Self::index_of(&self.handle, name).await.ok()?),
            None if cfg!(target_os = "android") => RouteAttribute::Mark(ANDROID_PROTECTED),
            None => RouteAttribute::Mark(self.mark),
        };
        let request = RouteMessageBuilder::<IpAddr>::new()
            .destination_prefix(dest, if v6 { 128 } else { 32 })
            .ok()?;
        let mut request = request.build();
        request.attributes.push(selector);
        let found = collect(self.handle.route().get(request).execute());
        Entry::of(found.await.ok()?.first()?).via
    }

    /// Brings the table in line with the way out now, and returns the size of its packets.
    pub async fn sync(&self, v6: bool) -> io::Result<Option<usize>> {
        // A way back into the bridge itself is none.
        let way = self.way(v6).await.filter(|(index, _)| *index != self.index);
        let all = self.dump(v6).await?;
        let (held, wanted) = (self.held(&all), wanted(&all, self.table, v6, way));
        let stale = held.iter().filter(|entry| !wanted.contains(entry));
        for entry in stale {
            self.remove(entry).await;
        }
        for entry in wanted.iter().filter(|entry| !held.contains(entry)) {
            let add = self.handle.route().add(entry.message(self.table, PROTOCOL));
            add.execute().await.map_err(failed)?;
        }
        let Some((index, _)) = way else {
            return Ok(None);
        };
        let link = collect(self.handle.link().get().match_index(index).execute()).await?;
        let mtu = link.iter().flat_map(|link| &link.attributes);
        let mtu = mtu.filter_map(|attribute| match attribute {
            LinkAttribute::Mtu(mtu) => usize::try_from(*mtu).ok(),
            _ => None,
        });
        Ok(mtu.min())
    }
}

/// Whether a change the kernel reports may move the way out.
pub fn matters(message: &RouteNetlinkMessage) -> bool {
    !matches!(
        message,
        RouteNetlinkMessage::NewRoute(route) | RouteNetlinkMessage::DelRoute(route)
            if route.header.protocol == PROTOCOL
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, reason = "test setup and assertions")]
mod tests {
    use super::*;

    fn route(dest: &str, len: u8, index: u32, gateway: Option<&str>, table: u32) -> RouteMessage {
        let entry = Entry {
            dest: dest.parse().unwrap(),
            len,
            via: Some((index, gateway.map(|ip| ip.parse().unwrap()))),
        };
        entry.message(table, RouteProtocol::Static)
    }

    #[test]
    fn a_route_reads_back_as_it_was_written() {
        for v6 in [false, true] {
            let gateway: IpAddr = if v6 { "fe80::1" } else { "10.0.0.1" }.parse().unwrap();
            for via in [None, Some((7, None)), Some((7, Some(gateway)))] {
                let entry = Entry::default(v6, via);
                let message = entry.message(2200, PROTOCOL);
                assert_eq!((Entry::of(&message), table_of(&message)), (entry, 2200));
            }
        }
    }

    #[test]
    fn the_table_gets_the_networks_at_the_way_out_and_its_gateway() {
        let gateway = "10.0.0.1".parse().unwrap();
        let mut another_bridges = route("10.6.0.0", 16, 7, None, 2201);
        another_bridges.header.protocol = PROTOCOL;
        let all = [
            // Android's own table of the interface, and the same network in the main one.
            route("10.0.0.0", 24, 7, None, 1007),
            route("10.0.0.0", 24, 7, None, MAIN),
            route("0.0.0.0", 0, 7, Some("10.0.0.1"), 1007),
            route("10.0.0.255", 32, 7, None, LOCAL),
            route("10.9.0.0", 16, 7, Some("10.0.0.9"), MAIN),
            route("10.8.0.0", 16, 8, None, MAIN),
            route("10.7.0.0", 16, 7, None, 2200),
            another_bridges,
        ];
        let way = Some((7, Some(gateway)));
        let network = Entry {
            dest: "10.0.0.0".parse().unwrap(),
            len: 24,
            via: Some((7, None)),
        };
        assert_eq!(
            wanted(&all, 2200, false, way),
            [network, Entry::default(false, way)]
        );
        assert_eq!(wanted(&all, 2200, true, None), [Entry::default(true, None)]);
    }
}
