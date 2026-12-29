use honk_netstack::wire::{
    FLAG_ACK, FLAG_PSH, L4Checksum, TcpHeader, TcpOptions, build_udp, emit_tcp, parse_ip,
    parse_tcp, parse_udp,
};

use super::packet::{checksums_ok, set_end, too_big};
use super::*;

pub(crate) const PORTS: RangeInclusive<u16> = 40_000..=40_002;

/// Keeps what a bridge sends and hands out one small block of ports for each protocol.
#[derive(Default)]
pub(crate) struct FakeWire {
    pub sent: Mutex<Vec<Vec<u8>>>,
    pub replies: OnceLock<Arc<Replies>>,
    reserved: Mutex<Vec<L4Kind>>,
}

pub(crate) struct Shared(Arc<FakeWire>);

impl Wire for Shared {
    fn send(&self, mut packets: &[u8], count: usize) {
        let mut sent = lock(&self.0.sent);
        for _ in 0..count {
            let len = parse_packet(packets).map(|parsed| match parsed {
                Parsed::Packet(view) => view.packet.len(),
                Parsed::Fragment(view) => view.header.len() + view.payload.len(),
            });
            let (packet, rest) = packets.split_at(len.unwrap());
            sent.push(packet.to_vec());
            packets = rest;
        }
        assert!(packets.is_empty());
    }

    fn reserve(&self, kind: L4Kind) -> io::Result<RangeInclusive<u16>> {
        let mut reserved = lock(&self.0.reserved);
        if reserved.contains(&kind) {
            return Err(io::ErrorKind::AddrInUse.into());
        }
        reserved.push(kind);
        Ok(PORTS)
    }
}

pub(crate) fn fake_bridge() -> (Arc<Bridge>, Arc<FakeWire>) {
    let wire = Arc::new(FakeWire::default());
    let shared = Arc::clone(&wire);
    let bridge = Bridge::over(move |replies| {
        let _ = shared.replies.set(replies);
        Ok(Box::new(Shared(shared)) as Box<dyn Wire>)
    });
    (Arc::new(bridge.unwrap()), wire)
}

#[derive(Default)]
pub(crate) struct Meter {
    pub sent: AtomicU64,
    pub received: AtomicU64,
    pub closed: AtomicBool,
}

impl FlowMeter for Meter {
    fn sent(&self, bytes: usize) {
        self.sent.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    fn received(&self, bytes: usize) {
        self.received.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    fn closed(&self) -> bool {
        self.closed.load(Ordering::Relaxed)
    }
}

pub(crate) fn bridged(bridge: &Arc<Bridge>, source: &str, meter: &Arc<Meter>) -> BridgedFlow {
    let source: IpAddr = source.parse().unwrap();
    BridgedFlow {
        bridge: Arc::clone(bridge),
        source,
        mtu: 1400,
        lookup: Box::new(move || Some(source)),
        meter: Arc::clone(meter) as Arc<dyn FlowMeter>,
        udp_timeout: Duration::from_secs(300),
    }
}

/// What a client got.
#[derive(Default)]
struct Received {
    packets: Mutex<Vec<(Offload, Vec<u8>)>>,
    offloads: AtomicBool,
}

impl Client for Received {
    fn offloads(&self) -> bool {
        self.offloads.load(Ordering::Relaxed)
    }

    fn send(&self, offload: Offload, packet: &[u8]) {
        lock(&self.packets).push((offload, packet.to_vec()));
    }
}

fn addr(text: &str) -> SocketAddr {
    text.parse().unwrap()
}

pub(crate) fn udp(src: &str, dst: &str, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 70_000];
    let len = build_udp(&mut out, addr(src), addr(dst), payload, L4Checksum::Full).unwrap();
    out.truncate(len);
    out
}

pub(crate) fn tcp(src: &str, dst: &str, flags: u8, mss: Option<u16>, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![0; 70_000];
    let header = TcpHeader {
        src: addr(src),
        dst: addr(dst),
        seq: u32::MAX - 10,
        ack: 7,
        flags,
        window: 4096,
    };
    let options = TcpOptions {
        mss,
        ..TcpOptions::default()
    };
    let fill = |slot: &mut [u8]| {
        slot.copy_from_slice(payload);
        Some(())
    };
    let len = emit_tcp(
        &mut out,
        &header,
        &options,
        payload.len(),
        L4Checksum::Full,
        fill,
    );
    out.truncate(len.unwrap());
    out
}

pub(crate) fn echo(src: &str, dst: &str, kind: u8, id: u16) -> Vec<u8> {
    let (src, dst): (IpAddr, IpAddr) = (src.parse().unwrap(), dst.parse().unwrap());
    let proto = if src.is_ipv4() { 1 } else { 58 };
    let mut out = vec![0; 100];
    let l4 = honk_netstack::wire::emit_ip(&mut out, src, dst, proto, 12).unwrap();
    out.truncate(l4 + 12);
    out[l4] = kind;
    out[l4 + 4..l4 + 6].copy_from_slice(&id.to_be_bytes());
    packet::fill_checksum(&mut out, l4, L4Kind::Icmp, src, dst).unwrap();
    out
}

fn ends(packet: &[u8]) -> Ends {
    Ends::of(&parse_ip(packet).unwrap()).unwrap()
}

struct Fixture {
    bridge: Arc<Bridge>,
    wire: Arc<FakeWire>,
    client: Arc<Received>,
    meter: Arc<Meter>,
}

impl Fixture {
    fn new() -> Self {
        let (bridge, wire) = fake_bridge();
        Fixture {
            bridge,
            wire,
            client: Arc::default(),
            meter: Arc::default(),
        }
    }

    fn open(&self, first: &[u8], source: &str) -> Option<Lease> {
        let flow = bridged(&self.bridge, source, &self.meter);
        let client = Arc::clone(&self.client) as Arc<dyn Client>;
        Lease::open(flow, &ends(first), 1300, client)
    }

    fn forward(&self, lease: &Lease, packet: &[u8]) -> Vec<Vec<u8>> {
        let mut batch = Batch::default();
        lease.forward(packet, Offload::default(), &ends(packet), &mut batch);
        batch.flush();
        std::mem::take(&mut lock(&self.wire.sent))
    }

    fn claim(&self, packet: &[u8]) -> bool {
        let mut packet = packet.to_vec();
        self.wire.replies.get().unwrap().claim(&mut packet, true)
    }

    fn received(&self) -> Vec<Vec<u8>> {
        let received = std::mem::take(&mut *lock(&self.client.packets));
        received.into_iter().map(|(_, packet)| packet).collect()
    }
}

#[test]
fn a_rewritten_packet_keeps_valid_checksums() {
    let packets = [
        (
            udp("10.0.0.2:5000", "192.0.2.1:53", b"odd"),
            "198.51.100.7:40001",
        ),
        (
            tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_ACK, None, b"hello"),
            "198.51.100.7:40001",
        ),
        (echo("10.0.0.2", "192.0.2.1", 8, 9), "198.51.100.7:40001"),
        (
            udp("[fd00::2]:5000", "[2001:db8::1]:53", b"odd"),
            "[2001:db8::7]:40001",
        ),
        (
            tcp(
                "[fd00::2]:5000",
                "[2001:db8::1]:80",
                FLAG_ACK,
                None,
                b"hello",
            ),
            "[2001:db8::7]:40001",
        ),
        (
            echo("fd00::2", "2001:db8::1", 128, 9),
            "[2001:db8::7]:40001",
        ),
    ];
    for (mut packet, source) in packets {
        let before = ends(&packet);
        set_end(
            &mut packet,
            before.l4,
            before.kind,
            Side::Source,
            addr(source),
            Sum::Whole,
        )
        .unwrap();
        assert!(checksums_ok(&packet), "{before:?}");
        let after = ends(&packet);
        assert_eq!((after.src, after.dst), (addr(source), before.dst));
    }
}

#[test]
fn a_datagram_without_a_checksum_stays_without() {
    let mut packet = udp("10.0.0.2:5000", "192.0.2.1:53", b"odd");
    packet[26..28].fill(0);
    set_end(
        &mut packet,
        20,
        L4Kind::Udp,
        Side::Source,
        addr("198.51.100.7:1"),
        Sum::Whole,
    )
    .unwrap();
    assert_eq!(packet[26..28], [0, 0]);
}

fn answer(sent: &[u8]) -> Vec<u8> {
    let Ends { kind, src, dst, .. } = ends(sent);
    let (from, to) = (dst.to_string(), src.to_string());
    match kind {
        L4Kind::Udp => udp(&from, &to, b"answer"),
        L4Kind::Tcp => tcp(&from, &to, FLAG_ACK, None, b"answer"),
        L4Kind::Icmp => {
            let kind = if dst.is_ipv4() { 0 } else { 129 };
            echo(
                &dst.ip().to_string(),
                &src.ip().to_string(),
                kind,
                src.port(),
            )
        }
    }
}

#[test]
fn a_flow_leaves_with_the_hosts_address_and_its_replies_come_back() {
    let packets = [
        udp("10.0.0.2:5000", "192.0.2.1:53", b"question"),
        tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_ACK, None, b"get"),
        echo("10.0.0.2", "192.0.2.1", 8, 9),
        udp("[fd00::2]:5000", "[2001:db8::1]:53", b"question"),
        tcp("[fd00::2]:5000", "[2001:db8::1]:80", FLAG_ACK, None, b"get"),
        echo("fd00::2", "2001:db8::1", 128, 9),
    ];
    for packet in packets {
        let fixture = Fixture::new();
        let client = ends(&packet);
        let source = if client.src.is_ipv4() {
            "198.51.100.7"
        } else {
            "2001:db8::7"
        };
        let lease = fixture.open(&packet, source).unwrap();

        let sent = fixture.forward(&lease, &packet);
        let outside = ends(&sent[0]);
        assert_eq!((sent.len(), outside.dst), (1, client.dst));
        assert_eq!(outside.src.ip(), source.parse::<IpAddr>().unwrap());
        assert!(checksums_ok(&sent[0]));

        let reply = answer(&sent[0]);
        assert!(fixture.claim(&reply), "{client:?}");
        // As a network card leaves it that has checked the packet.
        let mut unsummed = reply.clone();
        if client.src.is_ipv4() {
            unsummed[10..12].fill(0);
        }
        if client.kind == L4Kind::Tcp {
            unsummed[outside.l4 + 16] ^= 0xff;
        }
        let replies = fixture.wire.replies.get().unwrap();
        assert!(replies.claim(&mut unsummed, false));
        let received = fixture.received();
        assert_eq!(received.len(), 2);
        for packet in &received {
            assert!(checksums_ok(packet), "{client:?}");
            let inside = ends(packet);
            assert_eq!((inside.src, inside.dst), (client.dst, client.src));
        }
        let counted = fixture.meter.sent.load(Ordering::Relaxed);
        assert_eq!(counted, packet.len() as u64);

        drop(lease);
        assert!(!fixture.claim(&reply), "a released flow is the host's");
    }
}

#[test]
fn only_replies_to_a_flow_are_claimed() {
    let fixture = Fixture::new();
    let first = udp("10.0.0.2:5000", "192.0.2.1:53", b"question");
    let lease = fixture.open(&first, "198.51.100.7").unwrap();
    let port = ends(&fixture.forward(&lease, &first)[0]).src.port();

    for (from, to) in [
        ("192.0.2.2:53", format!("198.51.100.7:{port}")),
        ("192.0.2.1:54", format!("198.51.100.7:{port}")),
        ("192.0.2.1:53", format!("198.51.100.8:{port}")),
        ("192.0.2.1:53", format!("198.51.100.7:{}", port + 1)),
    ] {
        assert!(!fixture.claim(&udp(from, &to, b"other")), "{from} {to}");
    }
    fixture.meter.closed.store(true, Ordering::Relaxed);
    let to = format!("198.51.100.7:{port}");
    assert!(!fixture.claim(&udp("192.0.2.1:53", &to, b"late")));
}

#[test]
fn a_udp_socket_keeps_one_port_and_a_tcp_port_serves_many_remotes() {
    let fixture = Fixture::new();
    let port = |packet: &[u8]| {
        let lease = fixture.open(packet, "198.51.100.7")?;
        let port = lease.flow.source.port();
        Some((lease, port))
    };
    let (one, first) = port(&udp("10.0.0.2:5000", "192.0.2.1:53", b"")).unwrap();
    let (two, second) = port(&udp("10.0.0.2:5000", "192.0.2.2:53", b"")).unwrap();
    assert_eq!(first, second);
    let others: Vec<_> = (1..=2)
        .map(|n| port(&udp(&format!("10.0.0.2:{n}"), "192.0.2.1:53", b"")).unwrap())
        .collect();
    assert!(others.iter().all(|(_, other)| *other != first));
    assert!(port(&udp("10.0.0.2:9", "192.0.2.9:53", b"")).is_none());
    drop(one);
    assert!(port(&udp("10.0.0.2:9", "192.0.2.9:53", b"")).is_none());
    drop(two);
    assert!(port(&udp("10.0.0.2:9", "192.0.2.9:53", b"")).is_some());

    let syn = |n: u16, remote: &str| tcp(&format!("10.0.0.2:{n}"), remote, FLAG_SYN, None, b"");
    let held: Vec<_> = (1..=3)
        .map(|n| port(&syn(n, "192.0.2.1:80")).unwrap())
        .collect();
    assert!(port(&syn(4, "192.0.2.1:80")).is_none());
    assert!(port(&syn(4, "192.0.2.2:80")).is_some());
    drop(held);
    assert!(port(&syn(4, "192.0.2.1:80")).is_some());
}

fn mss(packet: &[u8]) -> Option<u16> {
    parse_tcp(parse_ip(packet).unwrap().l4).unwrap().options.mss
}

#[test]
fn a_connection_never_agrees_on_more_than_both_interfaces_carry() {
    let fixture = Fixture::new();
    let syn = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, Some(1460), b"");
    let lease = fixture.open(&syn, "198.51.100.7").unwrap();
    let sent = fixture.forward(&lease, &syn);
    assert_eq!(mss(&sent[0]), Some(1260));
    assert!(checksums_ok(&sent[0]));

    let to = ends(&sent[0]).src.to_string();
    let both = FLAG_SYN | FLAG_ACK;
    assert!(fixture.claim(&tcp("192.0.2.1:80", &to, both, Some(1460), b"")));
    assert!(fixture.claim(&tcp("192.0.2.1:80", &to, both, Some(500), b"")));
    let received = fixture.received();
    assert_eq!(
        (mss(&received[0]), mss(&received[1])),
        (Some(1260), Some(500))
    );
    assert!(received.iter().all(|packet| checksums_ok(packet)));
}

#[test]
fn an_mss_at_an_odd_offset_keeps_the_checksum() {
    let mut packet = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, Some(1460), b"");
    let l4 = ends(&packet).l4;
    // NOP, MSS 1460, NOP... within the four option bytes plus four more.
    packet.truncate(l4 + 20);
    packet.extend_from_slice(&[1, 2, 4, 5, 0xb4, 1, 1, 0]);
    packet[l4 + 12] = 7 << 4;
    let len = packet.len() as u16;
    packet[2..4].copy_from_slice(&len.to_be_bytes());
    packet::fill_ip_checksum(&mut packet).unwrap();
    let (src, dst) = (ends(&packet).src.ip(), ends(&packet).dst.ip());
    packet::fill_checksum(&mut packet, l4, L4Kind::Tcp, src, dst).unwrap();

    packet::clamp_mss(&mut packet, l4, 1200, Sum::Whole).unwrap();

    assert_eq!(mss(&packet), Some(1200));
    assert!(checksums_ok(&packet));
}

#[test]
fn a_merged_tcp_packet_is_cut_for_the_client() {
    let fixture = Fixture::new();
    let first = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, None, b"");
    let lease = fixture.open(&first, "198.51.100.7").unwrap();
    let to = ends(&fixture.forward(&lease, &first)[0]).src.to_string();
    let payload: Vec<u8> = (0..3000u32).map(|n| n as u8).collect();
    let flags = FLAG_ACK | FLAG_PSH;
    assert!(fixture.claim(&tcp("192.0.2.1:80", &to, flags, None, &payload)));

    let received = fixture.received();
    assert_eq!(received.len(), 3);
    let mut joined = Vec::new();
    for (index, packet) in received.iter().enumerate() {
        assert!(packet.len() <= 1300 && checksums_ok(packet));
        let segment = parse_tcp(parse_ip(packet).unwrap().l4).unwrap();
        let start = (u32::MAX - 10).wrapping_add(joined.len() as u32);
        assert_eq!(segment.seq, start);
        assert_eq!(segment.has(FLAG_PSH), index == 2);
        joined.extend_from_slice(segment.payload);
    }
    assert_eq!(joined, payload);
}

#[test]
fn a_datagram_over_the_mtu_is_fragmented_or_refused() {
    let fixture = Fixture::new();
    let mut packet = udp("10.0.0.2:5000", "192.0.2.1:53", &[7; 3000]);
    packet[6] = 0;
    packet::fill_ip_checksum(&mut packet).unwrap();
    let lease = fixture.open(&packet, "198.51.100.7").unwrap();
    let sent = fixture.forward(&lease, &packet);
    assert_eq!(sent.len(), 3);
    let mut whole = Vec::new();
    let mut fragments = honk_netstack::frag::Reassembler::default();
    for part in &sent {
        assert!(part.len() <= 1400);
        let Ok(Parsed::Fragment(part)) = parse_packet(part) else {
            panic!("not a fragment");
        };
        fragments.push(&part, 0, &mut whole);
    }
    let view = parse_ip(&whole).unwrap();
    assert_eq!(parse_udp(&view).unwrap().payload, [7; 3000]);

    packet[6] = 0x40;
    packet::fill_ip_checksum(&mut packet).unwrap();
    assert!(fixture.forward(&lease, &packet).is_empty());
    let errors = fixture.received();
    let view = parse_ip(&errors[0]).unwrap();
    assert_eq!(view.l4[..2], [3, 4]);
    assert_eq!(view.l4[6..8], 1400u16.to_be_bytes());
    let quoted = Quoted::parse(&view.l4[ICMP_ERROR_HEADER..]).unwrap();
    assert_eq!(quoted.src, addr("10.0.0.2:5000"));
}

#[test]
fn an_error_about_a_flow_reaches_its_client() {
    for (packet, source) in [
        (
            udp("10.0.0.2:5000", "192.0.2.1:53", b"question"),
            "198.51.100.7",
        ),
        (
            udp("[fd00::2]:5000", "[2001:db8::1]:53", b"question"),
            "2001:db8::7",
        ),
    ] {
        let fixture = Fixture::new();
        let lease = fixture.open(&packet, source).unwrap();
        let sent = fixture.forward(&lease, &packet);
        let error = too_big(&sent[0], &ends(&sent[0]), 1300).unwrap();
        assert!(fixture.claim(&error));

        let received = fixture.received();
        assert!(checksums_ok(&received[0]));
        let view = parse_ip(&received[0]).unwrap();
        assert_eq!(view.dst, ends(&packet).src.ip());
        let quoted = &view.l4[ICMP_ERROR_HEADER..];
        assert_eq!(quoted, &packet[..quoted.len()]);
    }
}

#[test]
fn an_error_of_the_hosts_own_router_comes_from_the_remote_end() {
    for (packet, source, own, l4) in [
        (
            udp("10.0.0.2:5000", "203.0.113.9:53", b"question"),
            "192.0.2.3",
            "192.0.2.2",
            20,
        ),
        (
            udp("[fd00::2]:5000", "[2001:db8:9::9]:53", b"question"),
            "2001:db8::3",
            "2001:db8::2",
            40,
        ),
    ] {
        let fixture = Fixture::new();
        let lease = fixture.open(&packet, source).unwrap();
        let sent = fixture.forward(&lease, &packet);
        let mut error = too_big(&sent[0], &ends(&sent[0]), 1300).unwrap();
        let (own, to) = (own.parse().unwrap(), source.parse().unwrap());
        packet::set_address(&mut error, packet::Side::Source, own).unwrap();
        packet::fill_checksum(&mut error, l4, L4Kind::Icmp, own, to).unwrap();
        assert!(fixture.claim(&error));

        let received = fixture.received();
        assert!(checksums_ok(&received[0]));
        let view = parse_ip(&received[0]).unwrap();
        assert_eq!(view.src, ends(&packet).dst.ip());
    }
}

#[test]
fn a_silent_flow_ends_when_the_hosts_address_changes() {
    let fixture = Fixture::new();
    let packet = udp("10.0.0.2:5000", "192.0.2.1:53", b"question");
    let mut lease = fixture.open(&packet, "198.51.100.7").unwrap();
    lease.lookup = Box::new(|| "198.51.100.8".parse().ok());
    assert!(lease.serves(&ends(&packet)));
    let past = |lease: &mut Lease, by: Duration| {
        let old = &lease.flow;
        let flow = Flow {
            opened: old.opened.checked_sub(by).unwrap(),
            to_client: Arc::clone(&old.to_client),
            meter: Arc::clone(&old.meter),
            active: AtomicU64::new(0),
            replied: AtomicU64::new(1),
            client_next: AtomicU32::new(0),
            state: AtomicU8::new(0),
            kind: old.kind,
            client: old.client,
            remote: old.remote,
            source: old.source,
            client_mtu: old.client_mtu,
            mtu: old.mtu,
            mss: old.mss,
            idle_limit: old.idle_limit,
        };
        lease.flow = Arc::new(flow);
    };
    past(&mut lease, SILENCE * 2);
    assert!(!lease.serves(&ends(&packet)));
    lease.lookup = Box::new(|| None);
    past(&mut lease, SILENCE * 2);
    assert!(lease.serves(&ends(&packet)));
    lease.lookup = Box::new(|| "198.51.100.7".parse().ok());
    past(&mut lease, SILENCE * 2);
    assert!(lease.serves(&ends(&packet)));
    assert!(!lease.expired());
    past(&mut lease, Duration::from_secs(301));
    assert!(lease.expired());
}

#[test]
fn a_closed_bridge_ends_its_flows() {
    let fixture = Fixture::new();
    let packet = udp("10.0.0.2:5000", "192.0.2.1:53", b"question");
    let lease = fixture.open(&packet, "198.51.100.7").unwrap();
    assert!(lease.serves(&ends(&packet)) && !lease.expired());
    fixture.bridge.close();
    assert!(!lease.serves(&ends(&packet)) && lease.expired());
}

#[test]
fn a_new_connection_does_not_join_a_finished_one() {
    let fixture = Fixture::new();
    let syn = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, None, b"");
    let lease = fixture.open(&syn, "198.51.100.7").unwrap();
    assert!(lease.serves(&ends(&syn)));
    let reset = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_RST, None, b"");
    fixture.forward(&lease, &reset);
    assert!(lease.serves(&ends(&reset)));
    assert!(!lease.serves(&ends(&syn)));
}

#[test]
fn a_client_learns_that_its_connection_was_given_up() {
    let fixture = Fixture::new();
    let syn = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, None, b"");
    for (last, told) in [(FLAG_ACK, true), (FLAG_RST, false)] {
        let lease = fixture.open(&syn, "198.51.100.7").unwrap();
        let to = ends(&fixture.forward(&lease, &syn)[0]).src.to_string();
        let accept = FLAG_SYN | FLAG_ACK;
        assert!(fixture.claim(&tcp("192.0.2.1:80", &to, accept, None, b"")));
        assert!(fixture.claim(&tcp("192.0.2.1:80", &to, last, None, b"12345")));
        fixture.received();
        fixture.meter.closed.store(true, Ordering::Relaxed);
        assert!(lease.expired());
        drop(lease);
        fixture.meter.closed.store(false, Ordering::Relaxed);

        let received = fixture.received();
        assert_eq!(received.len(), usize::from(told));
        for packet in &received {
            assert!(checksums_ok(packet));
            let reset = ends(packet);
            assert_eq!((reset.src, reset.dst), (ends(&syn).dst, ends(&syn).src));
            let segment = parse_tcp(parse_ip(packet).unwrap().l4).unwrap();
            assert!(segment.has(FLAG_RST));
            assert_eq!(segment.seq, (u32::MAX - 10).wrapping_add(5));
        }
    }
}

#[test]
fn a_reply_over_the_mtu_of_the_tun_is_fragmented_even_if_its_sender_forbids_it() {
    let fixture = Fixture::new();
    let first = udp("10.0.0.2:5000", "192.0.2.1:53", b"question");
    let lease = fixture.open(&first, "198.51.100.7").unwrap();
    let to = ends(&fixture.forward(&lease, &first)[0]).src.to_string();
    let mut reply = udp("192.0.2.1:53", &to, &[7; 1360]);
    reply[6] = 0x40;
    packet::fill_ip_checksum(&mut reply).unwrap();
    assert!(fixture.claim(&reply));
    assert_eq!(fixture.received().len(), 2);
}

/// The packet with only the part of its checksum that a device leaves for later.
fn unfinished(packet: &[u8]) -> Vec<u8> {
    let mut packet = packet.to_vec();
    let Ends { src, dst, l4, .. } = ends(&packet);
    let len = packet.len() - l4;
    let sum = honk_netstack::wire::pseudo_header(src.ip(), dst.ip(), 6, len);
    packet[l4 + 16..l4 + 18].copy_from_slice(&honk_netstack::wire::fold(sum).to_be_bytes());
    packet
}

const UNFINISHED: Offload = Offload([1, 0, 0, 0, 0, 0, 20, 0, 16, 0]);

type Offloaded = (Offload, Vec<u8>);

/// Keeps what a router is given.
#[derive(Default)]
struct Routed(Arc<Mutex<Vec<Offloaded>>>);

impl Wire for Routed {
    fn send(&self, _: &[u8], _: usize) {
        panic!("not to the network");
    }

    fn reserve(&self, _: L4Kind) -> io::Result<RangeInclusive<u16>> {
        Ok(PORTS)
    }

    fn router(&self) -> Option<&dyn Router> {
        Some(self)
    }
}

impl Router for Routed {
    fn source(&self, _: bool) -> Option<IpAddr> {
        "192.0.2.3".parse().ok()
    }

    fn mtu(&self, _: bool) -> usize {
        1400
    }

    fn send(&self, offload: Offload, head: &[u8], rest: &[u8]) {
        lock(&self.0).push((offload, [head, rest].concat()));
    }
}

#[test]
fn a_router_gets_merged_packets_whole_and_their_checksums_stay_unfinished() {
    let routed = Routed::default();
    let sent = Arc::clone(&routed.0);
    let bridge = Arc::new(Bridge::over(|_| Ok(Box::new(routed) as Box<dyn Wire>)).unwrap());
    let packet = tcp(
        "10.0.0.2:5000",
        "198.51.100.1:80",
        FLAG_ACK,
        None,
        &[7; 9000],
    );
    let flow = bridged(&bridge, "192.0.2.3", &Arc::default());
    let client = Arc::<Received>::default() as Arc<dyn Client>;
    let lease = Lease::open(flow, &ends(&packet), 9000, client).unwrap();

    let mut merged = UNFINISHED;
    merged.0[1] = 1;
    lease.forward(
        &unfinished(&packet),
        merged,
        &ends(&packet),
        &mut Batch::default(),
    );

    let sent = lock(&sent);
    let (offload, routed) = &sent[0];
    let source = ends(routed).src.to_string();
    let expected = tcp(&source, "198.51.100.1:80", FLAG_ACK, None, &[7; 9000]);
    assert_eq!((sent.len(), *offload), (1, merged));
    assert_eq!(*routed, unfinished(&expected));
}

#[test]
fn a_router_gets_an_ipv6_datagram_in_fragments_only_if_it_came_in_some() {
    let routed = Routed::default();
    let sent = Arc::clone(&routed.0);
    let bridge = Arc::new(Bridge::over(|_| Ok(Box::new(routed) as Box<dyn Wire>)).unwrap());
    let packet = udp("[fd00::2]:5000", "[2001:db8:9::1]:53", &[7; 3000]);
    let flow = bridged(&bridge, "2001:db8::3", &Arc::default());
    let client = Arc::<Received>::default() as Arc<dyn Client>;
    let lease = Lease::open(flow, &ends(&packet), 9000, client).unwrap();
    let forward = |packet: &[u8], offload| {
        lease.forward(packet, offload, &ends(packet), &mut Batch::default());
        std::mem::take(&mut *lock(&sent))
    };

    let whole = forward(&packet, Offload::default());
    assert_eq!(whole.len(), 1);
    assert_eq!(whole[0].1.len(), packet.len());

    let mut fragments = honk_netstack::frag::Reassembler::default();
    let mut rebuilt = Vec::new();
    let mut join = |parts: &[Vec<u8>]| {
        for part in parts {
            let Ok(Parsed::Fragment(part)) = parse_packet(part) else {
                panic!("not a fragment");
            };
            fragments.push(&part, 0, &mut rebuilt);
        }
        (rebuilt.clone(), fragments.largest_fragment())
    };
    let mut parts = Vec::new();
    let from_client = &mut packet.clone();
    packet::fit(from_client, &ends(&packet), 1280, 1, |part| {
        parts.push(part.to_vec());
    })
    .unwrap();
    let (arrived, size) = join(&parts);
    assert_eq!((&arrived, size), (&packet, 1280));

    let sent = forward(&arrived, Offload::reassembled(size));
    assert!(
        sent.iter()
            .all(|(offload, _)| *offload == Offload::default())
    );
    let parts: Vec<_> = sent.into_iter().map(|(_, part)| part).collect();
    assert_eq!(parts.len(), 3);
    let (left, size) = join(&parts);
    assert_eq!((left, size), (whole[0].1.clone(), 1280));
    assert!(checksums_ok(&whole[0].1));
}

#[test]
fn a_reply_is_finished_only_for_a_client_that_cannot() {
    let fixture = Fixture::new();
    let first = tcp("10.0.0.2:5000", "192.0.2.1:80", FLAG_SYN, None, b"");
    let lease = fixture.open(&first, "198.51.100.7").unwrap();
    let to = ends(&fixture.forward(&lease, &first)[0]).src.to_string();
    let mut reply = unfinished(&tcp("192.0.2.1:80", &to, FLAG_ACK, None, &[7; 3000]));
    let expected = tcp("192.0.2.1:80", "10.0.0.2:5000", FLAG_ACK, None, &[7; 3000]);
    let mut merged = UNFINISHED;
    merged.0[1] = 1;
    let replies = fixture.wire.replies.get().unwrap();

    assert!(replies.claim_offloaded(&mut reply.clone(), merged));
    let received = fixture.received();
    assert_eq!(received.len(), 3);
    assert!(received.iter().all(|packet| checksums_ok(packet)));

    fixture.client.offloads.store(true, Ordering::Relaxed);
    assert!(replies.claim_offloaded(&mut reply, merged));
    let received = std::mem::take(&mut *lock(&fixture.client.packets));
    assert_eq!(received, [(merged, unfinished(&expected))]);
}
