//! The QUIC look (§8): a session that opens like a browser's HTTP/3 connection.
//!
//! The handshake hides in a browser's ClientHello and the answer to it. This is not QUIC's key
//! schedule: what protects a session are the protocol's own keys (§8.1).

use std::collections::VecDeque;
use std::ops::Range;

use aes::Aes128;
use aes::cipher::{BlockCipherEncrypt, KeyInit as _};
use rand::RngExt as _;

use crate::Error;
use crate::crypto::{
    LONG_HEADER_LEN, MLKEM768_CT_LEN, MLKEM768_EK_LEN, NONCE_LEN, PSK_LEN, SHORT_HEADER_LEN,
    TAG_LEN, X25519_KEY_LEN, hkdf_expand, hkdf_expand_parts, open_hybrid_init_payload,
    open_hybrid_response_payload, seal_hybrid_init_payload, seal_hybrid_response_payload,
};
use crate::quic::{
    CID_LEN, ConnectionId, CryptoStream, DATAGRAM_LEN, HeaderKey, InitialKeys, LongKind,
    LongPacket, Reader, handshake_overhead, put_crypto,
};
use crate::wire::HelloPayload;

/// What a client's data packets have in front that plain ones do not.
pub const CLIENT_OVERHEAD: usize = 1 + CID_LEN;
/// The same of a server's.
pub const SERVER_OVERHEAD: usize = 1;

/// How much of the ServerHello's end the Handshake packet repeats.
const TAIL_LEN: usize = 64;
const MASK_LEN: usize = 16;
const MAX_REPLIES: usize = 8;

const CLIENT_HELLO: u8 = 1;
const SERVER_HELLO: u8 = 2;
const TLS_1_2: u16 = 0x0303;
const TLS_1_3: u16 = 0x0304;
/// AES-128-GCM, AES-256-GCM and ChaCha20-Poly1305.
const SUITES: std::ops::RangeInclusive<u16> = 0x1301..=0x1303;
const AES_256_GCM: u16 = 0x1302;
const EXT_VERSIONS: u16 = 43;
const EXT_KEY_SHARE: u16 = 51;
const EXT_ECH: u16 = 0xfe0d;
const HYBRID_GROUP: u16 = 0x11ec;
const X25519_GROUP: u16 = 0x001d;
/// The lengths that a browser's placeholder for an encrypted hello has.
const ECH_PAYLOADS: [usize; 4] = [144, 176, 208, 240];
/// HKDF-SHA256 and AES-128-GCM, as HPKE numbers them.
const ECH_KDF: u16 = 1;
const ECH_AEAD: u16 = 1;

/// The fields of a ClientHello that the handshake uses, by where they are.
struct HelloFields {
    suite: u16,
    share: Range<usize>,
    ech_aead: Range<usize>,
    payload: Range<usize>,
}

fn find_fields(hello: &[u8]) -> Option<HelloFields> {
    let range = |part: &[u8]| {
        let at = part.as_ptr() as usize - hello.as_ptr() as usize;
        at..at + part.len()
    };
    let mut r = Reader(hello);
    let (kind, len) = (r.u8()?, r.take(3)?);
    let len = u32::from_be_bytes([0, len[0], len[1], len[2]]) as usize;
    if kind != CLIENT_HELLO || len != r.0.len() || r.u16()? != TLS_1_2 {
        return None;
    }
    r.take(32)?;
    if !r.vec8()?.is_empty() {
        return None; // RFC 9001 §8.4
    }
    let suite = (r.vec16()?.as_chunks::<2>().0.iter())
        .map(|s| u16::from_be_bytes(*s))
        .find(|s| SUITES.contains(s))?;
    r.vec8()?;
    let mut extensions = Reader(r.vec16()?);
    if !r.0.is_empty() {
        return None;
    }

    let (mut share, mut ech, mut classical, mut tls_1_3) = (None, None, false, false);
    while !extensions.0.is_empty() {
        let (kind, mut body) = (extensions.u16()?, Reader(extensions.vec16()?));
        match kind {
            EXT_VERSIONS => {
                let versions = body.vec8()?;
                tls_1_3 = (versions.as_chunks::<2>().0).contains(&TLS_1_3.to_be_bytes());
            }
            EXT_KEY_SHARE => {
                let mut shares = Reader(body.vec16()?);
                while !shares.0.is_empty() {
                    let (group, key) = (shares.u16()?, shares.vec16()?);
                    match group {
                        HYBRID_GROUP => share = Some(key),
                        X25519_GROUP => classical = key.len() == X25519_KEY_LEN,
                        _ => {}
                    }
                }
            }
            EXT_ECH if ech.is_none() => {
                let outer = body.u8()? == 0 && body.u16()? == ECH_KDF;
                let aead = body.take(2)?;
                body.u8()?; // the configuration's number
                let key = body.vec16()?;
                let payload = body.vec16()?;
                if !outer || key.len() != X25519_KEY_LEN {
                    return None;
                }
                ech = Some((aead, payload));
            }
            _ => {}
        }
    }
    let share = share.filter(|key| key.len() == MLKEM768_EK_LEN + X25519_KEY_LEN)?;
    let (aead, payload) = ech.filter(|(_, p)| ECH_PAYLOADS.contains(&p.len()))?;
    (classical && tls_1_3).then(|| HelloFields {
        suite,
        share: range(share),
        ech_aead: range(aead),
        payload: range(payload),
    })
}

/// Put a handshake-init in a browser's ClientHello. Nothing of its length changes.
pub fn fill_client_hello(
    hello: &mut [u8],
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    ek: &[u8; MLKEM768_EK_LEN],
    init: &HelloPayload,
) -> Result<(), Error> {
    let fields = find_fields(hello).ok_or(Error::Malformed("not a browser's ClientHello"))?;
    let plain = init.encode(fields.payload.len() - NONCE_LEN - TAG_LEN)?;
    let nonce = rand::rng().random();
    let sealed = seal_hybrid_init_payload(psk, eph_c, ek, &nonce, &plain)?;
    if sealed.len() != fields.payload.len() {
        return Err(Error::Malformed("handshake init too long for the hello"));
    }
    let (kem, classical) = hello[fields.share].split_at_mut(MLKEM768_EK_LEN);
    kem.copy_from_slice(ek);
    classical.copy_from_slice(eph_c);
    hello[fields.ech_aead].copy_from_slice(&ECH_AEAD.to_be_bytes());
    hello[fields.payload].copy_from_slice(&sealed);
    Ok(())
}

/// A ClientHello that may have a handshake-init in it.
#[derive(Debug)]
pub struct ClientHello {
    suite: u16,
    pub eph_c: [u8; X25519_KEY_LEN],
    pub ek: [u8; MLKEM768_EK_LEN],
    payload: Vec<u8>,
}

impl ClientHello {
    pub fn parse(hello: &[u8]) -> Option<Self> {
        let fields = find_fields(hello)?;
        if hello[fields.ech_aead] != ECH_AEAD.to_be_bytes() {
            return None;
        }
        let (ek, eph_c) = hello[fields.share].split_at(MLKEM768_EK_LEN);
        Some(Self {
            suite: fields.suite,
            eph_c: eph_c.try_into().ok()?,
            ek: ek.try_into().ok()?,
            payload: hello[fields.payload].to_vec(),
        })
    }

    /// The init, if it was sealed under `psk`.
    pub fn open(&self, psk: &[u8; PSK_LEN]) -> Option<HelloPayload> {
        let plain = open_hybrid_init_payload(psk, &self.eph_c, &self.ek, &self.payload).ok()?;
        HelloPayload::decode(&plain, false, None).ok()
    }

    fn server_hello(&self, eph_s: &[u8], ct: &[u8]) -> Vec<u8> {
        let mut body = TLS_1_2.to_be_bytes().to_vec();
        body.extend_from_slice(&rand::rng().random::<[u8; 32]>());
        body.push(0);
        body.extend_from_slice(&self.suite.to_be_bytes());
        body.push(0);
        let mut share = HYBRID_GROUP.to_be_bytes().to_vec();
        put_vec16(&mut share, &[ct, eph_s].concat());
        let mut extensions = EXT_KEY_SHARE.to_be_bytes().to_vec();
        put_vec16(&mut extensions, &share);
        extensions.extend_from_slice(&EXT_VERSIONS.to_be_bytes());
        put_vec16(&mut extensions, &TLS_1_3.to_be_bytes());
        put_vec16(&mut body, &extensions);
        let mut hello = vec![SERVER_HELLO, 0];
        put_vec16(&mut hello, &body);
        hello
    }

    /// The two datagrams that answer this hello, with the handshake-response in the second.
    ///
    /// `client_dcid` is the connection ID that the client drew, `cid` the one that its data
    /// packets shall carry and `ack` what acknowledges its packets.
    #[allow(clippy::too_many_arguments)]
    pub fn answer(
        &self,
        psk: &[u8; PSK_LEN],
        client_dcid: &[u8],
        cid: &ConnectionId,
        ack: &[u8],
        eph_s: &[u8; X25519_KEY_LEN],
        ct: &[u8; MLKEM768_CT_LEN],
        response: &HelloPayload,
    ) -> Result<[Vec<u8>; 2], Error> {
        let hello = self.server_hello(eph_s, ct);
        let mut frames = ack.to_vec();
        put_crypto(&mut frames, 0, &hello);
        let initial = InitialKeys::server(client_dcid).seal(&[], cid, 0, 1, &frames, DATAGRAM_LEN);

        let room = DATAGRAM_LEN - handshake_overhead(0, CID_LEN) - TAIL_LEN;
        let plain = response.encode(room - NONCE_LEN - TAG_LEN)?;
        let nonce = rand::rng().random();
        let mut body = seal_hybrid_response_payload(psk, &self.eph_c, eph_s, ct, &nonce, &plain)?;
        let mask = tail_mask(psk, &self.eph_c);
        body.extend((hello[hello.len() - TAIL_LEN..].iter().zip(mask)).map(|(b, m)| b ^ m));
        let reply = reply_key(psk, &self.eph_c, eph_s).handshake_packet(&[], cid, 0, &body);
        Ok([initial, reply])
    }
}

fn put_vec16(out: &mut Vec<u8>, data: &[u8]) {
    out.extend_from_slice(&(data.len() as u16).to_be_bytes());
    out.extend_from_slice(data);
}

fn tail_mask(psk: &[u8; PSK_LEN], eph_c: &[u8; X25519_KEY_LEN]) -> [u8; TAIL_LEN] {
    let mut mask = [0; TAIL_LEN];
    hkdf_expand_parts(psk, &[b"tsubasa hello tail|", eph_c], &mut mask)
        .expect("a short HKDF output");
    mask
}

fn reply_key(
    psk: &[u8; PSK_LEN],
    eph_c: &[u8; X25519_KEY_LEN],
    eph_s: &[u8; X25519_KEY_LEN],
) -> HeaderKey {
    let mut key = [0; 16];
    hkdf_expand_parts(psk, &[b"tsubasa handshake hp|", eph_c, eph_s], &mut key)
        .expect("a short HKDF output");
    HeaderKey::new(&key)
}

/// The suite, `ephS` and ciphertext of a ServerHello to a hello without a session ID.
fn parse_server_hello(hello: &[u8]) -> Option<(u16, [u8; X25519_KEY_LEN], [u8; MLKEM768_CT_LEN])> {
    let mut r = Reader(hello);
    if r.take(2)? != [SERVER_HELLO, 0] {
        return None;
    }
    let mut body = Reader(r.vec16()?);
    if !r.0.is_empty() || body.u16()? != TLS_1_2 {
        return None;
    }
    body.take(32)?;
    let session_id = body.vec8()?;
    let suite = body.u16()?;
    let compression = body.u8()?;
    if !session_id.is_empty() || !SUITES.contains(&suite) || compression != 0 {
        return None;
    }
    let mut extensions = Reader(body.vec16()?);
    if !body.0.is_empty() {
        return None;
    }
    let (mut share, mut version) = (None, None);
    while !extensions.0.is_empty() {
        let (kind, value) = (extensions.u16()?, extensions.vec16()?);
        let slot = match kind {
            EXT_KEY_SHARE => &mut share,
            EXT_VERSIONS => &mut version,
            _ => return None,
        };
        if slot.replace(value).is_some() {
            return None;
        }
    }
    let mut share = Reader(share?);
    let (group, key) = (share.u16()?, share.vec16()?);
    if version? != TLS_1_3.to_be_bytes() || group != HYBRID_GROUP || !share.0.is_empty() {
        return None;
    }
    let (ct, eph_s) = key.split_at_checked(MLKEM768_CT_LEN)?;
    Some((suite, eph_s.try_into().ok()?, ct.try_into().ok()?))
}

/// A genuine answer to a client's hello.
#[derive(Debug)]
pub struct Answered {
    pub eph_s: [u8; X25519_KEY_LEN],
    pub ct: [u8; MLKEM768_CT_LEN],
    pub response: HelloPayload,
    /// What a browser sends after such an answer, apart from its acknowledgement.
    pub finish: [Vec<u8>; 2],
    pub server_cid: Vec<u8>,
    pub ack: Vec<u8>,
}

/// Collects a server's answer. Anybody on the path can send packets that look like a part of it,
/// so one that does not fit is passed over and never ends the handshake.
pub struct AnswerCollector {
    psk: [u8; PSK_LEN],
    eph_c: [u8; X25519_KEY_LEN],
    keys: InitialKeys,
    stream: CryptoStream,
    replies: VecDeque<Vec<u8>>,
}

impl AnswerCollector {
    pub fn new(psk: [u8; PSK_LEN], eph_c: [u8; X25519_KEY_LEN], client_dcid: &[u8]) -> Self {
        Self {
            psk,
            eph_c,
            keys: InitialKeys::server(client_dcid),
            stream: CryptoStream::default(),
            replies: VecDeque::new(),
        }
    }

    /// Take a datagram. Returns the answer once it is whole.
    pub fn take(&mut self, mut wire: &[u8]) -> Option<Answered> {
        while let Some((packet, behind)) = LongPacket::parse(wire) {
            wire = behind;
            if !packet.dcid.is_empty() {
                continue;
            }
            match packet.kind {
                LongKind::Initial => {
                    if let Some((frames, number)) = self.keys.open(&packet) {
                        let _ = self.stream.take(&frames, number);
                    }
                }
                // Nothing authenticates the ID, and the packets that answer go to it.
                LongKind::Handshake if packet.scid.len() == CID_LEN => {
                    if self.replies.len() == MAX_REPLIES {
                        self.replies.pop_front();
                    }
                    self.replies.push_back(packet.data.to_vec());
                }
                LongKind::Handshake => {}
            }
        }
        let (begun, missing) = self.stream.message()?;
        if missing > TAIL_LEN {
            return None;
        }
        self.replies.iter().find_map(|reply| {
            let (packet, _) = LongPacket::parse(reply)?;
            let (_, tail) = packet.data.split_last_chunk::<TAIL_LEN>()?;
            let mask = tail_mask(&self.psk, &self.eph_c);
            let rest = (tail.iter().zip(mask)).skip(TAIL_LEN - missing);
            let hello: Vec<u8> = (begun.iter().copied())
                .chain(rest.map(|(b, m)| b ^ m))
                .collect();
            self.finish(&hello, &packet)
        })
    }

    fn finish(&self, hello: &[u8], reply: &LongPacket<'_>) -> Option<Answered> {
        let (suite, eph_s, ct) = parse_server_hello(hello)?;
        let header = reply_key(&self.psk, &self.eph_c, &eph_s);
        let (sealed, _) = header
            .open_handshake(reply, 0)?
            .split_last_chunk::<TAIL_LEN>()?;
        let plain =
            open_hybrid_response_payload(&self.psk, &self.eph_c, &eph_s, &ct, sealed).ok()?;
        let response = HelloPayload::decode(&plain, true, None).ok()?;
        let finished = if suite == AES_256_GCM { 89 } else { 73 };
        let packet = |number, len| {
            let mut body = vec![0; len - handshake_overhead(reply.scid.len(), 0)];
            rand::rng().fill(&mut body[..]);
            header.handshake_packet(reply.scid, &[], number, &body)
        };
        Some(Answered {
            eph_s,
            ct,
            response,
            finish: [packet(0, 39), packet(1, finished)],
            server_cid: reply.scid.to_vec(),
            ack: self.stream.ack(),
        })
    }
}

/// Hides the headers of data packets and names the connection they seem to belong to (§8.4).
#[derive(Clone)]
pub struct LookKey {
    header: Aes128,
    cid: Aes128,
}

impl LookKey {
    pub fn from_psk(psk: &[u8; PSK_LEN]) -> Self {
        let cipher = |label: &[u8]| {
            let mut key = [0; 16];
            hkdf_expand(psk, label, &mut key).expect("a short HKDF output");
            Aes128::new(&key.into())
        };
        Self {
            header: cipher(b"tsubasa quic data hp v1"),
            cid: cipher(b"tsubasa quic data cid v1"),
        }
    }

    /// The connection ID of a client's packets on `path`.
    pub fn connection_id(&self, session_id: u32, path: u8) -> ConnectionId {
        let mut block = [0; 16];
        block[..4].copy_from_slice(&session_id.to_be_bytes());
        block[4] = path;
        self.cid.encrypt_block((&mut block).into());
        *block.first_chunk().expect("16 bytes")
    }

    /// The header of `packet` with its mask put on or taken off.
    fn mask(&self, packet: &[u8], short: bool) -> Option<Vec<u8>> {
        let (header, sealed) = packet.split_at_checked(if short {
            SHORT_HEADER_LEN
        } else {
            LONG_HEADER_LEN
        })?;
        let mut block = *sealed.first_chunk::<MASK_LEN>()?;
        self.header.encrypt_block((&mut block).into());
        Some(header.iter().zip(block).map(|(b, m)| b ^ m).collect())
    }

    /// Put the look on a data packet of §4 (`short`: of §4.2).
    pub fn wrap(&self, packet: &[u8], short: bool, from_client: bool) -> Result<Vec<u8>, Error> {
        let masked = (self.mask(packet, short)).ok_or(Error::Malformed("short data packet"))?;
        let mut out = Vec::with_capacity(packet.len() + CLIENT_OVERHEAD);
        // The fixed bit; the spin bit stays clear, and the others are random.
        out.push(0x40 | rand::rng().random::<u8>() & 0x1f);
        if from_client {
            let sid = u32::from_be_bytes(*packet.first_chunk().expect("a whole header"));
            out.extend_from_slice(&self.connection_id(sid, packet[4] & 0x7f));
        }
        out.extend_from_slice(&masked);
        out.extend_from_slice(&packet[masked.len()..]);
        Ok(out)
    }

    /// Take the look off a data packet. A client's must have the connection ID of its session
    /// and path.
    pub fn unwrap(&self, wire: &[u8], short: bool, from_client: bool) -> Result<Vec<u8>, Error> {
        const BROKEN: Error = Error::Malformed("not a data packet under the QUIC look");
        let first = *wire.first().ok_or(BROKEN)?;
        if first & 0xc0 != 0x40 {
            return Err(BROKEN);
        }
        let (front, packet) = wire
            .split_at_checked(if from_client {
                CLIENT_OVERHEAD
            } else {
                SERVER_OVERHEAD
            })
            .ok_or(BROKEN)?;
        let mut out = self.mask(packet, short).ok_or(BROKEN)?;
        if from_client {
            let sid = u32::from_be_bytes(*out.first_chunk().expect("a whole header"));
            if front[1..] != self.connection_id(sid, out[4] & 0x7f) {
                return Err(Error::SessionMismatch);
            }
        }
        out.extend_from_slice(&packet[out.len()..]);
        Ok(out)
    }
}

/// The connection ID that a client's data packet under the look carries.
#[inline]
pub fn data_connection_id(wire: &[u8]) -> Option<&ConnectionId> {
    let (&first, rest) = wire.split_first()?;
    (first & 0xc0 == 0x40).then(|| rest.first_chunk())?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::{EphemeralKeyPair, MlKem768KeyPair, mlkem768_encapsulate};
    use crate::quic::ClientFlight;

    const PSK: [u8; PSK_LEN] = [7; PSK_LEN];

    fn extension(kind: u16, body: &[u8]) -> Vec<u8> {
        let mut out = kind.to_be_bytes().to_vec();
        put_vec16(&mut out, body);
        out
    }

    /// A hello with the fields that matter and as long as Chrome's.
    fn empty_hello(payload: usize, aead: u16) -> Vec<u8> {
        let mut shares = extension(HYBRID_GROUP, &[0; 1216]);
        shares.extend(extension(X25519_GROUP, &[3; 32]));
        let mut key_share = Vec::new();
        put_vec16(&mut key_share, &shares);
        let mut ech = vec![0, 0, 1];
        ech.extend_from_slice(&aead.to_be_bytes());
        ech.push(9);
        put_vec16(&mut ech, &[4; 32]);
        put_vec16(&mut ech, &vec![5; payload]);
        let extensions = [
            extension(0x39, &[1; 300]),
            extension(EXT_KEY_SHARE, &key_share),
            extension(EXT_ECH, &ech),
            extension(EXT_VERSIONS, &[2, 3, 4]),
        ]
        .concat();
        let mut body = vec![3, 3];
        body.extend_from_slice(&[6; 32]);
        body.extend_from_slice(&[0, 0, 6, 0x13, 1, 0x13, 2, 0x13, 3, 1, 0]);
        put_vec16(&mut body, &extensions);
        let mut hello = vec![CLIENT_HELLO, 0];
        put_vec16(&mut hello, &body);
        hello
    }

    fn payload(session_id: Option<u32>) -> HelloPayload {
        HelloPayload {
            timestamp: 1_800_000_000,
            session_id,
            versions: vec![2],
            capabilities: 0x1_0009,
            path: None,
            here: None,
            piece: None,
            spare_ports: Vec::new(),
        }
    }

    struct Exchange {
        eph: EphemeralKeyPair,
        kem: MlKem768KeyPair,
        hello: Vec<u8>,
        dcid: ConnectionId,
        answer: [Vec<u8>; 2],
        secret: [u8; 32],
    }

    const CID: ConnectionId = [8; CID_LEN];

    fn exchange() -> Exchange {
        exchange_with(&[2, 2, 0, 0, 1])
    }

    fn exchange_with(ack: &[u8]) -> Exchange {
        let (eph, kem) = (
            EphemeralKeyPair::generate(),
            MlKem768KeyPair::generate().unwrap(),
        );
        let mut hello = empty_hello(176, 3);
        let ek = kem.encapsulation_key();
        fill_client_hello(&mut hello, &PSK, eph.public_bytes(), ek, &payload(None)).unwrap();
        let client = ClientHello::parse(&hello).unwrap();
        let (ct, secret) = mlkem768_encapsulate(&client.ek).unwrap();
        let eph_s = EphemeralKeyPair::generate();
        let flight = ClientFlight::new(hello.clone()).unwrap();
        let answer = client
            .answer(
                &PSK,
                &flight.dcid,
                &CID,
                ack,
                eph_s.public_bytes(),
                &ct,
                &payload(Some(77)),
            )
            .unwrap();
        Exchange {
            eph,
            kem,
            hello,
            dcid: flight.dcid,
            answer,
            secret,
        }
    }

    impl Exchange {
        fn collector(&self, psk: [u8; PSK_LEN]) -> AnswerCollector {
            AnswerCollector::new(psk, *self.eph.public_bytes(), &self.dcid)
        }

        fn check(&self, answered: &Answered) {
            assert_eq!(answered.response, payload(Some(77)));
            assert_eq!(self.kem.decapsulate(&answered.ct).unwrap(), self.secret);
            assert_eq!(answered.server_cid, CID);
            let sizes = answered.finish.each_ref().map(Vec::len);
            assert_eq!(sizes, [39, 73]);
        }
    }

    #[test]
    fn an_init_goes_in_a_hello_of_every_length() {
        for size in ECH_PAYLOADS {
            let (eph, kem) = (
                EphemeralKeyPair::generate(),
                MlKem768KeyPair::generate().unwrap(),
            );
            let empty = empty_hello(size, 3);
            let mut hello = empty.clone();
            assert!(ClientHello::parse(&hello).is_none(), "ChaCha20 as the AEAD");
            let ek = kem.encapsulation_key();
            fill_client_hello(&mut hello, &PSK, eph.public_bytes(), ek, &payload(None)).unwrap();
            assert_eq!(hello.len(), empty.len());
            let changed = (hello.iter().zip(&empty)).filter(|(a, b)| a != b).count();
            assert!(
                changed <= 1216 + size + 2,
                "nothing but the three fields changes"
            );

            let parsed = ClientHello::parse(&hello).unwrap();
            assert_eq!(parsed.open(&PSK), Some(payload(None)));
            assert_eq!(parsed.open(&[8; PSK_LEN]), None);
            assert_eq!((&parsed.eph_c, &parsed.ek), (eph.public_bytes(), ek));
        }
    }

    #[test]
    fn hellos_without_a_place_for_an_init_are_a_strangers() {
        assert!(ClientHello::parse(&empty_hello(160, 1)).is_none());
        let hello = empty_hello(176, 1);
        assert!(ClientHello::parse(&hello).is_some());
        for len in 0..hello.len() {
            assert!(ClientHello::parse(&hello[..len]).is_none(), "{len}");
        }
        let mut session_id = [&hello[..38], &[1, 9], &hello[39..]].concat();
        let len = (session_id.len() - 4) as u16;
        session_id[2..4].copy_from_slice(&len.to_be_bytes());
        assert!(ClientHello::parse(&session_id).is_none());
        // No hybrid share, no X25519 share, no TLS 1.3.
        for (field, at) in [
            (&[0x11, 0xec][..], 0),
            (&[0, 0x1d, 0, 32, 3], 0),
            (&[0, 43, 0, 3, 2, 3, 4], 6),
        ] {
            let mut other = hello.clone();
            let found = other.windows(field.len()).position(|w| w == field).unwrap();
            other[found + at] ^= 1;
            assert!(ClientHello::parse(&other).is_none(), "{field:?}");
        }
    }

    #[test]
    fn an_answer_is_read_in_any_order() {
        let x = exchange();
        for order in [[0, 1], [1, 0]] {
            let mut collector = x.collector(PSK);
            assert!(collector.take(&x.answer[order[0]]).is_none());
            x.check(&collector.take(&x.answer[order[1]]).unwrap());
        }
        for datagram in &x.answer {
            assert_eq!(datagram.len(), DATAGRAM_LEN);
        }
        assert_eq!(ClientHello::parse(&x.hello).unwrap().suite, 0x1301);

        // Packets with scattered numbers, which anybody can send, leave the answer whole.
        let mut stream = CryptoStream::default();
        for number in 0..30 {
            stream.take(&[1], number << 27).unwrap();
        }
        let x2 = exchange_with(&stream.ack());
        let mut collector = x2.collector(PSK);
        assert!(collector.take(&x2.answer[0]).is_none());
        x2.check(&collector.take(&x2.answer[1]).unwrap());

        // The same reply with a connection ID of 20 bytes.
        let reply = &x.answer[1];
        let longer = [&reply[..6], &[20], &[0; 12], &reply[7..]].concat();
        assert!(LongPacket::parse(&longer).is_some());
        let mut collector = x.collector(PSK);
        assert!(collector.take(&longer).is_none());
        assert!(collector.take(&x.answer[0]).is_none());
        x.check(&collector.take(reply).unwrap());

        let mut stranger = x.collector([8; PSK_LEN]);
        assert!(x.answer.iter().all(|d| stranger.take(d).is_none()));
    }

    #[test]
    fn the_end_of_the_server_hello_may_be_missing() {
        let x = exchange();
        let keys = InitialKeys::server(&x.dcid);
        let (packet, _) = LongPacket::parse(&x.answer[0]).unwrap();
        let mut whole = CryptoStream::default();
        whole.take(&keys.open(&packet).unwrap().0, 0).unwrap();
        let (hello, 0) = whole.message().unwrap() else {
            panic!("a whole hello");
        };
        for (missing, enough) in [(1, true), (TAIL_LEN, true), (TAIL_LEN + 1, false)] {
            let mut frames = Vec::new();
            put_crypto(&mut frames, 0, &hello[..hello.len() - missing]);
            let initial = keys.seal(&[], &CID, 0, 1, &frames, DATAGRAM_LEN);
            let mut collector = x.collector(PSK);
            assert!(collector.take(&initial).is_none());
            let answered = collector.take(&x.answer[1]);
            assert_eq!(answered.is_some(), enough, "{missing}");
        }
    }

    #[test]
    fn a_forged_answer_does_not_end_the_handshake() {
        let (x, other) = (exchange(), exchange());
        let keys = InitialKeys::server(&x.dcid);
        let client = ClientHello::parse(&x.hello).unwrap();
        let mut frames = Vec::new();
        put_crypto(
            &mut frames,
            0,
            &client.server_hello(&[1; 32], &[2; MLKEM768_CT_LEN]),
        );
        let forged = keys.seal(&[], &CID, 0, 1, &frames, DATAGRAM_LEN);
        let mut collector = x.collector(PSK);
        for datagram in [&forged, &other.answer[1], &x.answer[1]] {
            assert!(collector.take(datagram).is_none());
        }
        for _ in 0..MAX_REPLIES {
            assert!(collector.take(&other.answer[1]).is_none());
        }
        assert!(
            collector.take(&x.answer[0]).is_none(),
            "others took its place"
        );
        x.check(&collector.take(&x.answer[1]).unwrap());
    }

    #[test]
    fn a_client_finishes_as_long_as_its_suite_needs() {
        let mut x = exchange();
        let mut client = ClientHello::parse(&x.hello).unwrap();
        client.suite = AES_256_GCM;
        let (ct, _) = mlkem768_encapsulate(&client.ek).unwrap();
        let eph_s = EphemeralKeyPair::generate();
        x.answer = client
            .answer(
                &PSK,
                &x.dcid,
                &CID,
                &[],
                eph_s.public_bytes(),
                &ct,
                &payload(Some(1)),
            )
            .unwrap();
        let mut collector = x.collector(PSK);
        assert!(collector.take(&x.answer[0]).is_none());
        let answered = collector.take(&x.answer[1]).unwrap();
        assert_eq!(answered.finish.map(|d| d.len()), [39, 89]);
    }

    #[test]
    fn a_server_hello_has_to_be_one_that_a_client_accepts() {
        let client = ClientHello::parse(&empty_hello(144, 1)).unwrap();
        let good = client.server_hello(&[1; 32], &[2; MLKEM768_CT_LEN]);
        assert_eq!(good.len(), 1178, "as long as a real site's");
        assert!(parse_server_hello(&good).is_some());
        // Version, session ID, suite, compression, group and TLS version.
        for (at, value) in [(4, 2), (38, 1), (40, 4), (41, 1), (48, 0x12), (1177, 3)] {
            let mut bad = good.clone();
            assert_ne!(bad[at], value);
            bad[at] = value;
            assert!(parse_server_hello(&bad).is_none(), "{at}");
        }
        let mut twice = [&good[..], &good[1172..]].concat();
        twice[3] += 6;
        twice[43] += 6;
        assert!(parse_server_hello(&twice).is_none(), "an extension twice");
    }

    #[test]
    fn data_packets_look_like_quic_ones() {
        let key = LookKey::from_psk(&PSK);
        for (short, header_len) in [(true, 8), (false, 12)] {
            for from_client in [true, false] {
                let mut packet: Vec<u8> = (0..60).collect();
                packet[4] = 0x83; // the second keys, path 3
                let wire = key.wrap(&packet, short, from_client).unwrap();
                let front = if from_client {
                    CLIENT_OVERHEAD
                } else {
                    SERVER_OVERHEAD
                };
                assert_eq!(wire.len(), packet.len() + front);
                assert_eq!(wire[0] & 0xe0, 0x40);
                assert_ne!(wire[front..front + header_len], packet[..header_len]);
                assert_eq!(wire[front + header_len..], packet[header_len..]);
                assert_eq!(key.unwrap(&wire, short, from_client).unwrap(), packet);
                if from_client {
                    let cid = key.connection_id(0x0001_0203, 3);
                    assert_eq!(data_connection_id(&wire), Some(&cid));
                    assert_ne!(cid, key.connection_id(0x0001_0203, 2));
                    let mut other = wire.clone();
                    other[1] ^= 1;
                    assert!(key.unwrap(&other, short, true).is_err());
                }
                let mut long = wire.clone();
                long[0] |= 0x80;
                assert!(key.unwrap(&long, short, from_client).is_err());
                long[0] &= 0x3f;
                assert!(key.unwrap(&long, short, from_client).is_err());
                for len in 0..front + header_len + MASK_LEN {
                    assert!(key.unwrap(&wire[..len], short, from_client).is_err());
                }
            }
        }
    }
}
