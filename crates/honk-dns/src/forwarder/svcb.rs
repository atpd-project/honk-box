//! Address hints in HTTPS and SVCB records for a family `strategy` filters out.

use honk_config::dns::DnsStrategy;

use crate::wire::skip_dns_name;

const MANDATORY: u16 = 0;
const IPV4_HINT: u16 = 4;
const IPV6_HINT: u16 = 6;
/// First private-use SvcParamKey; clients ignore keys they do not know.
const FILLER_KEY: u16 = 65280;

pub(crate) fn hide_filtered_address_hints(strategy: &DnsStrategy, qtype: u16, message: &mut [u8]) {
    let hint = match strategy {
        DnsStrategy::Ipv4Only => IPV6_HINT,
        DnsStrategy::Ipv6Only => IPV4_HINT,
        DnsStrategy::PreferIpv4 | DnsStrategy::PreferIpv6 | DnsStrategy::Both => return,
    };
    if is_service_type(qtype) {
        let _ = hide_in_records(message, hint);
    }
}

fn is_service_type(record_type: u16) -> bool {
    matches!(record_type, 64 | 65)
}

fn u16_at(wire: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*wire.get(at)?, *wire.get(at + 1)?]))
}

fn hide_in_records(message: &mut [u8], hint: u16) -> Option<()> {
    let mut cursor = 12;
    for _ in 0..u16_at(message, 4)? {
        skip_dns_name(message, &mut cursor).then_some(())?;
        cursor += 4;
    }
    let records = [6, 8, 10]
        .into_iter()
        .map(|at| u16_at(message, at).map(u32::from))
        .sum::<Option<u32>>()?;
    for _ in 0..records {
        skip_dns_name(message, &mut cursor).then_some(())?;
        let record_type = u16_at(message, cursor)?;
        let rdata = cursor + 10;
        let end = rdata + usize::from(u16_at(message, cursor + 8)?);
        let mut params = rdata + 2;
        if is_service_type(record_type) && skip_dns_name(message.get(..end)?, &mut params) {
            let _ = hide_param(&mut message[params..end], hint);
        }
        cursor = end;
    }
    Some(())
}

/// Turn the hint into a zeroed private-use parameter at the end of the record.
/// Removing its bytes would break every compression pointer to a later name.
fn hide_param(params: &mut [u8], hint: u16) -> Option<()> {
    let mut found = None;
    let mut last_key = 0;
    let mut at = 0;
    while at < params.len() {
        last_key = u16_at(params, at)?;
        let next = at + 4 + usize::from(u16_at(params, at + 2)?);
        if next > params.len() {
            return None;
        }
        // Clients discard a record that lacks a key it lists as mandatory.
        if last_key == MANDATORY
            && params[at + 4..next]
                .as_chunks::<2>()
                .0
                .iter()
                .any(|key| *key == hint.to_be_bytes())
        {
            return None;
        }
        if last_key == hint {
            found = Some(at..next);
        }
        at = next;
    }
    let found = found?;
    // Keys must stay in increasing order.
    let key = last_key.checked_add(1)?.max(FILLER_KEY);
    params[found.start..].rotate_left(found.len());
    let filler = params.len() - found.len();
    params[filler..filler + 2].copy_from_slice(&key.to_be_bytes());
    params[filler + 4..].fill(0);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn param(key: u16, value: &[u8]) -> Vec<u8> {
        let mut wire = key.to_be_bytes().to_vec();
        wire.extend_from_slice(&(value.len() as u16).to_be_bytes());
        wire.extend_from_slice(value);
        wire
    }

    /// An HTTPS answer with `params`, then an A record owned by the question name.
    fn message(params: &[Vec<u8>]) -> Vec<u8> {
        let mut wire = vec![0, 0, 0x81, 0x80, 0, 1, 0, 1, 0, 0, 0, 1];
        wire.extend_from_slice(b"\x01a\x04test\0\0\x41\0\x01");
        let params = params.concat();
        wire.extend_from_slice(b"\xc0\x0c\0\x41\0\x01\0\0\0\x3c");
        wire.extend_from_slice(&(params.len() as u16 + 3).to_be_bytes());
        wire.extend_from_slice(&[0, 1, 0]);
        wire.extend_from_slice(&params);
        wire.extend_from_slice(b"\xc0\x0c\0\x01\0\x01\0\0\0\x3c\0\x04\xc0\0\x02\x01");
        wire
    }

    #[test]
    fn only_strategies_hide_the_other_family_in_place() {
        let alpn = param(1, b"\x02h2");
        let ipv4 = param(IPV4_HINT, &[192, 0, 2, 1]);
        let ech = param(5, b"config");
        let ipv6 = param(IPV6_HINT, &[0x20; 16]);
        let params = [alpn, ipv4, ech, ipv6];
        let [alpn, ipv4, ech, ipv6] = params.clone();
        for (strategy, expected) in [
            (
                DnsStrategy::Ipv4Only,
                [alpn.clone(), ipv4, ech.clone(), param(FILLER_KEY, &[0; 16])],
            ),
            (
                DnsStrategy::Ipv6Only,
                [alpn, ech, ipv6, param(FILLER_KEY, &[0; 4])],
            ),
            (DnsStrategy::PreferIpv4, params.clone()),
            (DnsStrategy::Both, params.clone()),
        ] {
            let mut wire = message(&params);
            hide_filtered_address_hints(&strategy, 65, &mut wire);
            assert_eq!(wire, message(&expected), "{strategy:?}");
        }
    }

    #[test]
    fn malformed_records_are_left_alone() {
        let whole = message(&[param(IPV6_HINT, &[0x20; 16])]);
        for length in 0..whole.len() {
            let mut wire = whole[..length].to_vec();
            hide_filtered_address_hints(&DnsStrategy::Ipv4Only, 65, &mut wire);
            assert_eq!(wire.len(), length);
        }
        let mut overlong = param(IPV6_HINT, &[0x20; 16]);
        overlong[3] = 17;
        let mut wire = message(&[overlong.clone()]);
        hide_filtered_address_hints(&DnsStrategy::Ipv4Only, 65, &mut wire);
        assert_eq!(wire, message(&[overlong]));
    }

    #[test]
    fn a_mandatory_hint_is_left_alone() {
        for (mandatory, hidden) in [(IPV6_HINT, false), (IPV4_HINT, true)] {
            let params = [
                param(MANDATORY, &mandatory.to_be_bytes()),
                param(IPV6_HINT, &[0x20; 16]),
            ];
            let mut wire = message(&params);
            hide_filtered_address_hints(&DnsStrategy::Ipv4Only, 65, &mut wire);
            assert_eq!(wire != message(&params), hidden);
        }
    }
}
