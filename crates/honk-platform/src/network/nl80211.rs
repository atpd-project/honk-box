//! The connected Wi-Fi network, asked from the kernel over generic netlink. NetworkManager,
//! wpa_supplicant and Android's own service all end up there.

use std::os::fd::{AsRawFd as _, OwnedFd};

use nix::sys::socket::{
    AddressFamily, MsgFlags, SockFlag, SockProtocol, SockType, recv, send, setsockopt, socket,
    sockopt,
};
use nix::sys::time::{TimeVal, TimeValLike as _};

const NLMSG_HEADER: usize = 16;
const GENL_HEADER: usize = 4;
const NLMSG_ERROR: u16 = 2;
const NLMSG_DONE: u16 = 3;
const NLM_F_REQUEST: u16 = 0x1;
const NLM_F_DUMP: u16 = 0x300;

const GENL_ID_CTRL: u16 = 0x10;
const CTRL_CMD_GETFAMILY: u8 = 3;
const CTRL_ATTR_FAMILY_ID: u16 = 1;
const CTRL_ATTR_FAMILY_NAME: u16 = 2;

const NL80211_CMD_GET_INTERFACE: u8 = 5;
const NL80211_ATTR_IFTYPE: u16 = 5;
const NL80211_ATTR_SSID: u16 = 52;
const NL80211_IFTYPE_STATION: [u8; 4] = 2u32.to_ne_bytes();

pub(super) fn ssid() -> Option<String> {
    let socket = socket(
        AddressFamily::Netlink,
        SockType::Raw,
        SockFlag::SOCK_CLOEXEC,
        SockProtocol::NetlinkGeneric,
    )
    .ok()?;
    setsockopt(&socket, sockopt::ReceiveTimeout, &TimeVal::seconds(1)).ok()?;

    let mut name = vec![12, 0, CTRL_ATTR_FAMILY_NAME as u8, 0];
    name.extend_from_slice(b"nl80211\0");
    let family = request(&socket, GENL_ID_CTRL, 0, CTRL_CMD_GETFAMILY, &name)?;
    let family = attribute(family.first()?, CTRL_ATTR_FAMILY_ID)?;
    let family = u16::from_ne_bytes(family.try_into().ok()?);

    request(&socket, family, NLM_F_DUMP, NL80211_CMD_GET_INTERFACE, &[])?
        .iter()
        .find_map(|interface| station_ssid(interface))
}

/// An access point that this host runs also has an SSID, so only stations count.
fn station_ssid(interface: &[u8]) -> Option<String> {
    if attribute(interface, NL80211_ATTR_IFTYPE)? != NL80211_IFTYPE_STATION {
        return None;
    }
    attribute(interface, NL80211_ATTR_SSID)
        .filter(|ssid| !ssid.is_empty())
        .map(|ssid| String::from_utf8_lossy(ssid).into_owned())
}

/// Sends one command and returns the attributes of every reply; empty when the kernel refuses.
fn request(
    socket: &OwnedFd,
    family: u16,
    flags: u16,
    command: u8,
    attributes: &[u8],
) -> Option<Vec<Vec<u8>>> {
    let length = NLMSG_HEADER + GENL_HEADER + attributes.len();
    let mut message = Vec::with_capacity(length);
    message.extend_from_slice(&(length as u32).to_ne_bytes());
    message.extend_from_slice(&family.to_ne_bytes());
    message.extend_from_slice(&(NLM_F_REQUEST | flags).to_ne_bytes());
    message.extend_from_slice(&[0; 8]);
    message.extend_from_slice(&[command, 1, 0, 0]);
    message.extend_from_slice(attributes);
    send(socket.as_raw_fd(), &message, MsgFlags::empty()).ok()?;

    let mut replies = Vec::new();
    let mut buffer = vec![0; 32 * 1024];
    loop {
        let received = recv(socket.as_raw_fd(), &mut buffer, MsgFlags::empty()).ok()?;
        let mut rest = &buffer[..received];
        while let Some((length, kind)) = message_header(rest) {
            if matches!(kind, NLMSG_ERROR | NLMSG_DONE) {
                return Some(replies);
            }
            replies.push(rest.get(NLMSG_HEADER + GENL_HEADER..length)?.to_vec());
            rest = rest.get(length.next_multiple_of(4)..).unwrap_or_default();
        }
        if flags & NLM_F_DUMP == 0 {
            return Some(replies);
        }
    }
}

fn message_header(bytes: &[u8]) -> Option<(usize, u16)> {
    let length = u32::from_ne_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
    let kind = u16::from_ne_bytes(bytes.get(4..6)?.try_into().ok()?);
    (NLMSG_HEADER..=bytes.len())
        .contains(&length)
        .then_some((length, kind))
}

fn attribute(mut attributes: &[u8], wanted: u16) -> Option<&[u8]> {
    /// The upper two bits are flags.
    const KIND: u16 = 0x3fff;
    loop {
        let length = usize::from(u16::from_ne_bytes(attributes.get(..2)?.try_into().ok()?));
        let kind = u16::from_ne_bytes(attributes.get(2..4)?.try_into().ok()?) & KIND;
        let value = attributes.get(4..length)?;
        if kind == wanted {
            return Some(value);
        }
        attributes = attributes.get(length.next_multiple_of(4)..)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interface(attributes: &[(u16, &[u8])]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (kind, value) in attributes {
            bytes.extend_from_slice(&(value.len() as u16 + 4).to_ne_bytes());
            bytes.extend_from_slice(&kind.to_ne_bytes());
            bytes.extend_from_slice(value);
            bytes.resize(bytes.len().next_multiple_of(4), 0);
        }
        bytes
    }

    #[test]
    fn only_a_connected_station_has_a_network_name() {
        let access_point = 3u32.to_ne_bytes();
        for (attributes, expected) in [
            (
                vec![
                    (4, b"wlan0\0".as_slice()),
                    (NL80211_ATTR_IFTYPE, &NL80211_IFTYPE_STATION),
                    (NL80211_ATTR_SSID, b"Home 5G"),
                ],
                Some("Home 5G"),
            ),
            (
                vec![
                    (NL80211_ATTR_IFTYPE, access_point.as_slice()),
                    (NL80211_ATTR_SSID, b"mine"),
                ],
                None,
            ),
            (
                vec![(NL80211_ATTR_IFTYPE, NL80211_IFTYPE_STATION.as_slice())],
                None,
            ),
        ] {
            assert_eq!(station_ssid(&interface(&attributes)).as_deref(), expected);
        }
    }

    #[test]
    fn malformed_replies_end_the_parse() {
        assert_eq!(attribute(&[0, 0, 5, 0], 5), None);
        assert_eq!(attribute(&[200, 0, 5, 0, 1], 5), None);
        assert_eq!(message_header(&[0; 16]), None);
        assert_eq!(message_header(&[255; 16]), None);
    }
}
