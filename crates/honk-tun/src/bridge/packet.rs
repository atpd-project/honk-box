//! Rewriting whole IP packets in place, keeping their checksums right.

use std::net::{IpAddr, SocketAddr};

use honk_netstack::wire::{
    FLAG_FIN, FLAG_PSH, FLAG_SYN, IPV4_HEADER, IPV6_HEADER, IpView, L4Kind, PROTO_ICMP,
    PROTO_ICMPV6, PROTO_TCP, PROTO_UDP, TCP_HEADER, UDP_HEADER, emit_ip, finish, fold,
    fragment_count, pseudo_header, sum_bytes, write_fragment,
};

const FLAG_CWR: u8 = 0x80;
const ECHO_HEADER: usize = 8;
/// What an ICMP error has before the packet it quotes.
pub(super) const ICMP_ERROR_HEADER: usize = 8;
/// The most of the refused packet an error quotes: IPv6 fills the minimum MTU.
const QUOTE_V4: usize = 8;
const QUOTE_V6: usize = 1280 - IPV6_HEADER - ICMP_ERROR_HEADER;

fn get16(bytes: &[u8], at: usize) -> Option<u16> {
    let pair = bytes.get(at..at + 2)?;
    Some(u16::from_be_bytes(pair.try_into().ok()?))
}

fn put(bytes: &mut [u8], at: usize, value: &[u8]) -> Option<()> {
    bytes.get_mut(at..at + value.len())?.copy_from_slice(value);
    Some(())
}

fn put16(bytes: &mut [u8], at: usize, value: u16) -> Option<()> {
    put(bytes, at, &value.to_be_bytes())
}

/// Both ends of a flow's packet. An echo flow has its identifier as the port of the side that
/// asks, and 0 as the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ends {
    pub kind: L4Kind,
    pub src: SocketAddr,
    pub dst: SocketAddr,
    /// Where the transport header starts.
    pub l4: usize,
    /// TCP flags, or 0.
    pub flags: u8,
}

impl Ends {
    /// `None` for anything but TCP, UDP and ICMP echo.
    pub fn of(view: &IpView<'_>) -> Option<Self> {
        let l4 = view.packet.len().checked_sub(view.l4.len())?;
        let (src, dst, flags) = match view.kind {
            L4Kind::Tcp => {
                let flags = *view.l4.get(..TCP_HEADER)?.get(13)?;
                (get16(view.l4, 0)?, get16(view.l4, 2)?, flags)
            }
            L4Kind::Udp => {
                view.l4.get(..UDP_HEADER)?;
                (get16(view.l4, 0)?, get16(view.l4, 2)?, 0)
            }
            L4Kind::Icmp => {
                view.l4.get(..ECHO_HEADER)?;
                let id = get16(view.l4, 4)?;
                match (view.dst, view.l4.first()?) {
                    (IpAddr::V4(_), 8) | (IpAddr::V6(_), 128) => (id, 0, 0),
                    (IpAddr::V4(_), 0) | (IpAddr::V6(_), 129) => (0, id, 0),
                    _ => return None,
                }
            }
        };
        Some(Ends {
            kind: view.kind,
            src: SocketAddr::new(view.src, src),
            dst: SocketAddr::new(view.dst, dst),
            l4,
            flags,
        })
    }

    pub fn has(&self, flag: u8) -> bool {
        self.flags & flag != 0
    }
}

/// The packet an ICMP error quotes, which is usually cut short.
pub(super) struct Quoted {
    pub kind: L4Kind,
    pub src: SocketAddr,
    pub dst: SocketAddr,
    /// Where its transport header starts, from its own start.
    pub l4: usize,
}

impl Quoted {
    pub fn parse(packet: &[u8]) -> Option<Self> {
        let address = |at: usize, len: usize| -> Option<IpAddr> {
            let bytes = packet.get(at..at + len)?;
            match len {
                4 => Some(IpAddr::from(<[u8; 4]>::try_from(bytes).ok()?)),
                _ => Some(IpAddr::from(<[u8; 16]>::try_from(bytes).ok()?)),
            }
        };
        let (proto, l4, src, dst) = match packet.first()? >> 4 {
            4 => {
                let header = usize::from(packet.first()? & 0x0f) * 4;
                if header < IPV4_HEADER || get16(packet, 6)? & 0x1fff != 0 {
                    return None;
                }
                (*packet.get(9)?, header, address(12, 4)?, address(16, 4)?)
            }
            6 => (
                *packet.get(6)?,
                IPV6_HEADER,
                address(8, 16)?,
                address(24, 16)?,
            ),
            _ => return None,
        };
        let head = packet.get(l4..l4 + 8)?;
        let (kind, from, to) = match proto {
            PROTO_TCP => (L4Kind::Tcp, get16(head, 0)?, get16(head, 2)?),
            PROTO_UDP => (L4Kind::Udp, get16(head, 0)?, get16(head, 2)?),
            PROTO_ICMP if *head.first()? == 8 => (L4Kind::Icmp, get16(head, 4)?, 0),
            PROTO_ICMPV6 if *head.first()? == 128 => (L4Kind::Icmp, get16(head, 4)?, 0),
            _ => return None,
        };
        Some(Quoted {
            kind,
            src: SocketAddr::new(src, from),
            dst: SocketAddr::new(dst, to),
            l4,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Source,
    Destination,
}

/// What replacing `old` with `new` adds to the one's-complement sum over them.
fn change(old: &[u8], new: &[u8]) -> u64 {
    u64::from(finish(sum_bytes(0, old))) + sum_bytes(0, new)
}

/// Whether a transport checksum is there, or only the sum over the pseudo-header, which the
/// kernel or a network card completes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Sum {
    Whole,
    Pseudo,
}

/// Applies `change` to the checksum at `at` (RFC 1624), if the packet reaches that far.
fn adjust(packet: &mut [u8], at: usize, change: u64, sum: Sum) {
    if let Some(old) = get16(packet, at) {
        let new = match sum {
            Sum::Whole => finish(u64::from(!old) + change),
            Sum::Pseudo => fold(u64::from(old) + change),
        };
        let _ = put16(packet, at, new);
    }
}

/// Replaces an address and returns its change of the pseudo-header sum.
pub(super) fn set_address(packet: &mut [u8], side: Side, new: IpAddr) -> Option<u64> {
    let mut octets = [0; 16];
    let (at, len) = match new {
        IpAddr::V4(ip) => {
            put(&mut octets, 0, &ip.octets())?;
            (if side == Side::Source { 12 } else { 16 }, 4)
        }
        IpAddr::V6(ip) => {
            octets = ip.octets();
            (if side == Side::Source { 8 } else { 24 }, 16)
        }
    };
    let new = octets.get(..len)?;
    let changed = change(packet.get(at..at + len)?, new);
    put(packet, at, new)?;
    if len == 4 {
        adjust(packet, 10, changed, Sum::Whole);
    }
    Some(changed)
}

/// Replaces one end of a TCP, UDP or echo packet, whose transport header may be cut short.
pub(super) fn set_end(
    packet: &mut [u8],
    l4: usize,
    kind: L4Kind,
    side: Side,
    new: SocketAddr,
    sum: Sum,
) -> Option<()> {
    let address = set_address(packet, side, new.ip())?;
    let (port_at, sum_at) = match (kind, side) {
        (L4Kind::Tcp, Side::Source) => (0, 16),
        (L4Kind::Tcp, Side::Destination) => (2, 16),
        (L4Kind::Udp, Side::Source) => (0, 6),
        (L4Kind::Udp, Side::Destination) => (2, 6),
        (L4Kind::Icmp, _) => (4, 2),
    };
    let old = get16(packet, l4 + port_at)?;
    put16(packet, l4 + port_at, new.port())?;
    let mut changed = match sum {
        Sum::Whole => change(&old.to_be_bytes(), &new.port().to_be_bytes()),
        Sum::Pseudo => 0,
    };
    if kind != L4Kind::Icmp || new.is_ipv6() {
        changed += address;
    }
    let sum_at = l4 + sum_at;
    if kind == L4Kind::Udp && sum == Sum::Whole {
        if get16(packet, sum_at) == Some(0) {
            return Some(());
        }
        adjust(packet, sum_at, changed, sum);
        if get16(packet, sum_at) == Some(0) {
            put16(packet, sum_at, 0xffff)?;
        }
    } else {
        adjust(packet, sum_at, changed, sum);
    }
    Some(())
}

/// Computes the transport checksum anew.
pub(super) fn fill_checksum(
    packet: &mut [u8],
    l4: usize,
    kind: L4Kind,
    src: IpAddr,
    dst: IpAddr,
) -> Option<()> {
    let (proto, at) = match kind {
        L4Kind::Tcp => (PROTO_TCP, 16),
        L4Kind::Udp => (PROTO_UDP, 6),
        L4Kind::Icmp if src.is_ipv4() => (PROTO_ICMP, 2),
        L4Kind::Icmp => (PROTO_ICMPV6, 2),
    };
    let segment = packet.get_mut(l4..)?;
    if kind == L4Kind::Udp && src.is_ipv4() && get16(segment, at)? == 0 {
        return Some(());
    }
    put16(segment, at, 0)?;
    let pseudo = if proto == PROTO_ICMP {
        0
    } else {
        pseudo_header(src, dst, proto, segment.len())
    };
    let mut sum = finish(sum_bytes(pseudo, segment));
    if kind == L4Kind::Udp && sum == 0 {
        sum = 0xffff;
    }
    put16(segment, at, sum)
}

/// Lowers the MSS a SYN announces to `max`.
pub(super) fn clamp_mss(packet: &mut [u8], l4: usize, max: u16, sum: Sum) -> Option<()> {
    let end = l4 + usize::from(packet.get(l4 + 12)? >> 4) * 4;
    let mut at = l4 + TCP_HEADER;
    while at < end {
        match *packet.get(at)? {
            0 => break,
            1 => at += 1,
            2 => {
                let old = get16(packet, at + 2)?;
                if old > max {
                    put16(packet, at + 2, max)?;
                    let (mut old, mut new) = (old.to_be_bytes(), max.to_be_bytes());
                    // The sum runs over 16-bit words from the header's start.
                    if (at - l4) % 2 == 1 {
                        old.reverse();
                        new.reverse();
                    }
                    if sum == Sum::Whole {
                        adjust(packet, l4 + 16, change(&old, &new), sum);
                    }
                }
                break;
            }
            _ => at += usize::from(*packet.get(at + 1)?).max(2),
        }
    }
    Some(())
}

/// Computes the checksum of an IPv4 header anew.
pub(super) fn fill_ip_checksum(packet: &mut [u8]) -> Option<()> {
    let first = *packet.first()?;
    if first >> 4 != 4 {
        return Some(());
    }
    let header = usize::from(first & 0x0f) * 4;
    put16(packet, 10, 0)?;
    let sum = finish(sum_bytes(0, packet.get(..header)?));
    put16(packet, 10, sum)
}

fn set_ip_length(packet: &mut [u8], len: usize) -> Option<()> {
    match packet.first()? >> 4 {
        4 => {
            put16(packet, 2, u16::try_from(len).ok()?)?;
            fill_ip_checksum(packet)
        }
        _ => put16(packet, 4, u16::try_from(len - IPV6_HEADER).ok()?),
    }
}

/// The sequence number that follows a TCP packet.
pub(super) fn sequence_after(packet: &[u8], ends: &Ends) -> Option<u32> {
    let l4 = ends.l4;
    let header = l4 + usize::from(packet.get(l4 + 12)? >> 4) * 4;
    let payload = u32::try_from(packet.len().checked_sub(header)?).ok()?;
    let sequence = u32::from_be_bytes(packet.get(l4 + 4..l4 + 8)?.try_into().ok()?);
    let marks = u32::from(ends.has(FLAG_SYN)) + u32::from(ends.has(FLAG_FIN));
    Some(sequence.wrapping_add(payload).wrapping_add(marks))
}

/// Lets an IPv4 packet be fragmented whatever its sender said.
pub(super) fn allow_fragments(packet: &mut [u8]) -> Option<()> {
    let flags = get16(packet, 6)?;
    if packet.first()? >> 4 == 4 && flags & 0x4000 != 0 {
        put16(packet, 6, flags & !0x4000)?;
        fill_ip_checksum(packet)?;
    }
    Some(())
}

/// Cuts a TCP packet, which a network card may have merged from several, into ones of at most
/// `mtu` bytes.
fn segment_tcp(
    packet: &[u8],
    ends: &Ends,
    mtu: usize,
    out: &mut impl FnMut(&mut [u8]),
) -> Option<()> {
    let l4 = ends.l4;
    let header = l4 + usize::from(packet.get(l4 + 12)? >> 4) * 4;
    let payload = packet.get(header..)?;
    let step = mtu.checked_sub(header).filter(|step| *step > 0)?;
    let sequence = u32::from_be_bytes(packet.get(l4 + 4..l4 + 8)?.try_into().ok()?);
    let id = get16(packet, 4)?;
    let last = payload.len().div_ceil(step).checked_sub(1)?;
    let mut segment = Vec::with_capacity(mtu);
    for (index, chunk) in payload.chunks(step).enumerate() {
        segment.clear();
        segment.extend_from_slice(packet.get(..header)?);
        segment.extend_from_slice(chunk);
        let offset = u32::try_from(index * step).ok()?;
        put(
            &mut segment,
            l4 + 4,
            &sequence.wrapping_add(offset).to_be_bytes(),
        )?;
        let mut flags = *packet.get(l4 + 13)?;
        if index != last {
            flags &= !(FLAG_FIN | FLAG_PSH);
        }
        if index != 0 {
            flags &= !FLAG_CWR;
        }
        put(&mut segment, l4 + 13, &[flags])?;
        if ends.src.is_ipv4() {
            put16(&mut segment, 4, id.wrapping_add(index as u16))?;
        }
        let len = segment.len();
        set_ip_length(&mut segment, len)?;
        fill_checksum(&mut segment, l4, L4Kind::Tcp, ends.src.ip(), ends.dst.ip())?;
        out(&mut segment);
    }
    Some(())
}

/// Why a packet did not fit.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum TooBig {
    /// Its sender must be told the size that fits.
    Refused,
    Malformed,
}

/// Hands `out` the packets of at most `mtu` bytes that carry `packet`.
pub(super) fn fit(
    packet: &mut [u8],
    ends: &Ends,
    mtu: usize,
    ident: u32,
    mut out: impl FnMut(&mut [u8]),
) -> Result<(), TooBig> {
    if packet.len() <= mtu {
        out(packet);
        return Ok(());
    }
    if ends.kind == L4Kind::Tcp && !ends.has(FLAG_SYN) {
        return segment_tcp(packet, ends, mtu, &mut out).ok_or(TooBig::Malformed);
    }
    let refuses = ends.src.is_ipv4() && get16(packet, 6).is_none_or(|flags| flags & 0x4000 != 0);
    if refuses {
        return Err(TooBig::Refused);
    }
    // shortcut: a packet with IP options or extension headers is dropped here, cut those too if
    // anything is seen to send them.
    let plain = if ends.src.is_ipv4() {
        IPV4_HEADER
    } else {
        IPV6_HEADER
    };
    let count = fragment_count(packet, mtu).filter(|_| ends.l4 == plain);
    let count = count.ok_or(TooBig::Malformed)?;
    let mut fragment = vec![0; mtu];
    for index in 0..count {
        let len = write_fragment(packet, mtu, ident, index, &mut fragment);
        let whole = len.and_then(|len| fragment.get_mut(..len));
        out(whole.ok_or(TooBig::Malformed)?);
    }
    Ok(())
}

/// The ICMP error that tells the sender of `packet` that `mtu` is the most that fits.
pub(super) fn too_big(packet: &[u8], ends: &Ends, mtu: usize) -> Option<Vec<u8>> {
    let (from, to) = (ends.dst.ip(), ends.src.ip());
    let v4 = from.is_ipv4();
    let (proto, quote) = if v4 {
        (PROTO_ICMP, ends.l4 + QUOTE_V4)
    } else {
        (PROTO_ICMPV6, QUOTE_V6)
    };
    let quoted = packet.get(..quote.min(packet.len()))?;
    let mut error = vec![0; IPV6_HEADER + ICMP_ERROR_HEADER + quoted.len()];
    let l4 = emit_ip(
        &mut error,
        from,
        to,
        proto,
        ICMP_ERROR_HEADER + quoted.len(),
    )?;
    error.truncate(l4 + ICMP_ERROR_HEADER + quoted.len());
    let mtu = u16::try_from(mtu).ok()?;
    put(&mut error, l4, if v4 { &[3, 4] } else { &[2, 0] })?;
    put16(&mut error, l4 + 6, mtu)?;
    put(&mut error, l4 + ICMP_ERROR_HEADER, quoted)?;
    fill_checksum(&mut error, l4, L4Kind::Icmp, from, to)?;
    Some(error)
}

/// Whether the IP and transport checksums of a whole packet are right.
#[cfg(test)]
pub(super) fn checksums_ok(packet: &[u8]) -> bool {
    use honk_netstack::wire::parse_ip;
    let view = parse_ip(packet).unwrap();
    let proto = match view.kind {
        L4Kind::Tcp => PROTO_TCP,
        L4Kind::Udp => PROTO_UDP,
        L4Kind::Icmp if view.src.is_ipv4() => return fold(sum_bytes(0, view.l4)) == 0xffff,
        L4Kind::Icmp => PROTO_ICMPV6,
    };
    let pseudo = pseudo_header(view.src, view.dst, proto, view.l4.len());
    fold(sum_bytes(pseudo, view.l4)) == 0xffff
}
