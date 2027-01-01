//! The QUIC version 1 packets that carry a handshake under the QUIC look (§8.2).
//!
//! Only the long-header packets of a browser's first flight and of its answer. Initial packets
//! are protected with keys that anyone can derive (RFC 9001 §5.2), so nothing here is secret.

use aes::Aes128;
use aes::cipher::{BlockCipherEncrypt, KeyInit as _};
use aes_gcm::aead::{Aead, Payload};
use aes_gcm::{Aes128Gcm, Nonce};
use rand::RngExt as _;
use rand::seq::SliceRandom as _;

use crate::crypto::{NONCE_LEN, TAG_LEN, hkdf_expand, hkdf_extract};

/// The length of each datagram of a browser's first flight.
pub const DATAGRAM_LEN: usize = 1250;
/// Smaller datagrams with an Initial packet are not a client's (RFC 9000 §14.1).
pub const MIN_INITIAL_DATAGRAM: usize = 1200;
pub const CID_LEN: usize = 8;
pub type ConnectionId = [u8; CID_LEN];

/// The longest ACK frame for which a ServerHello of this look leaves room.
const MAX_ACK: usize = 33;
/// A hello longer than this is nobody's.
const MAX_CRYPTO: usize = 4096;
const MAX_PACKET_NUMBERS: usize = 32;
const MAX_CID_LEN: usize = 20;
const QUIC_V1: u32 = 1;
const INITIAL: u8 = 0xc0;
const HANDSHAKE: u8 = 0xe0;
const TYPE_MASK: u8 = 0xf0;
const SAMPLE_LEN: usize = 16;
/// A header-protection sample begins as if the packet number had four bytes.
const SAMPLE_AT: usize = 4;
/// RFC 9001 §5.2.
const INITIAL_SALT: [u8; 20] = [
    0x38, 0x76, 0x2c, 0xf7, 0xf5, 0x59, 0x34, 0xb3, 0x4d, 0x17, 0x9a, 0xe6, 0xa4, 0xc8, 0x0c, 0xad,
    0xcc, 0xbb, 0x7f, 0x0a,
];

/// Whether `wire` begins with a long-header packet of QUIC version 1.
#[inline]
pub fn is_long(wire: &[u8]) -> bool {
    wire.len() > 5 && wire[0] & 0xc0 == 0xc0 && wire[1..5] == QUIC_V1.to_be_bytes()
}

/// Reads from the front of a slice.
pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }

    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_be_bytes([b[0], b[1]]))
    }

    /// What a length of one byte precedes.
    pub fn vec8(&mut self) -> Option<&'a [u8]> {
        let n = self.u8()?;
        self.take(n.into())
    }

    /// What a length of two bytes precedes.
    pub fn vec16(&mut self) -> Option<&'a [u8]> {
        let n = self.u16()?;
        self.take(n.into())
    }

    fn varint(&mut self) -> Option<u64> {
        let first = *self.0.first()?;
        let bytes = self.take(1 << (first >> 6))?;
        let value = u64::from(first & 0x3f);
        Some(bytes[1..].iter().fold(value, |v, &b| v << 8 | u64::from(b)))
    }

    fn varint_usize(&mut self) -> Option<usize> {
        usize::try_from(self.varint()?).ok()
    }
}

/// Append a QUIC varint in as few bytes as it needs.
pub fn put_varint(out: &mut Vec<u8>, n: u64) {
    match n {
        0..0x40 => out.push(n as u8),
        0x40..0x4000 => out.extend_from_slice(&(n as u16 | 0x4000).to_be_bytes()),
        0x4000..0x4000_0000 => out.extend_from_slice(&(n as u32 | 0x8000_0000).to_be_bytes()),
        _ => out.extend_from_slice(&(n | 0xc000_0000_0000_0000).to_be_bytes()),
    }
}

/// A key that protects packet headers (RFC 9001 §5.4.3).
pub struct HeaderKey(Aes128);

impl HeaderKey {
    pub fn new(key: &[u8; 16]) -> Self {
        Self(Aes128::new(key.into()))
    }

    fn mask(&self, packet: &[u8], pn_offset: usize) -> [u8; 16] {
        let at = pn_offset + SAMPLE_AT;
        let mut block: [u8; 16] = packet[at..at + SAMPLE_LEN].try_into().expect("16 bytes");
        self.0.encrypt_block((&mut block).into());
        block
    }

    fn protect(&self, packet: &mut [u8], pn_offset: usize, pn_len: usize) {
        let mask = self.mask(packet, pn_offset);
        packet[0] ^= mask[0] & 0x0f;
        for (byte, mask) in packet[pn_offset..pn_offset + pn_len]
            .iter_mut()
            .zip(&mask[1..])
        {
            *byte ^= mask;
        }
    }

    /// The header of `packet` in clear and its packet number.
    fn unprotect(&self, packet: &LongPacket<'_>) -> (Vec<u8>, u64) {
        let mask = self.mask(packet.data, packet.pn_offset);
        let first = packet.data[0] ^ (mask[0] & 0x0f);
        let pn_len = usize::from(first & 3) + 1;
        let mut header = packet.data[..packet.pn_offset + pn_len].to_vec();
        header[0] = first;
        let mut number = 0;
        for (byte, mask) in header[packet.pn_offset..].iter_mut().zip(&mask[1..]) {
            *byte ^= mask;
            number = number << 8 | u64::from(*byte);
        }
        (header, number)
    }

    /// A Handshake packet whose payload is `body`, with a packet number of four bytes.
    pub fn handshake_packet(&self, dcid: &[u8], scid: &[u8], number: u32, body: &[u8]) -> Vec<u8> {
        let mut out = long_header(HANDSHAKE, dcid, scid, 4, 4 + body.len());
        let pn_offset = out.len();
        out.extend_from_slice(&number.to_be_bytes());
        out.extend_from_slice(body);
        self.protect(&mut out, pn_offset, 4);
        out
    }

    /// The payload of a Handshake packet that [`Self::handshake_packet`] made with `number`.
    pub fn open_handshake<'a>(&self, packet: &LongPacket<'a>, number: u32) -> Option<&'a [u8]> {
        let (header, found) = self.unprotect(packet);
        let whole = header.len() == packet.pn_offset + 4;
        (whole && found == u64::from(number)).then(|| &packet.data[header.len()..])
    }
}

/// The length of a Handshake packet without its body.
pub const fn handshake_overhead(dcid: usize, scid: usize) -> usize {
    1 + 4 + 1 + dcid + 1 + scid + 2 + 4
}

fn long_header(kind: u8, dcid: &[u8], scid: &[u8], pn_len: usize, rest: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(DATAGRAM_LEN);
    out.push(kind | (pn_len - 1) as u8);
    out.extend_from_slice(&QUIC_V1.to_be_bytes());
    for cid in [dcid, scid] {
        out.push(cid.len() as u8);
        out.extend_from_slice(cid);
    }
    if kind == INITIAL {
        out.push(0); // no token
    }
    out.extend_from_slice(&(rest as u16 | 0x4000).to_be_bytes());
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LongKind {
    Initial,
    Handshake,
}

/// A long-header packet that is still protected.
#[derive(Debug, Clone, Copy)]
pub struct LongPacket<'a> {
    pub kind: LongKind,
    pub dcid: &'a [u8],
    pub scid: &'a [u8],
    pub data: &'a [u8],
    pn_offset: usize,
}

impl<'a> LongPacket<'a> {
    /// The packet that `wire` begins with, and what is behind it.
    pub fn parse(wire: &'a [u8]) -> Option<(Self, &'a [u8])> {
        let mut r = Reader(wire);
        let kind = match r.u8()? & TYPE_MASK {
            INITIAL => LongKind::Initial,
            HANDSHAKE => LongKind::Handshake,
            _ => return None,
        };
        if r.take(4)? != QUIC_V1.to_be_bytes() {
            return None;
        }
        let (dcid, scid) = (r.vec8()?, r.vec8()?);
        if dcid.len() > MAX_CID_LEN || scid.len() > MAX_CID_LEN {
            return None;
        }
        if kind == LongKind::Initial {
            let token = r.varint_usize()?;
            r.take(token)?;
        }
        let rest = r.varint_usize()?;
        let pn_offset = wire.len() - r.0.len();
        r.take(rest)?;
        if rest < SAMPLE_AT + SAMPLE_LEN {
            return None;
        }
        let (data, behind) = wire.split_at(pn_offset + rest);
        Some((
            Self {
                kind,
                dcid,
                scid,
                data,
                pn_offset,
            },
            behind,
        ))
    }
}

/// The keys of one direction's Initial packets.
pub struct InitialKeys {
    aead: Aes128Gcm,
    iv: [u8; NONCE_LEN],
    header: HeaderKey,
}

impl InitialKeys {
    /// Of the packets a client sends that drew `dcid`.
    pub fn client(dcid: &[u8]) -> Self {
        Self::derive(dcid, "client in")
    }

    /// Of the packets that answer them.
    pub fn server(dcid: &[u8]) -> Self {
        Self::derive(dcid, "server in")
    }

    fn derive(dcid: &[u8], side: &str) -> Self {
        let secret: [u8; 32] = expand_label(&hkdf_extract(&INITIAL_SALT, dcid), side);
        let key: [u8; 16] = expand_label(&secret, "quic key");
        Self {
            aead: Aes128Gcm::new(&key.into()),
            iv: expand_label(&secret, "quic iv"),
            header: HeaderKey::new(&expand_label(&secret, "quic hp")),
        }
    }

    fn nonce(&self, number: u64) -> Nonce<aes_gcm::aead::consts::U12> {
        let mut nonce = self.iv;
        for (byte, n) in nonce[4..].iter_mut().zip(number.to_be_bytes()) {
            *byte ^= n;
        }
        nonce.into()
    }

    /// An Initial packet of `size` bytes, filled up with PADDING behind `frames`.
    ///
    /// `frames` must fit; [`initial_room`] tells how long they may be.
    pub fn seal(
        &self,
        dcid: &[u8],
        scid: &[u8],
        number: u64,
        pn_len: usize,
        frames: &[u8],
        size: usize,
    ) -> Vec<u8> {
        let overhead = size - initial_room(dcid.len() + scid.len(), pn_len, size);
        let rest = size - (overhead - TAG_LEN - pn_len);
        let mut out = long_header(INITIAL, dcid, scid, pn_len, rest);
        let pn_offset = out.len();
        out.extend_from_slice(&number.to_be_bytes()[8 - pn_len..]);
        debug_assert!(frames.len() <= size - overhead);
        let mut plain = frames.to_vec();
        plain.resize(size - overhead, 0);
        let sealed = self
            .aead
            .encrypt(
                &self.nonce(number),
                Payload {
                    msg: &plain,
                    aad: &out,
                },
            )
            .expect("an Initial packet is short");
        out.extend_from_slice(&sealed);
        self.header.protect(&mut out, pn_offset, pn_len);
        out
    }

    /// The frames of an Initial packet and its number.
    pub fn open(&self, packet: &LongPacket<'_>) -> Option<(Vec<u8>, u64)> {
        let (header, number) = self.header.unprotect(packet);
        let payload = Payload {
            msg: packet.data.get(header.len()..)?,
            aad: &header,
        };
        let frames = self.aead.decrypt(&self.nonce(number), payload).ok()?;
        Some((frames, number))
    }
}

/// How many bytes of frames an Initial packet of `size` bytes has room for.
const fn initial_room(cids: usize, pn_len: usize, size: usize) -> usize {
    size - (1 + 4 + 2 + cids + 1 + 2 + pn_len + TAG_LEN)
}

fn expand_label<const N: usize>(secret: &[u8; 32], label: &str) -> [u8; N] {
    let mut info = vec![0, N as u8, (6 + label.len()) as u8];
    info.extend_from_slice(b"tls13 ");
    info.extend_from_slice(label.as_bytes());
    info.push(0);
    let mut out = [0; N];
    hkdf_expand(secret, &info, &mut out).expect("a short HKDF output");
    out
}

/// What has come of the CRYPTO stream of Initial packets, and in which packets.
///
/// Bytes that come again replace the earlier ones: anybody can forge an Initial packet, and a
/// genuine one that arrives later has to win.
pub struct CryptoStream {
    data: Vec<u8>,
    filled: Vec<bool>,
    contiguous: usize,
    numbers: Vec<u64>,
}

impl Default for CryptoStream {
    fn default() -> Self {
        Self {
            data: vec![0; MAX_CRYPTO],
            filled: vec![false; MAX_CRYPTO],
            contiguous: 0,
            numbers: Vec::new(),
        }
    }
}

impl CryptoStream {
    /// Take the frames of packet `number`. `None` if they are not those of an Initial packet.
    pub fn take(&mut self, frames: &[u8], number: u64) -> Option<()> {
        let mut r = Reader(frames);
        while !r.0.is_empty() {
            match r.varint()? {
                0 | 1 => {} // PADDING, PING
                kind @ (2 | 3) => {
                    let (_largest, _delay) = (r.varint()?, r.varint()?);
                    let ranges = r.varint_usize()?;
                    let _first = r.varint()?;
                    for _ in 0..ranges {
                        let (_gap, _length) = (r.varint()?, r.varint()?);
                    }
                    if kind == 3 {
                        let _ecn = (r.varint()?, r.varint()?, r.varint()?);
                    }
                }
                6 => {
                    let (at, len) = (r.varint_usize()?, r.varint_usize()?);
                    let data = r.take(len)?;
                    let end = at.checked_add(len).filter(|&end| end <= MAX_CRYPTO)?;
                    self.data[at..end].copy_from_slice(data);
                    self.filled[at..end].fill(true);
                }
                _ => return None,
            }
        }
        while self.filled.get(self.contiguous) == Some(&true) {
            self.contiguous += 1;
        }
        if !self.numbers.contains(&number) && self.numbers.len() < MAX_PACKET_NUMBERS {
            self.numbers.push(number);
        }
        Some(())
    }

    /// The TLS message that the stream begins with, as far as it has come, and how much of it is
    /// missing.
    pub fn message(&self) -> Option<(&[u8], usize)> {
        let begun = &self.data[..self.contiguous];
        let &[_, a, b, c, ..] = begun else {
            return None;
        };
        let len = 4 + u32::from_be_bytes([0, a, b, c]) as usize;
        Some((
            &begun[..len.min(begun.len())],
            len.saturating_sub(begun.len()),
        ))
    }

    /// An ACK frame for the packets taken, but for the oldest if it would be longer than
    /// [`MAX_ACK`]: who forges packets may choose their numbers.
    pub fn ack(&self) -> Vec<u8> {
        let mut numbers = self.numbers.clone();
        numbers.sort_unstable_by(|a, b| b.cmp(a));
        let Some(&largest) = numbers.first() else {
            return Vec::new();
        };
        let mut ranges = vec![(largest, largest)];
        for &n in &numbers[1..] {
            let (_, low) = ranges.last_mut().expect("one range at least");
            if n + 1 == *low {
                *low = n;
            } else {
                ranges.push((n, n));
            }
        }
        loop {
            let frame = ack_frame(&ranges);
            if frame.len() <= MAX_ACK {
                return frame;
            }
            ranges.pop();
        }
    }
}

/// An ACK frame for `ranges`, the highest first.
fn ack_frame(ranges: &[(u64, u64)]) -> Vec<u8> {
    let (largest, low) = ranges[0];
    let mut out = vec![2];
    put_varint(&mut out, largest);
    put_varint(&mut out, 0);
    put_varint(&mut out, ranges.len() as u64 - 1);
    put_varint(&mut out, largest - low);
    for pair in ranges.windows(2) {
        let (above, (high, low)) = (pair[0].1, pair[1]);
        put_varint(&mut out, above - high - 2);
        put_varint(&mut out, high - low);
    }
    out
}

/// Append a CRYPTO frame.
pub fn put_crypto(out: &mut Vec<u8>, offset: usize, data: &[u8]) {
    out.push(6);
    put_varint(out, offset as u64);
    put_varint(out, data.len() as u64);
    out.extend_from_slice(data);
}

/// A piece of the hello: where it begins and how long it is.
type Piece = (usize, usize);

fn varint_len(n: usize) -> usize {
    match n {
        0..0x40 => 1,
        0x40..0x4000 => 2,
        _ => 4,
    }
}

fn crypto_len((offset, len): Piece) -> usize {
    1 + varint_len(offset) + varint_len(len) + len
}

/// A client's first flight: its ClientHello in two datagrams, as Chrome 159 lays them out.
pub struct ClientFlight {
    pub dcid: ConnectionId,
    keys: InitialKeys,
    hello: Vec<u8>,
    /// How much of the hello's beginning goes with its end.
    front: usize,
    next_number: u64,
}

impl ClientFlight {
    /// `None` if the hello is too long for two datagrams.
    pub fn new(hello: Vec<u8>) -> Option<Self> {
        let mut rng = rand::rng();
        let dcid: ConnectionId = rng.random();
        let flight = Self {
            dcid,
            keys: InitialKeys::client(&dcid),
            hello,
            front: rng.random_range(55..=86),
            next_number: 1,
        };
        let fits = flight.hello.len() > 1000
            && (flight.pieces().iter())
                .all(|p| p.iter().copied().map(crypto_len).sum::<usize>() <= Self::room(2));
        fits.then_some(flight)
    }

    const fn room(pn_len: usize) -> usize {
        initial_room(CID_LEN, pn_len, DATAGRAM_LEN)
    }

    /// What of the hello goes in each packet: its beginning and its end in the first, and what is
    /// between, as much again, in the second.
    fn pieces(&self) -> [Vec<Piece>; 2] {
        let len = self.hello.len();
        let header = crypto_len((len - 1, len)) - len;
        let first = (len + header).div_ceil(2) - header;
        let end = first - self.front;
        [
            vec![(0, self.front), (len - end, end)],
            vec![(self.front, len - first)],
        ]
    }

    /// The hello in new packets. A client that is not answered sends it again.
    pub fn datagrams(&mut self) -> [Vec<u8>; 2] {
        self.pieces().map(|pieces| {
            let number = self.next_number;
            self.next_number += 1;
            let pn_len = if number == 2 { 2 } else { 1 };
            let frames = scatter(&self.hello, pieces, Self::room(pn_len));
            self.keys
                .seal(&self.dcid, &[], number, pn_len, &frames, DATAGRAM_LEN)
        })
    }

    /// The Initial packet with which a browser acknowledges the answer.
    pub fn acknowledge(&mut self, server_cid: &[u8], ack: &[u8]) -> Vec<u8> {
        let number = self.next_number;
        self.next_number += 1;
        (self.keys).seal(server_cid, &[], number, 1, ack, DATAGRAM_LEN)
    }
}

/// The pieces as CRYPTO frames cut into more of them, among PING frames and runs of PADDING, all
/// in a random order, filling `room` bytes.
fn scatter(hello: &[u8], mut pieces: Vec<Piece>, room: usize) -> Vec<u8> {
    let mut rng = rand::rng();
    let mut left = room - pieces.iter().copied().map(crypto_len).sum::<usize>();
    for _ in 0..rng.random_range(2..=10) {
        let i = rng.random_range(0..pieces.len());
        let (at, len) = pieces[i];
        if len < 2 {
            continue;
        }
        let cut = rng.random_range(1..len);
        let (a, b) = ((at, cut), (at + cut, len - cut));
        let more = crypto_len(a) + crypto_len(b) - crypto_len((at, len));
        if more > left {
            break;
        }
        left -= more;
        pieces[i] = a;
        pieces.push(b);
    }
    let mut frames: Vec<Vec<u8>> = (pieces.iter())
        .map(|&(at, len)| {
            let mut frame = Vec::new();
            put_crypto(&mut frame, at, &hello[at..at + len]);
            frame
        })
        .collect();
    let pings = rng.random_range(2..=10).min(left);
    left -= pings;
    frames.extend(std::iter::repeat_n(vec![1], pings));
    for _ in 0..frames.len() {
        let run = rng.random_range(0..=left);
        left -= run;
        frames.push(vec![0; run]);
    }
    frames.push(vec![0; left]);
    frames.shuffle(&mut rng);
    frames.concat()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        let digits: Vec<u8> = text.bytes().filter(u8::is_ascii_hexdigit).collect();
        (digits.chunks(2))
            .map(|d| u8::from_str_radix(std::str::from_utf8(d).unwrap(), 16).unwrap())
            .collect()
    }

    fn open(keys: &InitialKeys, wire: &[u8]) -> (Vec<u8>, u64) {
        keys.open(&LongPacket::parse(wire).unwrap().0).unwrap()
    }

    #[test]
    fn packets_are_those_of_rfc_9001() {
        macro_rules! example {
            ($name:literal) => {
                hex(include_str!(concat!(
                    "../../../honk-router/src/sniff/quic_testdata/",
                    $name
                )))
            };
        }
        let dcid = hex("8394c8f03e515708");
        // A.2 and A.3
        let client = example!("rfc9001_client_initial.hex");
        let keys = InitialKeys::client(&dcid);
        let (frames, number) = open(&keys, &client);
        assert_eq!((frames.len(), number), (1162, 2));
        assert_eq!(keys.seal(&dcid, &[], 2, 4, &frames, client.len()), client);

        let server = example!("rfc9001_server_initial.hex");
        let frames = example!("rfc9001_server_payload.hex");
        let keys = InitialKeys::server(&dcid);
        assert_eq!(open(&keys, &server), (frames.clone(), 1));
        let scid = hex("f067a5502a4262b5");
        assert_eq!(keys.seal(&[], &scid, 1, 2, &frames, server.len()), server);
    }

    #[test]
    fn a_hello_goes_in_two_datagrams_as_chrome_sends_it() {
        for len in [1888, 1893, 1933, 1960, 2244] {
            let hello: Vec<u8> = (0..len - 4).map(|i| i as u8).collect();
            let hello = [
                &[1, 0, (hello.len() >> 8) as u8, hello.len() as u8],
                &hello[..],
            ]
            .concat();
            let mut flight = ClientFlight::new(hello.clone()).unwrap();
            let keys = InitialKeys::client(&flight.dcid);
            let mut next = 1;
            for _ in 0..3 {
                let datagrams = flight.datagrams();
                let mut stream = CryptoStream::default();
                for wire in datagrams.iter().rev() {
                    assert_eq!(wire.len(), DATAGRAM_LEN);
                    let (frames, number) = open(&keys, wire);
                    let (packet, _) = LongPacket::parse(wire).unwrap();
                    let (header, _) = keys.header.unprotect(&packet);
                    let number_len = header.len() - packet.pn_offset;
                    assert_eq!(number_len, if number == 2 { 2 } else { 1 });
                    stream.take(&frames, number).unwrap();
                    if *wire == datagrams[1] {
                        assert!(stream.message().is_none(), "the hello begins in the first");
                    }
                }
                assert_eq!(stream.message(), Some((&hello[..], 0)));
                assert_eq!(stream.ack(), [2, next + 1, 0, 0, 1]);
                next += 2;
            }
            let [first, second] = flight.pieces();
            assert!((55..=86).contains(&first[0].1));
            let (first, second) = (first[0].1 + first[1].1, second[0].1);
            assert!((4..=5).contains(&(second - first)), "{first} {second}");
        }
        assert!(ClientFlight::new(vec![0; 2500]).is_none());
    }

    #[test]
    fn a_hello_lies_among_pings_in_any_order() {
        let hello = [7; 1900];
        let mut first_kinds = [false; 7];
        for _ in 0..200 {
            let frames = scatter(&hello, vec![(0, 900)], 1215);
            assert_eq!(frames.len(), 1215);
            first_kinds[usize::from(frames[0])] = true;
            let (mut r, mut pings) = (Reader(&frames), 0);
            while let Some(kind) = r.u8() {
                match kind {
                    0 => {}
                    1 => pings += 1,
                    _ => {
                        let (_at, len) = (r.varint(), r.varint_usize().unwrap());
                        r.take(len).unwrap();
                    }
                }
            }
            assert!((2..=10).contains(&pings), "{pings}");
        }
        assert_eq!(first_kinds.iter().filter(|&&k| k).count(), 3);
    }

    #[test]
    fn a_later_packet_replaces_what_came_before() {
        let mut stream = CryptoStream::default();
        let genuine = [2, 0, 0, 2, 7, 7];
        for (number, data) in [(0, &[2, 0, 0, 1, 9][..]), (1, &genuine[..])] {
            let mut frames = Vec::new();
            put_crypto(&mut frames, 0, data);
            stream.take(&frames, number).unwrap();
        }
        assert_eq!(stream.message(), Some((&genuine[..], 0)));
    }

    #[test]
    fn frames_that_are_not_an_initial_packets_are_refused() {
        for frames in [
            &[8, 0][..],                     // STREAM
            &[6, 0x5f, 0xff, 2, 1, 1],       // beyond the longest hello
            &[6, 0, 5, 1],                   // cut off
            &[2, 1, 0, 0xff, 0, 0, 0, 0, 0], // more ranges than there are
        ] {
            assert!(CryptoStream::default().take(frames, 0).is_none());
        }
    }

    #[test]
    fn an_ack_names_every_packet_that_came() {
        let mut stream = CryptoStream::default();
        for number in [7, 1, 2, 5, 2] {
            stream.take(&[1], number).unwrap();
        }
        // 7, then a gap of one and 5, then a gap of two and 2 to 1.
        assert_eq!(stream.ack(), [2, 7, 0, 2, 0, 0, 0, 1, 1]);
        for number in 0..1000 {
            stream.take(&[1], number).unwrap();
        }
        assert_eq!(stream.numbers.len(), MAX_PACKET_NUMBERS);
    }

    #[test]
    fn broken_packets_are_not_read() {
        let packet = InitialKeys::client(&[1; 8]).seal(&[1; 8], &[], 1, 1, &[1], DATAGRAM_LEN);
        for len in 0..packet.len() {
            assert!(LongPacket::parse(&packet[..len]).is_none(), "{len}");
        }
        let mut other = packet;
        other[1200] ^= 1;
        let (other, behind) = LongPacket::parse(&other).unwrap();
        assert!(behind.is_empty());
        assert!(InitialKeys::client(&[1; 8]).open(&other).is_none());
    }
}
