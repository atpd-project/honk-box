//! Source NAT for the packets that a packet bridge forwards.

use std::io;
use std::net::IpAddr;
use std::os::fd::{AsRawFd, OwnedFd};

use crate::netlink;
use crate::rules::{
    Chain, NFT_CMP_EQ, NFT_REG_1, build_delete_batch, put_batch_begin, put_batch_end,
    put_bitwise_and, put_chain, put_compare, put_ct_state_load, put_expression, put_meta_load,
    put_rule, put_table,
};

const NFT_META_IIFNAME: u32 = 6;
const NFT_META_OIFNAME: u32 = 7;
const NFT_META_NFPROTO: u32 = 15;
const NFTA_PAYLOAD_DREG: u16 = 1;
const NFTA_PAYLOAD_BASE: u16 = 2;
const NFTA_PAYLOAD_OFFSET: u16 = 3;
const NFTA_PAYLOAD_LEN: u16 = 4;
const NFT_PAYLOAD_NETWORK_HEADER: u32 = 1;
const NF_INET_FORWARD: u32 = 2;
const NF_INET_POST_ROUTING: u32 = 4;
/// Where the kernel keeps its own source NAT.
const PRIORITY_SRCNAT: i32 = 100;
const PRIORITY_FILTER: i32 = 0;
const NFTA_IMMEDIATE_DREG: u16 = 1;
const NFTA_IMMEDIATE_DATA: u16 = 2;
const NFTA_DATA_VERDICT: u16 = 2;
const NFTA_VERDICT_CODE: u16 = 1;
const NFT_REG_VERDICT: u32 = 0;
const NF_DROP: u32 = 0;
const NF_CT_STATE_INVALID: u32 = 1;
const IFNAMSIZ: usize = 16;
const POSTROUTING: &str = "postrouting";
const FORWARD: &str = "forward";

/// An `inet` table that is deleted on drop.
pub struct MasqueradeTable {
    socket: OwnedFd,
    name: String,
    sequence: u32,
}

impl MasqueradeTable {
    /// Gives what has one of the `sources` the address of the interface it leaves by, and drops
    /// what would go from the interface `from` to `avoid`. Replaces a table of the same name.
    pub fn install(
        name: &str,
        sources: &[IpAddr],
        from: &str,
        avoid: Option<&str>,
    ) -> io::Result<Self> {
        if [Some(from), avoid]
            .into_iter()
            .flatten()
            .any(|interface| interface.len() >= IFNAMSIZ)
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut table = MasqueradeTable {
            socket: netlink::open_socket(false)?,
            name: name.to_owned(),
            sequence: 0,
        };
        table.delete()?;
        table.sequence += 1;
        let (request, operations) = build_install_batch(table.sequence, name, sources, from, avoid);
        let socket = table.socket.as_raw_fd();
        netlink::send_and_acks(socket, &request, table.sequence, operations)?;
        Ok(table)
    }

    fn delete(&mut self) -> io::Result<()> {
        self.sequence += 1;
        let request = build_delete_batch(self.sequence, &self.name);
        match netlink::send_and_acks(self.socket.as_raw_fd(), &request, self.sequence, 1) {
            Err(error) if error.raw_os_error() == Some(libc::ENOENT) => Ok(()),
            result => result,
        }
    }
}

impl Drop for MasqueradeTable {
    fn drop(&mut self) {
        // The next bridge of this name deletes what stays.
        let _ = self.delete();
    }
}

/// The batch and how many acknowledgements it gets.
fn build_install_batch(
    sequence: u32,
    table: &str,
    sources: &[IpAddr],
    from: &str,
    avoid: Option<&str>,
) -> (Vec<u8>, usize) {
    let mut buffer = Vec::with_capacity(1024);
    put_batch_begin(&mut buffer, sequence);
    put_table(&mut buffer, sequence, table);
    let chain = Chain {
        name: POSTROUTING,
        kind: "nat",
        hook: NF_INET_POST_ROUTING,
        priority: PRIORITY_SRCNAT,
    };
    put_chain(&mut buffer, sequence, table, &chain);
    for source in sources {
        put_rule(&mut buffer, sequence, table, POSTROUTING, |buffer| {
            put_source(buffer, *source);
            put_expression(buffer, "masq", |_| {});
        });
    }
    let chain = Chain {
        name: FORWARD,
        kind: "filter",
        hook: NF_INET_FORWARD,
        priority: PRIORITY_FILTER,
    };
    put_chain(&mut buffer, sequence, table, &chain);
    // The kernel gives these no address, so they would leave with the bridge's own.
    put_rule(&mut buffer, sequence, table, FORWARD, |buffer| {
        put_interface(buffer, NFT_META_IIFNAME, from);
        put_ct_state_load(buffer);
        put_bitwise_and(buffer, NF_CT_STATE_INVALID);
        put_compare(buffer, NFT_CMP_EQ, &NF_CT_STATE_INVALID.to_ne_bytes());
        put_drop(buffer);
    });
    if let Some(avoid) = avoid {
        put_rule(&mut buffer, sequence, table, FORWARD, |buffer| {
            put_interface(buffer, NFT_META_IIFNAME, from);
            put_interface(buffer, NFT_META_OIFNAME, avoid);
            put_drop(buffer);
        });
    }
    put_batch_end(&mut buffer, sequence);
    let operations = 4 + sources.len() + usize::from(avoid.is_some());
    (buffer, operations)
}

/// Not the interface that a packet came in by, which this hook only knows since Linux 5.7.
fn put_source(buffer: &mut Vec<u8>, source: IpAddr) {
    let (family, offset, address) = match source {
        IpAddr::V4(ip) => (libc::NFPROTO_IPV4, 12, ip.octets().to_vec()),
        IpAddr::V6(ip) => (libc::NFPROTO_IPV6, 8, ip.octets().to_vec()),
    };
    put_meta_load(buffer, NFT_META_NFPROTO);
    put_compare(buffer, NFT_CMP_EQ, &[family as u8]);
    put_expression(buffer, "payload", |buffer| {
        netlink::put_attribute_be32(buffer, NFTA_PAYLOAD_DREG, NFT_REG_1);
        netlink::put_attribute_be32(buffer, NFTA_PAYLOAD_BASE, NFT_PAYLOAD_NETWORK_HEADER);
        netlink::put_attribute_be32(buffer, NFTA_PAYLOAD_OFFSET, offset);
        netlink::put_attribute_be32(buffer, NFTA_PAYLOAD_LEN, address.len() as u32);
    });
    put_compare(buffer, NFT_CMP_EQ, &address);
}

fn put_interface(buffer: &mut Vec<u8>, key: u32, name: &str) {
    let mut padded = [0; IFNAMSIZ];
    padded[..name.len()].copy_from_slice(name.as_bytes());
    put_meta_load(buffer, key);
    put_compare(buffer, NFT_CMP_EQ, &padded);
}

fn put_drop(buffer: &mut Vec<u8>) {
    put_expression(buffer, "immediate", |buffer| {
        netlink::put_attribute_be32(buffer, NFTA_IMMEDIATE_DREG, NFT_REG_VERDICT);
        let data = netlink::begin_nested(buffer, NFTA_IMMEDIATE_DATA);
        let verdict = netlink::begin_nested(buffer, NFTA_DATA_VERDICT);
        netlink::put_attribute_be32(buffer, NFTA_VERDICT_CODE, NF_DROP);
        netlink::seal_nested(buffer, verdict);
        netlink::seal_nested(buffer, data);
    });
}

#[cfg(test)]
mod tests {
    use bytes::Bytes;

    use super::*;

    #[test]
    fn a_batch_asks_for_as_many_acknowledgements_as_it_waits_for() {
        let sources = ["192.0.2.3", "2001:db8::3"].map(|ip| ip.parse().unwrap());
        for avoid in [None, Some("tun0")] {
            let (batch, operations) = build_install_batch(7, "honk-bridge-x", &sources, "x", avoid);
            let messages: Vec<_> = netlink::messages(Bytes::from(batch))
                .collect::<Result<_, _>>()
                .unwrap();
            let asked = messages
                .iter()
                .filter(|message| message.flags & netlink::NLM_F_ACK != 0);
            assert_eq!(asked.count(), operations);
            assert_eq!(messages.len(), operations + 2);
        }
    }

    #[test]
    fn a_name_the_kernel_cannot_hold_is_refused() {
        let long = "sixteen-letters!";
        let refused = MasqueradeTable::install("t", &[], long, None)
            .err()
            .unwrap();
        assert_eq!(refused.kind(), io::ErrorKind::InvalidInput);
    }
}
