//! TrustTunnel `_udp2` binary multiplexing frame codec.
//!
//! Wire layout (`PROTOCOL.md`):
//! `[Length 4B BE][Src IP 16B][Src Port 2B BE][Dst IP 16B][Dst Port 2B BE][App Name Len 1B][App Name][Payload]`
//!
//! A reply from the endpoint has no app name length and no app name.
//!
//! IPv4 addresses are stored as 12 zero bytes followed by the 4-byte IPv4 octets.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

use bytes::{BufMut, BytesMut};
use thiserror::Error;

/// Fixed metadata size after the 4-byte length prefix and before `app_name`.
pub const UDP_FIXED_HEADER_LEN: usize = 16 + 2 + 16 + 2 + 1;
/// The same without the `app_name` length byte, as in a reply.
const UDP_REPLY_HEADER_LEN: usize = UDP_FIXED_HEADER_LEN - 1;
/// Maximum allowed `app_name` length in bytes.
pub const MAX_APP_NAME_LEN: usize = u8::MAX as usize;
/// Hard ceiling on a single `_udp2` frame body (excluding the 4-byte length prefix).
pub const MAX_UDP_FRAME_LEN: usize = u16::MAX as usize;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CodecError {
    #[error("app_name length {0} exceeds maximum {MAX_APP_NAME_LEN}")]
    AppNameTooLong(usize),
    #[error("UDP frame body length {0} exceeds maximum {MAX_UDP_FRAME_LEN}")]
    FrameTooLarge(usize),
    #[error("UDP frame body length {0} is smaller than fixed header {UDP_FIXED_HEADER_LEN}")]
    FrameTooShort(usize),
    #[error("UDP frame declares app_name length {app_len} beyond body length {body_len}")]
    TruncatedAppName { app_len: usize, body_len: usize },
    #[error("UDP frame app_name is not valid UTF-8")]
    InvalidAppNameUtf8,
}

/// Decoded TrustTunnel `_udp2` datagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UdpPacket {
    pub src: SocketAddr,
    pub dst: SocketAddr,
    pub app_name: String,
    pub payload: Vec<u8>,
}

fn write_ip16(buf: &mut BytesMut, ip: IpAddr) {
    match ip {
        IpAddr::V4(v4) => {
            buf.extend_from_slice(&[0u8; 12]);
            buf.extend_from_slice(&v4.octets());
        }
        IpAddr::V6(v6) => {
            buf.extend_from_slice(&v6.octets());
        }
    }
}

fn read_ip16(raw: &[u8]) -> IpAddr {
    debug_assert_eq!(raw.len(), 16);
    if raw[..12] == [0u8; 12] {
        IpAddr::V4(Ipv4Addr::new(raw[12], raw[13], raw[14], raw[15]))
    } else {
        let mut octets = [0u8; 16];
        octets.copy_from_slice(raw);
        IpAddr::V6(Ipv6Addr::from(octets))
    }
}

fn put_header(
    out: &mut BytesMut,
    src: SocketAddr,
    dst: SocketAddr,
    body_len: usize,
) -> Result<(), CodecError> {
    if body_len > MAX_UDP_FRAME_LEN {
        return Err(CodecError::FrameTooLarge(body_len));
    }
    out.reserve(4 + body_len);
    out.put_u32(body_len as u32);
    write_ip16(out, src.ip());
    out.put_u16(src.port());
    write_ip16(out, dst.ip());
    out.put_u16(dst.port());
    Ok(())
}

/// Encode a datagram from a client to the endpoint into `out`.
pub fn encode_udp_frame(
    src: SocketAddr,
    dst: SocketAddr,
    app_name: &str,
    payload: &[u8],
    out: &mut BytesMut,
) -> Result<(), CodecError> {
    let app_bytes = app_name.as_bytes();
    if app_bytes.len() > MAX_APP_NAME_LEN {
        return Err(CodecError::AppNameTooLong(app_bytes.len()));
    }
    let body_len = UDP_FIXED_HEADER_LEN + app_bytes.len() + payload.len();
    put_header(out, src, dst, body_len)?;
    out.put_u8(app_bytes.len() as u8);
    out.extend_from_slice(app_bytes);
    out.extend_from_slice(payload);
    Ok(())
}

/// Encode a datagram from the endpoint to a client into `out`.
pub fn encode_udp_reply(
    src: SocketAddr,
    dst: SocketAddr,
    payload: &[u8],
    out: &mut BytesMut,
) -> Result<(), CodecError> {
    put_header(out, src, dst, UDP_REPLY_HEADER_LEN + payload.len())?;
    out.extend_from_slice(payload);
    Ok(())
}

/// Decode a single `_udp2` frame body (without the 4-byte length prefix).
pub fn decode_udp_frame(body: &[u8]) -> Result<UdpPacket, CodecError> {
    if body.len() > MAX_UDP_FRAME_LEN {
        return Err(CodecError::FrameTooLarge(body.len()));
    }
    if body.len() < UDP_FIXED_HEADER_LEN {
        return Err(CodecError::FrameTooShort(body.len()));
    }
    let src_ip = read_ip16(&body[0..16]);
    let src_port = u16::from_be_bytes([body[16], body[17]]);
    let dst_ip = read_ip16(&body[18..34]);
    let dst_port = u16::from_be_bytes([body[34], body[35]]);
    let app_len = body[36] as usize;
    let app_end = UDP_FIXED_HEADER_LEN + app_len;
    if app_end > body.len() {
        return Err(CodecError::TruncatedAppName {
            app_len,
            body_len: body.len(),
        });
    }
    let app_name = std::str::from_utf8(&body[UDP_FIXED_HEADER_LEN..app_end])
        .map_err(|_| CodecError::InvalidAppNameUtf8)?
        .to_owned();
    Ok(UdpPacket {
        src: SocketAddr::new(src_ip, src_port),
        dst: SocketAddr::new(dst_ip, dst_port),
        app_name,
        payload: body[app_end..].to_vec(),
    })
}

/// The body of the first length-prefixed frame in `buf`, or `None` when more bytes are needed.
fn first_body(buf: &[u8]) -> Result<Option<&[u8]>, CodecError> {
    if buf.len() < 4 {
        return Ok(None);
    }
    let body_len = u32::from_be_bytes([buf[0], buf[1], buf[2], buf[3]]) as usize;
    if body_len > MAX_UDP_FRAME_LEN {
        return Err(CodecError::FrameTooLarge(body_len));
    }
    Ok(buf.get(4..4 + body_len))
}

/// Try to decode one length-prefixed `_udp2` frame from the start of `buf`.
/// Returns `Ok(None)` when more bytes are needed.
pub fn decode_udp_frame_from(buf: &[u8]) -> Result<Option<(UdpPacket, usize)>, CodecError> {
    let Some(body) = first_body(buf)? else {
        return Ok(None);
    };
    Ok(Some((decode_udp_frame(body)?, 4 + body.len())))
}

/// Who sent a datagram, its payload, and the bytes its frame takes.
pub type UdpReply<'a> = (SocketAddr, &'a [u8], usize);

/// Try to decode one reply of the endpoint from the start of `buf`. Returns `Ok(None)` when
/// more bytes are needed.
pub fn decode_udp_reply_from(buf: &[u8]) -> Result<Option<UdpReply<'_>>, CodecError> {
    let Some(body) = first_body(buf)? else {
        return Ok(None);
    };
    if body.len() < UDP_REPLY_HEADER_LEN {
        return Err(CodecError::FrameTooShort(body.len()));
    }
    let src = SocketAddr::new(
        read_ip16(&body[..16]),
        u16::from_be_bytes([body[16], body[17]]),
    );
    Ok(Some((src, &body[UDP_REPLY_HEADER_LEN..], 4 + body.len())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn udp2_ipv4_and_ipv6_round_trip() {
        let mut buf = BytesMut::new();
        let pkt_v4 = UdpPacket {
            src: "10.0.0.2:53000".parse().unwrap(),
            dst: "1.1.1.1:53".parse().unwrap(),
            app_name: "dns-test".into(),
            payload: b"hello".to_vec(),
        };
        let pkt_v6 = UdpPacket {
            src: "[2001:db8::1]:40000".parse().unwrap(),
            dst: "[2606:4700:4700::1111]:443".parse().unwrap(),
            app_name: String::new(),
            payload: vec![1, 2, 3, 4],
        };
        for pkt in [&pkt_v4, &pkt_v6] {
            encode_udp_frame(pkt.src, pkt.dst, &pkt.app_name, &pkt.payload, &mut buf).unwrap();
        }

        let (dec1, n1) = decode_udp_frame_from(&buf).unwrap().expect("first frame");
        assert_eq!(dec1, pkt_v4);
        let (dec2, n2) = decode_udp_frame_from(&buf[n1..])
            .unwrap()
            .expect("second frame");
        assert_eq!(dec2, pkt_v6);
        assert_eq!(n1 + n2, buf.len());
    }

    /// `PROTOCOL.md` 6.4: a reply does not include the application name field.
    #[test]
    fn udp2_reply_has_no_app_name() {
        let src = "1.1.1.1:53".parse().unwrap();
        let mut buf = BytesMut::new();
        encode_udp_reply(src, "10.0.0.2:53000".parse().unwrap(), b"hi", &mut buf).unwrap();
        let mut wire = vec![0, 0, 0, 38];
        wire.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 53]);
        wire.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 10, 0, 0, 2, 0xcf, 0x08]);
        wire.extend_from_slice(b"hi");
        assert_eq!(&buf[..], &wire[..]);

        assert_eq!(decode_udp_reply_from(&buf[..41]), Ok(None));
        assert_eq!(decode_udp_reply_from(&buf), Ok(Some((src, &b"hi"[..], 42))));
        assert_eq!(
            decode_udp_reply_from(&[0, 0, 0, 1, 9]),
            Err(CodecError::FrameTooShort(1))
        );
    }

    #[test]
    fn udp2_rejects_malformed_and_oversized_frames() {
        assert_eq!(
            decode_udp_frame(&[0u8; UDP_FIXED_HEADER_LEN - 1]),
            Err(CodecError::FrameTooShort(UDP_FIXED_HEADER_LEN - 1))
        );
        let mut trunc = vec![0u8; UDP_FIXED_HEADER_LEN];
        trunc[36] = 10;
        assert!(matches!(
            decode_udp_frame(&trunc),
            Err(CodecError::TruncatedAppName { .. })
        ));
        let mut big = BytesMut::new();
        big.put_u32((MAX_UDP_FRAME_LEN + 1) as u32);
        assert_eq!(
            decode_udp_frame_from(&big),
            Err(CodecError::FrameTooLarge(MAX_UDP_FRAME_LEN + 1))
        );
    }
}
