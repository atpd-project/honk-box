//! Chrome 159's QUIC ClientHello, written by BoringSSL, the library that Chrome uses.
//!
//! Recorded from Chrome 159.0.8154.112 on Linux. BoringSSL draws the order of the extensions, the
//! keys and the placeholder for an encrypted hello as it does for Chrome.

use std::cell::RefCell;
use std::io;
use std::sync::LazyLock;

use boring::error::ErrorStack;
use boring::ssl::{
    CertificateCompressionAlgorithm, CertificateCompressor, Ssl, SslContext, SslMethod, SslVersion,
};
use foreign_types::ForeignTypeRef as _;
use honk_proto_tsubasa::quic::put_varint;
use rand::RngExt as _;
use rand::seq::SliceRandom as _;

use crate::Error;

/// As over TCP, but with SHA-1 at the end.
const SIGALGS: &str = "ecdsa_secp256r1_sha256:rsa_pss_rsae_sha256:rsa_pkcs1_sha256:\
     ecdsa_secp384r1_sha384:rsa_pss_rsae_sha384:rsa_pkcs1_sha384:\
     rsa_pss_rsae_sha512:rsa_pkcs1_sha512:rsa_pkcs1_sha1";
const GROUPS: &str = "X25519MLKEM768:X25519:P-256:P-384";
/// X25519MLKEM768 and X25519.
const KEY_SHARES: [u16; 2] = [0x11ec, 0x001d];
const ALPN: &[u8] = b"h3";
/// AES-128-GCM, AES-256-GCM and ChaCha20-Poly1305, behind type, length, version, random, an empty
/// session ID and their own length.
const SUITES: [u8; 6] = [0x13, 1, 0x13, 2, 0x13, 3];
const SUITES_AT: usize = 4 + 2 + 32 + 1 + 2;

/// The names of the roots that Chrome asks for, each behind its length.
const TRUST_ANCHORS: [u8; 184] = [
    0x05, 0x82, 0xdf, 0x13, 0x02, 0x01, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x06, 0x05, 0x82, 0xdf, 0x13,
    0x02, 0x0d, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x0e, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x0f, 0x05, 0x82,
    0xdf, 0x13, 0x02, 0x12, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x13, 0x05, 0x82, 0xdf, 0x13, 0x02, 0x14,
    0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x07, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d,
    0x01, 0x08, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x09, 0x08, 0x83, 0x9a, 0x64, 0x8c,
    0x9b, 0x2d, 0x01, 0x0a, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0b, 0x08, 0x83, 0x9a,
    0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0c, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x0d, 0x08,
    0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01, 0x12, 0x08, 0x83, 0x9a, 0x64, 0x8c, 0x9b, 0x2d, 0x01,
    0x13, 0x04, 0xd6, 0x79, 0x09, 0x01, 0x04, 0xd6, 0x79, 0x09, 0x04, 0x04, 0xd6, 0x79, 0x09, 0x05,
    0x04, 0xd6, 0x79, 0x09, 0x06, 0x04, 0xd6, 0x79, 0x09, 0x07, 0x04, 0xd6, 0x79, 0x09, 0x08, 0x04,
    0xd6, 0x79, 0x09, 0x0a, 0x04, 0xd6, 0x79, 0x09, 0x0b, 0x04, 0xd6, 0x79, 0x09, 0x0c, 0x04, 0xd6,
    0x79, 0x09, 0x0d, 0x04, 0xd6, 0x79, 0x09, 0x0f,
];

/// Chrome's transport parameters whose values do not change.
const PARAMETERS: [(u64, &[u8]); 11] = [
    (1, &[0x80, 0, 0x75, 0x30]), // max_idle_timeout
    (3, &[0x45, 0xc0]),          // max_udp_payload_size
    (4, &[0x80, 0xf0, 0, 0]),    // initial_max_data
    (5, &[0x80, 0x60, 0, 0]),    // initial_max_stream_data_bidi_local
    (6, &[0x80, 0x60, 0, 0]),    // initial_max_stream_data_bidi_remote
    (7, &[0x80, 0x60, 0, 0]),    // initial_max_stream_data_uni
    (8, &[0x40, 0x64]),          // initial_max_streams_bidi
    (9, &[0x40, 0x67]),          // initial_max_streams_uni
    (15, &[]),                   // initial_source_connection_id
    (32, &[0x80, 1, 0, 0]),      // max_datagram_frame_size
    (0x3128, b"ORIG"),           // google_connection_options
];
const VERSION_INFORMATION: u64 = 17;

struct Brotli;

impl CertificateCompressor for Brotli {
    const ALGORITHM: CertificateCompressionAlgorithm = CertificateCompressionAlgorithm::BROTLI;
    const CAN_COMPRESS: bool = false;
    const CAN_DECOMPRESS: bool = true;

    /// No certificate ever comes: the handshake ends with the hello.
    fn decompress<W: io::Write>(&self, _input: &[u8], _output: &mut W) -> io::Result<()> {
        Err(io::ErrorKind::Unsupported.into())
    }
}

static CONTEXT: LazyLock<Result<SslContext, ErrorStack>> = LazyLock::new(|| {
    let mut context = SslContext::builder(SslMethod::tls())?;
    context.set_min_proto_version(Some(SslVersion::TLS1_3))?;
    context.set_sigalgs_list(SIGALGS)?;
    context.set_curves_list(GROUPS)?;
    context.add_certificate_compression_algorithm(Brotli)?;
    Ok(context.build())
});

thread_local! {
    /// What BoringSSL wants to send. Nothing waits between its call and the one that reads it.
    static WRITTEN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

unsafe extern "C" fn on_secret(
    _ssl: *mut boring_sys::SSL,
    _level: boring_sys::ssl_encryption_level_t,
    _cipher: *const boring_sys::SSL_CIPHER,
    _secret: *const u8,
    _len: usize,
) -> i32 {
    1
}

unsafe extern "C" fn on_handshake_data(
    _ssl: *mut boring_sys::SSL,
    _level: boring_sys::ssl_encryption_level_t,
    data: *const u8,
    len: usize,
) -> i32 {
    // SAFETY: BoringSSL passes `len` readable bytes, valid during the call.
    let data = unsafe { std::slice::from_raw_parts(data, len) };
    WRITTEN.with_borrow_mut(|written| written.extend_from_slice(data));
    1
}

unsafe extern "C" fn on_flush(_ssl: *mut boring_sys::SSL) -> i32 {
    1
}

unsafe extern "C" fn on_alert(
    _ssl: *mut boring_sys::SSL,
    _level: boring_sys::ssl_encryption_level_t,
    _alert: u8,
) -> i32 {
    1
}

static QUIC_METHOD: boring_sys::SSL_QUIC_METHOD = boring_sys::SSL_QUIC_METHOD {
    set_read_secret: Some(on_secret),
    set_write_secret: Some(on_secret),
    add_handshake_data: Some(on_handshake_data),
    flush_flight: Some(on_flush),
    send_alert: Some(on_alert),
};

/// A fresh ClientHello to `site`, as Chrome sends it to open an HTTP/3 connection.
pub(crate) fn client_hello(site: &str) -> Result<Vec<u8>, Error> {
    const FAILED: Error = Error::Proto(honk_proto_tsubasa::Error::Crypto(
        "BoringSSL wrote no ClientHello",
    ));
    let context = CONTEXT.as_ref().map_err(|_| FAILED)?;
    let parameters = transport_parameters();
    let configure = || -> Result<Ssl, ErrorStack> {
        let mut ssl = Ssl::new(context)?;
        ssl.set_hostname(site)?;
        ssl.set_alpn_protos(&[&[ALPN.len() as u8], ALPN].concat())?;
        ssl.set_permute_extensions(true);
        ssl.set_enable_ech_grease(true);
        Ok(ssl)
    };
    let ssl = configure().map_err(|_| FAILED)?;
    // SAFETY: `ssl` is alive throughout, BoringSSL copies every buffer given to it here, and
    // `QUIC_METHOD` is static.
    let configured = unsafe {
        let ssl = ssl.as_ptr();
        boring_sys::SSL_set_alps_use_new_codepoint(ssl, 1);
        let configured = [
            boring_sys::SSL_set1_client_key_shares(ssl, KEY_SHARES.as_ptr(), KEY_SHARES.len()),
            boring_sys::SSL_add_application_settings(
                ssl,
                ALPN.as_ptr(),
                ALPN.len(),
                std::ptr::null(),
                0,
            ),
            boring_sys::SSL_set1_requested_trust_anchors(
                ssl,
                TRUST_ANCHORS.as_ptr(),
                TRUST_ANCHORS.len(),
            ),
            boring_sys::SSL_set_quic_method(ssl, &QUIC_METHOD),
            boring_sys::SSL_set_quic_transport_params(ssl, parameters.as_ptr(), parameters.len()),
        ];
        boring_sys::SSL_set_connect_state(ssl);
        // It stops at once, waiting for an answer.
        boring_sys::SSL_do_handshake(ssl);
        configured
    };
    let mut hello = WRITTEN.take();
    if configured != [1; 5] || hello.is_empty() {
        return Err(FAILED);
    }
    // BoringSSL puts ChaCha20 first where AES is slow, and the init needs AES-128 (§8.2).
    (hello.get_mut(SUITES_AT..SUITES_AT + SUITES.len()))
        .ok_or(FAILED)?
        .copy_from_slice(&SUITES);
    Ok(hello)
}

fn transport_parameters() -> Vec<u8> {
    let mut rng = rand::rng();
    // Version 1 is chosen; it and one that exists to be ignored are available, in any order.
    let reserved = rng.random::<u32>() & 0xf0f0_f0f0 | 0x0a0a_0a0a;
    let mut available = [1, reserved];
    available.shuffle(&mut rng);
    let versions = [1, available[0], available[1]]
        .map(u32::to_be_bytes)
        .concat();
    // RFC 9000 §18.1 reserves these numbers for the same purpose.
    let ignored = 27 + 31 * rng.random_range(0..=((1u64 << 62) - 1 - 27) / 31);
    let mut value = vec![0; rng.random_range(0..16)];
    rng.fill(&mut value[..]);

    let mut parameters = PARAMETERS.to_vec();
    parameters.push((VERSION_INFORMATION, &versions));
    parameters.push((ignored, &value));
    parameters.shuffle(&mut rng);
    let mut out = Vec::new();
    for (id, value) in parameters {
        put_varint(&mut out, id);
        put_varint(&mut out, value.len() as u64);
        out.extend_from_slice(value);
    }
    out
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use honk_proto_tsubasa::crypto::{EphemeralKeyPair, MlKem768KeyPair};
    use honk_proto_tsubasa::look::{ClientHello, fill_client_hello};
    use honk_proto_tsubasa::quic::ClientFlight;
    use honk_proto_tsubasa::wire::HelloPayload;

    use super::*;

    fn u16_at(b: &[u8], at: usize) -> usize {
        usize::from(u16::from_be_bytes([b[at], b[at + 1]]))
    }

    /// The hello's extensions in their order.
    fn extensions(hello: &[u8]) -> Vec<(usize, Vec<u8>)> {
        // Type and length, version, random, no session ID, three suites, no compression.
        assert_eq!(hello[38..49], [0, 0, 6, 0x13, 1, 0x13, 2, 0x13, 3, 1, 0]);
        let mut rest = &hello[51..];
        assert_eq!(u16_at(hello, 49), rest.len());
        let mut found = Vec::new();
        while !rest.is_empty() {
            let end = 4 + u16_at(rest, 2);
            found.push((u16_at(rest, 0), rest[4..end].to_vec()));
            rest = &rest[end..];
        }
        found
    }

    #[test]
    fn the_hello_is_chromes() {
        let site = "www.cloudflare.com";
        // What 41 hellos of Chrome 159 had in common.
        let constant: BTreeMap<usize, &[u8]> = BTreeMap::from([
            (0x0000, &b"\x00\x15\x00\x00\x12www.cloudflare.com"[..]),
            (0x000a, &[0, 8, 0x11, 0xec, 0, 0x1d, 0, 0x17, 0, 0x18]),
            (
                0x000d,
                &[0, 18, 4, 3, 8, 4, 4, 1, 5, 3, 8, 5, 5, 1, 8, 6, 6, 1, 2, 1],
            ),
            (0x0010, b"\x00\x03\x02h3"),
            (0x001b, &[2, 0, 2]),
            (0x002b, &[2, 3, 4]),
            (0x002d, &[1, 1]),
            (0x44cd, b"\x00\x03\x02h3"),
        ]);
        let (mut orders, mut payloads) = (BTreeSet::new(), BTreeSet::new());
        for _ in 0..64 {
            let hello = client_hello(site).unwrap();
            let found = extensions(&hello);
            let kinds: Vec<usize> = found.iter().map(|(kind, _)| *kind).collect();
            let found: BTreeMap<usize, Vec<u8>> = found.into_iter().collect();
            let expected: BTreeSet<usize> = (constant.keys().copied())
                .chain([0x0033, 0x0039, 0xca34, 0xfe0d])
                .collect();
            assert_eq!(kinds.iter().copied().collect::<BTreeSet<_>>(), expected);
            assert_eq!(kinds.len(), 12);
            for (kind, body) in &constant {
                assert_eq!(found[kind], *body, "{kind:#x}");
            }
            let shares = &found[&0x0033];
            assert_eq!(shares.len(), 1258);
            assert_eq!(shares[..6], [4, 232, 0x11, 0xec, 4, 0xc0]);
            assert_eq!(shares[1222..1226], [0, 0x1d, 0, 32]);
            assert_eq!(found[&0xca34].len(), 186);
            payloads.insert(u16_at(&found[&0xfe0d], 40));
            orders.insert(kinds);
        }
        assert!(orders.len() > 60, "the order is drawn");
        assert_eq!(payloads, BTreeSet::from([144, 176, 208, 240]));
    }

    fn varint(rest: &mut &[u8]) -> u64 {
        let size = 1 << (rest[0] >> 6);
        let (head, tail) = rest.split_at(size);
        *rest = tail;
        let value = u64::from(head[0] & 0x3f);
        head[1..].iter().fold(value, |n, &b| n << 8 | u64::from(b))
    }

    #[test]
    fn transport_parameters_are_chromes() {
        let (mut orders, mut reserved) = (BTreeSet::new(), BTreeSet::new());
        for _ in 0..200 {
            let all = transport_parameters();
            let mut rest = &all[..];
            let mut found = BTreeMap::new();
            let mut order = Vec::new();
            while !rest.is_empty() {
                let id = varint(&mut rest);
                let len = varint(&mut rest) as usize;
                found.insert(id, rest[..len].to_vec());
                order.push(id % 31);
                rest = &rest[len..];
            }
            assert_eq!(found.len(), 13);
            for (id, value) in PARAMETERS {
                assert_eq!(found.remove(&id).unwrap(), value, "{id}");
            }
            let versions = found.remove(&VERSION_INFORMATION).unwrap();
            assert_eq!(versions[..4], [0, 0, 0, 1]);
            let one = versions[4..].chunks(4).filter(|v| *v == [0, 0, 0, 1]);
            assert_eq!((versions.len(), one.count()), (12, 1));
            let other = versions[4..].chunks(4).find(|v| *v != [0, 0, 0, 1]);
            let other = other.unwrap().to_vec();
            assert!(other.iter().all(|b| b & 0x0f == 0x0a), "{other:?}");
            reserved.insert(other);
            orders.insert(order);
            let (id, value) = found.pop_first().unwrap();
            assert!(id % 31 == 27 && value.len() < 16);
        }
        assert!(orders.len() > 190, "the order is drawn");
        assert!(reserved.len() > 190, "the version is drawn");
    }

    #[test]
    fn the_hello_takes_an_init_and_two_datagrams_for_every_site() {
        let longest = format!("{0}.{0}.{0}.{1}", "a".repeat(63), "b".repeat(61));
        assert_eq!(longest.len(), 253);
        let init = HelloPayload {
            timestamp: 1,
            session_id: None,
            versions: vec![2, 2],
            capabilities: u64::MAX,
            path: None,
            here: None,
            piece: None,
            spare_ports: Vec::new(),
        };
        for site in ["a.b", "www.example.com", &longest] {
            for _ in 0..16 {
                let mut hello = client_hello(site).unwrap();
                let (eph, kem) = (
                    EphemeralKeyPair::generate(),
                    MlKem768KeyPair::generate().unwrap(),
                );
                let ek = kem.encapsulation_key();
                fill_client_hello(&mut hello, &[1; 32], eph.public_bytes(), ek, &init).unwrap();
                let parsed = ClientHello::parse(&hello).unwrap();
                assert_eq!(parsed.open(&[1; 32]).unwrap().capabilities, u64::MAX);
                assert!(ClientFlight::new(hello).is_some(), "{site}");
            }
        }
    }
}
