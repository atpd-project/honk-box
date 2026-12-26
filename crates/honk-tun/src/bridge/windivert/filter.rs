//! Compiled WinDivert filters: a list of tests, each naming where to go on success and failure.

use std::ops::RangeInclusive;

use honk_netstack::wire::L4Kind;

const ACCEPT: u16 = 0x7ffe;
const REJECT: u16 = 0x7fff;

const ZERO: u16 = 0;
const INBOUND: u16 = 1;
const ICMP: u16 = 7;
const TCP: u16 = 8;
const UDP: u16 = 9;
const ICMPV6: u16 = 10;
const ICMP_TYPE: u16 = 30;
const ICMPV6_TYPE: u16 = 34;
const TCP_DST_PORT: u16 = 39;
const UDP_DST_PORT: u16 = 54;

const EQUAL: u16 = 0;
const AT_MOST: u16 = 3;
const AT_LEAST: u16 = 5;

/// The driver hooks only the directions and families a filter names: inbound, IPv4 and IPv6.
const INBOUND_BOTH_FAMILIES: u64 = 0x10 | 0x40 | 0x80;

pub(super) struct Filter {
    pub program: Vec<u8>,
    pub flags: u64,
    /// Whether the handle only sends.
    pub send_only: bool,
}

/// A field, how to compare it with a value, and where to go if that holds and if not.
type Test = (u16, u16, u16, u16, u16);

fn compile(tests: &[Test]) -> Vec<u8> {
    let mut program = Vec::with_capacity(tests.len() * 24);
    for (field, compare, value, success, failure) in tests {
        program.extend_from_slice(&(field | compare << 11).to_le_bytes());
        program.extend_from_slice(&success.to_le_bytes());
        program.extend_from_slice(&u32::from(*failure).to_le_bytes());
        program.extend_from_slice(&u32::from(*value).to_le_bytes());
        program.extend_from_slice(&[0; 12]);
    }
    program
}

impl Filter {
    pub fn nothing() -> Self {
        Filter {
            program: compile(&[(ZERO, EQUAL, 0, REJECT, REJECT)]),
            flags: 0,
            send_only: true,
        }
    }

    fn inbound(tests: &[Test]) -> Self {
        Filter {
            program: compile(tests),
            flags: INBOUND_BOTH_FAMILIES,
            send_only: false,
        }
    }

    pub fn ports(kind: L4Kind, ports: &RangeInclusive<u16>) -> Self {
        let (protocol, port) = match kind {
            L4Kind::Udp => (UDP, UDP_DST_PORT),
            _ => (TCP, TCP_DST_PORT),
        };
        Self::inbound(&[
            (INBOUND, EQUAL, 1, 1, REJECT),
            (protocol, EQUAL, 1, 2, REJECT),
            (port, AT_LEAST, *ports.start(), 3, REJECT),
            (port, AT_MOST, *ports.end(), ACCEPT, REJECT),
        ])
    }

    /// Echo replies, and the errors that quote a packet.
    pub fn echo_and_errors() -> Self {
        Self::inbound(&[
            (INBOUND, EQUAL, 1, 1, REJECT),
            (ICMP, EQUAL, 1, 2, 7),
            (ICMP_TYPE, EQUAL, 0, ACCEPT, 3),
            (ICMP_TYPE, EQUAL, 3, ACCEPT, 4),
            (ICMP_TYPE, EQUAL, 4, ACCEPT, 5),
            (ICMP_TYPE, EQUAL, 11, ACCEPT, 6),
            (ICMP_TYPE, EQUAL, 12, ACCEPT, REJECT),
            (ICMPV6, EQUAL, 1, 8, REJECT),
            (ICMPV6_TYPE, EQUAL, 129, ACCEPT, 9),
            (ICMPV6_TYPE, AT_LEAST, 1, 10, REJECT),
            (ICMPV6_TYPE, AT_MOST, 4, ACCEPT, REJECT),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_filter_has_the_drivers_layout() {
        let filter = Filter::ports(L4Kind::Udp, &(40_000..=41_023));
        assert_eq!(filter.program.len(), 4 * 24);
        // udp.DstPort >= 40000, then test 3, else reject.
        let expected = [
            [54, 5 << 3, 3, 0],
            [0xff, 0x7f, 0, 0],
            [0x40, 0x9c, 0, 0],
            [0; 4],
            [0; 4],
            [0; 4],
        ];
        assert_eq!(filter.program[48..72], expected.concat());
        assert_eq!(filter.flags, 0xd0);
    }
}
