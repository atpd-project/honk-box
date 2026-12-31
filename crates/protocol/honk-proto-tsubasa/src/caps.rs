//! Tsubasa v2 protocol version and capability bit definitions (PROTOCOL.md §3.3).

/// Wire protocol version 2 (`v314.03`).
pub const WIRE_VERSION: u8 = 2;

/// Bit 0: Post-quantum ML-KEM-768 exchange (§6 / §3.7).
pub const CAP_PQ: u64 = 1 << 0;
/// Bit 3: Reliable streams carried in stripes (`STREAM` frames).
pub const CAP_STREAM: u64 = 1 << 3;
/// Bit 4: Datagrams carried on streams (requires `CAP_STREAM`).
pub const CAP_DATAGRAM: u64 = 1 << 4;
/// Bit 5: Carried sessions (relay / chain passthrough).
pub const CAP_CARRIED: u64 = 1 << 5;
/// Bit 6: Relay reports hop metrics when queried (§5.7).
pub const CAP_HOPS: u64 = 1 << 6;
/// Bit 7: Stream tally reports with more than 32 stripes (requires `CAP_STREAM`).
pub const CAP_WIDE_TALLY: u64 = 1 << 7;
/// Bit 8: Dedicated stripes for datagrams (`0x10..=0x12`, requires `CAP_STREAM`).
pub const CAP_BRIEF: u64 = 1 << 8;
/// Bit 12: Flows that come back under QUIC look (§8.7).
pub const CAP_BACK: u64 = 1 << 12;
/// Bit 15: Short packet headers (§4.2), short obfuscation (§7.1), short frames (§5.11),
/// and compact stream frames (`0x13`, `0x14`, `0x15`, `0x18..=0x1F`).
pub const CAP_SHORT: u64 = 1 << 15;
/// Bit 16: Responder accepts browser-style ClientHello with distinct X25519 share (§8.2).
pub const CAP_TWO_KEYS: u64 = 1 << 16;
/// Bit 17: Sliding repairs among packets (`SOURCE` / `REPAIR`, §5.12).
pub const CAP_ALONG: u64 = 1 << 17;
/// Bit 18: Keep idle stream sessions alive up to 24h (requires `CAP_STREAM`).
pub const CAP_WAITS: u64 = 1 << 18;
/// Bit 19: Stream datagrams carried in outer `DATA` packets (§5.13, requires `CAP_DATAGRAM`).
pub const CAP_DATAGRAM_PACKET: u64 = 1 << 19;
/// Bit 20: Initiator accepts arbitrarily segmented TLS handshake replies (§9).
pub const CAP_CUT_ANSWERS: u64 = 1 << 20;
/// Bit 21: Peer reports `came` bitmask on `PROBE` packets (§5.3, §5.4).
pub const CAP_PROBED: u64 = 1 << 21;
/// Bit 22: Responder advertises spare ports and per-flow SNI fallback (§8.8).
pub const CAP_ELSEWHERE: u64 = 1 << 22;
/// Bit 23: Responder supports `dns:address:port/name:port` stream targets (§10).
pub const CAP_BY_NAME: u64 = 1 << 23;
/// Bit 24: Support `long piece` handshake field (e.g. 3-piece PQ handshake, §3.7).
pub const CAP_THIRDS: u64 = 1 << 24;
/// Bit 25: Compact `short report` field (`0x05`) in place of full `report` (`0x01`) (§5.3).
pub const CAP_SHORT_REPORT: u64 = 1 << 25;
/// Bit 26: Batched carried datagrams (with `CAP_CARRIED`).
pub const CAP_RUNS: u64 = 1 << 26;
/// Bit 27: Node accepts client datagrams forwarded via another node (§10).
pub const CAP_VIA_OTHER: u64 = 1 << 27;
/// Bit 28: Per-flow packet caps (`flows carry`, §5.9) and TCP returning flows (§8.7).
pub const CAP_FLOWS_CARRY: u64 = 1 << 28;

/// Standard capability set announced by a v2 stream-capable client.
pub const DEFAULT_CLIENT_CAPS: u64 = CAP_PQ
    | CAP_STREAM
    | CAP_DATAGRAM
    | CAP_WIDE_TALLY
    | CAP_BRIEF
    | CAP_SHORT
    | CAP_TWO_KEYS
    | CAP_WAITS
    | CAP_DATAGRAM_PACKET
    | CAP_PROBED
    | CAP_ELSEWHERE
    | CAP_THIRDS
    | CAP_SHORT_REPORT;

/// Compute the capabilities active on a session (intersection of both peers).
#[inline]
pub const fn negotiate_caps(local: u64, peer: u64) -> u64 {
    local & peer
}

/// Select the negotiated wire version from a peer's `[min, max]` range.
#[inline]
pub const fn negotiate_version(min_version: u8, max_version: u8) -> Option<u8> {
    if min_version <= WIRE_VERSION && WIRE_VERSION <= max_version {
        Some(WIRE_VERSION)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_bit_positions() {
        assert_eq!(CAP_PQ, 1 << 0);
        assert_eq!(CAP_STREAM, 1 << 3);
        assert_eq!(CAP_DATAGRAM, 1 << 4);
        assert_eq!(CAP_CARRIED, 1 << 5);
        assert_eq!(CAP_HOPS, 1 << 6);
        assert_eq!(CAP_WIDE_TALLY, 1 << 7);
        assert_eq!(CAP_BRIEF, 1 << 8);
        assert_eq!(CAP_BACK, 1 << 12);
        assert_eq!(CAP_SHORT, 1 << 15);
        assert_eq!(CAP_TWO_KEYS, 1 << 16);
        assert_eq!(CAP_ALONG, 1 << 17);
        assert_eq!(CAP_WAITS, 1 << 18);
        assert_eq!(CAP_DATAGRAM_PACKET, 1 << 19);
        assert_eq!(CAP_CUT_ANSWERS, 1 << 20);
        assert_eq!(CAP_PROBED, 1 << 21);
        assert_eq!(CAP_ELSEWHERE, 1 << 22);
        assert_eq!(CAP_BY_NAME, 1 << 23);
        assert_eq!(CAP_THIRDS, 1 << 24);
        assert_eq!(CAP_SHORT_REPORT, 1 << 25);
        assert_eq!(CAP_RUNS, 1 << 26);
        assert_eq!(CAP_VIA_OTHER, 1 << 27);
        assert_eq!(CAP_FLOWS_CARRY, 1 << 28);
    }

    #[test]
    fn negotiation_helpers() {
        assert_eq!(
            negotiate_caps(CAP_PQ | CAP_SHORT | CAP_STREAM, CAP_SHORT | CAP_ALONG),
            CAP_SHORT
        );
        assert_eq!(negotiate_version(1, 2), Some(WIRE_VERSION));
        assert_eq!(negotiate_version(2, 2), Some(WIRE_VERSION));
        assert_eq!(negotiate_version(1, 1), None);
        assert_eq!(negotiate_version(3, 4), None);
    }
}
