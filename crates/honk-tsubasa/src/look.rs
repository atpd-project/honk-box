//! Handshakes under the QUIC look (`PROTOCOL.md` §8), at both ends.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use honk_proto_tsubasa::caps::{CAP_PQ, WIRE_VERSION, negotiate_caps};
use honk_proto_tsubasa::crypto::{
    EphemeralKeyPair, MAX_PATHS, MLKEM768_CT_LEN, MLKEM768_EK_LEN, MLKEM768_SS_LEN,
    MlKem768KeyPair, PSK_LEN, Role, derive_pq_keys, derive_session_keys, mlkem768_encapsulate,
};
use honk_proto_tsubasa::look::{
    AnswerCollector, Answered, ClientHello, LookKey, fill_client_hello,
};
use honk_proto_tsubasa::quic::{
    CID_LEN, ClientFlight, ConnectionId, CryptoStream, InitialKeys, LongKind, LongPacket,
    MIN_INITIAL_DATAGRAM,
};
use honk_proto_tsubasa::wire::HelloPayload;
use tokio::net::UdpSocket;
use tokio::time::Instant as TokioInstant;

use crate::Error;
use crate::chrome_hello::client_hello;
use crate::config::{ClientConfig, ObfsMode};
use crate::link::{LinkSession, ServerAuthTable, local_caps, unix_now_secs};
use crate::psk_cache::derive_obfs_key_cached;

const FIRST_RETRY: Duration = Duration::from_millis(300);
/// How long the same hello is sent again. A server knows it for twice as long.
const HELLO_LIFE: Duration = Duration::from_secs(5);

const FLIGHT_LIFE: Duration = Duration::from_secs(10);
const MAX_FLIGHTS: usize = 1024;
/// Datagrams of a hello that is not whole yet. A browser's has two; they may come again.
const MAX_FLIGHT_DATAGRAMS: u32 = 8;
const ANSWER_INTERVAL: Duration = Duration::from_millis(100);
/// How many times the bytes an address has sent it may be sent (RFC 9000 §8.1).
const AMPLIFICATION: usize = 3;
/// How often a second a hello is tried with a password. One try takes about 5 µs.
const TRIES_PER_SECOND: u32 = 20_000;

/// Keys of both ends after the exchange of §8.1.
struct Exchange<'a> {
    psk: &'a [u8; PSK_LEN],
    dh: [u8; 32],
    eph_c: &'a [u8; 32],
    eph_s: &'a [u8; 32],
    ek: &'a [u8; MLKEM768_EK_LEN],
    ct: &'a [u8; MLKEM768_CT_LEN],
    secret: [u8; MLKEM768_SS_LEN],
}

impl Exchange<'_> {
    /// The keys that the session starts under. Nothing is ever sent under the first ones.
    fn keys(&self, version: u8, negotiated_caps: u64) -> ([u8; 32], [u8; 32]) {
        let first = derive_session_keys(
            self.psk,
            &self.dh,
            self.eph_c,
            self.eph_s,
            version,
            negotiated_caps | CAP_PQ,
        );
        let chain = first.chain.expect("the capability is in the set");
        derive_pq_keys(&chain, &self.secret, self.ek, self.ct, true)
    }
}

/// The client's handshake, as a browser opens an HTTP/3 connection to `site`.
pub(crate) async fn client_look_handshake(
    socket: &UdpSocket,
    config: &ClientConfig,
    site: &str,
) -> Result<Box<LinkSession>, Error> {
    if config.paths > 1 || !config.server_ports.is_empty() || !config.also.is_empty() {
        return Err(Error::Config("the QUIC look has one path only"));
    }
    let (psk, _) = derive_obfs_key_cached(config.password.as_bytes());
    let deadline = TokioInstant::now() + config.handshake_timeout;
    while TokioInstant::now() < deadline {
        let until = deadline.min(TokioInstant::now() + HELLO_LIFE);
        if let Some(session) = send_hello(socket, config, site, &psk, until).await? {
            return Ok(session);
        }
    }
    Err(Error::HandshakeTimeout)
}

/// Send one hello, again and again, until it is answered or `until`.
async fn send_hello(
    socket: &UdpSocket,
    config: &ClientConfig,
    site: &str,
    psk: &[u8; PSK_LEN],
    until: TokioInstant,
) -> Result<Option<Box<LinkSession>>, Error> {
    let eph = EphemeralKeyPair::generate();
    let kem = MlKem768KeyPair::generate()?;
    let caps = local_caps(config.pq);
    let init = HelloPayload {
        timestamp: unix_now_secs(),
        session_id: None,
        versions: vec![WIRE_VERSION, WIRE_VERSION],
        capabilities: caps,
        path: None,
        here: None,
        piece: None,
        spare_ports: Vec::new(),
    };
    let mut hello = client_hello(site)?;
    fill_client_hello(
        &mut hello,
        psk,
        eph.public_bytes(),
        kem.encapsulation_key(),
        &init,
    )?;
    let mut flight =
        ClientFlight::new(hello).ok_or(Error::Config("the site's name is too long"))?;
    let mut answer = AnswerCollector::new(*psk, *eph.public_bytes(), &flight.dcid);

    let mut buf = vec![0u8; 4096];
    let mut wait = FIRST_RETRY;
    while TokioInstant::now() < until {
        for datagram in flight.datagrams() {
            socket.send_to(&datagram, config.server_addr).await?;
        }
        let next = until.min(TokioInstant::now() + wait);
        wait *= 2;
        while let Ok(received) = tokio::time::timeout_at(next, socket.recv_from(&mut buf)).await {
            let (n, from) = received?;
            if from != config.server_addr {
                continue;
            }
            let Some(answered) = answer.take(&buf[..n]) else {
                continue;
            };
            let session = client_session(config, psk, &eph, &kem, caps, &answered)?;
            let ack = flight.acknowledge(&answered.server_cid, &answered.ack);
            for datagram in std::iter::once(&ack).chain(&answered.finish) {
                let _ = socket.send_to(datagram, config.server_addr).await;
            }
            tracing::debug!(
                sid = session.session_id,
                peer = %config.server_addr,
                "tsubasa client handshake completed under the QUIC look"
            );
            return Ok(Some(session));
        }
    }
    Ok(None)
}

/// Boxed: a session is large, and every future on the way would have room for its own copies.
fn client_session(
    config: &ClientConfig,
    psk: &[u8; PSK_LEN],
    eph: &EphemeralKeyPair,
    kem: &MlKem768KeyPair,
    caps: u64,
    answered: &Answered,
) -> Result<Box<LinkSession>, Error> {
    let response = &answered.response;
    let session_id = (response.session_id.filter(|&sid| sid != 0))
        .ok_or(Error::HandshakeRefused("server refused handshake"))?;
    if response.versions != [WIRE_VERSION] {
        return Err(Error::HandshakeRefused(
            "server selected unsupported version",
        ));
    }
    let negotiated = negotiate_caps(caps, response.capabilities);
    let keys = Exchange {
        psk,
        dh: eph.diffie_hellman(&answered.eph_s),
        eph_c: eph.public_bytes(),
        eph_s: &answered.eph_s,
        ek: kem.encapsulation_key(),
        ct: &answered.ct,
        secret: kem.decapsulate(&answered.ct)?,
    }
    .keys(WIRE_VERSION, negotiated);
    let (_, obfs_key) = derive_obfs_key_cached(config.password.as_bytes());
    let mut session = Box::new(LinkSession::new(
        session_id,
        Role::Initiator,
        None,
        config.server_addr,
        ObfsMode::None,
        obfs_key,
        negotiated,
        &keys.0,
        &keys.1,
        None,
        config.mtu,
        1,
        Vec::new(),
    )?);
    session.put_on_look(LookKey::from_psk(psk), &keys.0, &keys.1);
    Ok(session)
}

/// A session that a hello made at the server.
pub(crate) struct LookAccepted {
    pub session: LinkSession,
    pub answer: [Vec<u8>; 2],
    /// The connection IDs of the session's paths.
    pub cids: [ConnectionId; MAX_PATHS],
}

impl ServerAuthTable {
    /// Make a session of a hello that one of the passwords sealed, and the answer to it.
    /// Anything else gets no answer.
    pub(crate) fn accept_look(
        &mut self,
        flight: &WholeHello,
        peer: SocketAddr,
        allocate_sid: impl FnOnce() -> u32,
    ) -> Option<LookAccepted> {
        let hello = &flight.hello;
        if !self.look_tries.take(self.users.len()) {
            return None;
        }
        let (user_idx, init) = (self.users.iter().enumerate())
            .find_map(|(idx, user)| Some((idx, hello.open(&user.psk)?)))?;
        if init.path.is_some() {
            return None; // A further path of a session (§8.6): not supported yet.
        }
        let (version, now_secs) = self.admit(hello.eph_c, &init)?;

        let caps = local_caps(self.pq);
        let negotiated = negotiate_caps(caps, init.capabilities);
        let user = &self.users[user_idx];
        let (ct, secret) = mlkem768_encapsulate(&hello.ek).ok()?;
        let eph_s = EphemeralKeyPair::generate();
        let keys = Exchange {
            psk: &user.psk,
            dh: eph_s.diffie_hellman(&hello.eph_c),
            eph_c: &hello.eph_c,
            eph_s: eph_s.public_bytes(),
            ek: &hello.ek,
            ct: &ct,
            secret,
        }
        .keys(version, negotiated);

        let session_id = allocate_sid();
        let look = LookKey::from_psk(&user.psk);
        let cids = std::array::from_fn(|path| look.connection_id(session_id, path as u8));
        let response = HelloPayload {
            timestamp: now_secs,
            session_id: Some(session_id),
            versions: vec![version],
            capabilities: caps,
            path: None,
            here: None,
            piece: None,
            spare_ports: Vec::new(),
        };
        let answer = hello
            .answer(
                &user.psk,
                &flight.dcid,
                &cids[0],
                &flight.ack,
                eph_s.public_bytes(),
                &ct,
                &response,
            )
            .ok()?;
        let mut session = LinkSession::new(
            session_id,
            Role::Responder,
            Some(user.username.clone()),
            peer,
            ObfsMode::None,
            user.obfs_key.clone(),
            negotiated,
            &keys.0,
            &keys.1,
            None,
            self.mtu,
            1,
            self.advertised_ports.clone(),
        )
        .ok()?;
        session.put_on_look(look, &keys.0, &keys.1);
        tracing::debug!(
            sid = session_id,
            user = %user.username,
            peer = %peer,
            "tsubasa server accepted handshake under the QUIC look"
        );
        Some(LookAccepted {
            session,
            answer,
            cids,
        })
    }
}

/// How many passwords may still be tried. Whoever knows none can make a server try them all.
pub(crate) struct Tries {
    left: f64,
    at: Instant,
}

impl Default for Tries {
    fn default() -> Self {
        Self {
            left: f64::from(TRIES_PER_SECOND),
            at: Instant::now(),
        }
    }
}

impl Tries {
    /// Whether all `users` may be tried. With more of them than a second has tries, one hello
    /// takes them all.
    fn take(&mut self, users: usize) -> bool {
        let limit = f64::from(TRIES_PER_SECOND);
        let now = Instant::now();
        let more = now.duration_since(self.at).as_secs_f64() * limit;
        (self.left, self.at) = ((self.left + more).min(limit), now);
        let cost = (users as f64).min(limit);
        let allowed = self.left >= cost;
        if allowed {
            self.left -= cost;
        }
        allowed
    }
}

/// A ClientHello of which every byte has come.
pub(crate) struct WholeHello {
    pub hello: ClientHello,
    pub dcid: ConnectionId,
    ack: Vec<u8>,
}

/// What to do about a datagram that begins with a long-header packet.
pub(crate) enum LookInput {
    Nothing,
    /// The hello is whole. Tell [`Flights::answered`] or [`Flights::forget`] what comes of it.
    Hello(Box<WholeHello>),
    /// It was answered before: the answer again.
    Again(Vec<Vec<u8>>),
}

enum Progress {
    Collecting(CryptoStream),
    Answered([Vec<u8>; 2]),
}

struct Flight {
    created: Instant,
    datagrams: u32,
    /// How many more bytes may be sent to the address.
    allowance: usize,
    answered_at: Option<Instant>,
    progress: Progress,
}

/// The hellos on their way to one socket.
#[derive(Default)]
pub(crate) struct Flights(HashMap<(SocketAddr, ConnectionId), Flight>);

impl Flights {
    /// Forget what is too old to matter.
    pub fn prune(&mut self, now: Instant) {
        self.0
            .retain(|_, flight| now.duration_since(flight.created) < FLIGHT_LIFE);
    }

    /// Take a datagram that begins with a long-header packet.
    pub fn take(&mut self, wire: &[u8], peer: SocketAddr, now: Instant) -> LookInput {
        let Some((first, _)) = LongPacket::parse(wire) else {
            return LookInput::Nothing;
        };
        let Ok(dcid) = ConnectionId::try_from(first.dcid) else {
            return LookInput::Nothing;
        };
        if first.kind != LongKind::Initial
            || !first.scid.is_empty()
            || wire.len() < MIN_INITIAL_DATAGRAM
        {
            return LookInput::Nothing;
        }
        let Some(packets) = open_all(wire, &dcid) else {
            return LookInput::Nothing;
        };

        let key = (peer, dcid);
        if (self.0.get(&key)).is_some_and(|f| now.duration_since(f.created) >= FLIGHT_LIFE) {
            self.0.remove(&key);
        }
        if !self.0.contains_key(&key) && self.0.len() >= MAX_FLIGHTS {
            self.make_room(now);
        }
        let flight = self.0.entry(key).or_insert_with(|| Flight {
            created: now,
            datagrams: 0,
            allowance: 0,
            answered_at: None,
            progress: Progress::Collecting(CryptoStream::default()),
        });
        flight.datagrams += 1;
        flight.allowance += AMPLIFICATION * wire.len();
        let Progress::Collecting(stream) = &mut flight.progress else {
            return LookInput::Again(flight.answer(now));
        };
        let whole = (packets.iter()).try_for_each(|(frames, number)| stream.take(frames, *number));
        let hello = match stream.message() {
            _ if whole.is_none() => None,
            Some((hello, 0)) => ClientHello::parse(hello),
            _ if flight.datagrams < MAX_FLIGHT_DATAGRAMS => return LookInput::Nothing,
            _ => None,
        };
        let Some(hello) = hello else {
            self.0.remove(&key);
            return LookInput::Nothing;
        };
        let ack = stream.ack();
        LookInput::Hello(Box::new(WholeHello { hello, dcid, ack }))
    }

    /// Nothing came of a hello. Anybody on the path may have spoiled it, so that it may come again.
    pub fn forget(&mut self, peer: SocketAddr, dcid: ConnectionId) {
        self.0.remove(&(peer, dcid));
    }

    /// Keep the answer to a hello, and return what of it may be sent now.
    pub fn answered(
        &mut self,
        peer: SocketAddr,
        dcid: ConnectionId,
        answer: [Vec<u8>; 2],
        now: Instant,
    ) -> Vec<Vec<u8>> {
        let Some(flight) = self.0.get_mut(&(peer, dcid)) else {
            return Vec::new();
        };
        flight.progress = Progress::Answered(answer);
        flight.answer(now)
    }

    /// Drop what is too old, or else the oldest hello, one without an answer if there is any.
    fn make_room(&mut self, now: Instant) {
        self.prune(now);
        if self.0.len() < MAX_FLIGHTS {
            return;
        }
        let oldest = (self.0.iter())
            .min_by_key(|(_, f)| (matches!(f.progress, Progress::Answered(_)), f.created))
            .map(|(key, _)| *key);
        if let Some(key) = oldest {
            self.0.remove(&key);
        }
    }
}

impl Flight {
    fn answer(&mut self, now: Instant) -> Vec<Vec<u8>> {
        let Progress::Answered(answer) = &self.progress else {
            return Vec::new();
        };
        let just_sent =
            (self.answered_at).is_some_and(|at| now.duration_since(at) < ANSWER_INTERVAL);
        let len: usize = answer.iter().map(Vec::len).sum();
        if just_sent || len > self.allowance {
            return Vec::new();
        }
        self.allowance -= len;
        self.answered_at = Some(now);
        answer.to_vec()
    }
}

/// The frames and number of every packet of a client's datagram. Any of them that is not a
/// genuine Initial packet to `dcid` makes it nobody's.
fn open_all(mut wire: &[u8], dcid: &[u8; CID_LEN]) -> Option<Vec<(Vec<u8>, u64)>> {
    let keys = InitialKeys::client(dcid);
    let mut packets = Vec::new();
    while !wire.is_empty() {
        let (packet, behind) = LongPacket::parse(wire)?;
        if packet.kind != LongKind::Initial {
            return None;
        }
        packets.push(keys.open(&packet)?);
        wire = behind;
    }
    Some(packets)
}

#[cfg(test)]
pub(crate) mod tests {
    use honk_proto_tsubasa::quic::DATAGRAM_LEN;

    use super::*;
    use crate::config::ServerConfig;

    const PEER: &str = "192.0.2.1:5000";
    pub(crate) const PASSWORD: &str = "test-pw";

    fn auth() -> ServerAuthTable {
        ServerAuthTable::from_config(&ServerConfig::new(vec![("a".into(), PASSWORD.into())]))
    }

    /// None for now: the next ones come after this.
    pub(crate) fn no_tries() -> Tries {
        Tries {
            left: 0.0,
            at: Instant::now() + Duration::from_secs(60),
        }
    }

    fn init(timestamp: u64) -> HelloPayload {
        HelloPayload {
            timestamp,
            session_id: None,
            versions: vec![WIRE_VERSION, WIRE_VERSION],
            capabilities: local_caps(true),
            path: None,
            here: None,
            piece: None,
            spare_ports: Vec::new(),
        }
    }

    /// A hello in its two datagrams.
    pub(crate) fn flight(path: Option<(u32, u8, bool)>) -> ClientFlight {
        let (psk, _) = derive_obfs_key_cached(PASSWORD.as_bytes());
        let (eph, kem) = (
            EphemeralKeyPair::generate(),
            MlKem768KeyPair::generate().unwrap(),
        );
        let init = HelloPayload {
            path,
            ..init(unix_now_secs())
        };
        let mut hello = client_hello("www.example.com").unwrap();
        let ek = kem.encapsulation_key();
        fill_client_hello(&mut hello, &psk, eph.public_bytes(), ek, &init).unwrap();
        ClientFlight::new(hello).unwrap()
    }

    /// Take both datagrams of a hello.
    fn whole(flights: &mut Flights, datagrams: &[Vec<u8>; 2], now: Instant) -> Box<WholeHello> {
        let peer = PEER.parse().unwrap();
        let first = flights.take(&datagrams[1], peer, now);
        assert!(matches!(first, LookInput::Nothing));
        match flights.take(&datagrams[0], peer, now) {
            LookInput::Hello(hello) => hello,
            _ => panic!("the hello is whole"),
        }
    }

    #[test]
    fn a_hello_is_admitted_near_its_time_while_there_is_room() {
        let mut config = ServerConfig::new(vec![("a".into(), PASSWORD.into())]);
        config.max_pending_handshakes = 1;
        let mut auth = ServerAuthTable::from_config(&config);
        let now = unix_now_secs();
        for wrong in [now - 200, now + 200] {
            assert!(auth.admit([0; 32], &init(wrong)).is_none());
        }
        let admitted = (1..20).filter(|&i| auth.admit([i; 32], &init(now)).is_some());
        assert_eq!(admitted.count(), 8);
    }

    /// Everything that `socket` has received.
    fn received(socket: &UdpSocket) -> Vec<Vec<u8>> {
        let mut buf = [0; 2048];
        std::iter::from_fn(|| socket.try_recv(&mut buf).ok().map(|n| buf[..n].to_vec())).collect()
    }

    #[tokio::test]
    async fn a_client_draws_a_new_hello_and_heeds_only_its_server() {
        let mut auth = auth(); // First: the key of a password takes long, and is then known.
        let [server, stranger, socket] = [(); 3].map(|()| {
            let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
            socket.set_nonblocking(true).unwrap();
            UdpSocket::from_std(socket).unwrap()
        });
        let client_addr = socket.local_addr().unwrap();
        let mut config = ClientConfig::new(server.local_addr().unwrap(), PASSWORD);
        config.handshake_timeout = HELLO_LIFE + Duration::from_secs(4);
        let mut client = Box::pin(client_look_handshake(&socket, &config, "www.example.com"));

        let silent = HELLO_LIFE + Duration::from_millis(200);
        assert!(tokio::time::timeout(silent, &mut client).await.is_err());
        server.readable().await.unwrap();
        let datagrams = received(&server);
        let dcid = |wire: &[u8]| LongPacket::parse(wire).unwrap().0.dcid.to_vec();
        assert_ne!(dcid(&datagrams[0]), dcid(datagrams.last().unwrap()));

        let (mut flights, now) = (Flights::default(), Instant::now());
        let last = datagrams.last_chunk::<2>().unwrap();
        let hello = whole(&mut flights, last, now);
        let accepted = auth.accept_look(&hello, client_addr, || 9).unwrap();
        for (from, accepts) in [(&stranger, false), (&server, true)] {
            for datagram in &accepted.answer {
                from.send_to(datagram, client_addr).await.unwrap();
            }
            let soon = Duration::from_millis(200);
            let done = tokio::time::timeout(soon, &mut client).await;
            assert_eq!(done.is_ok_and(|session| session.is_ok()), accepts);
        }
    }

    #[test]
    fn a_hello_makes_one_session_and_is_answered_again() {
        let (mut flights, mut auth, now) = (Flights::default(), auth(), Instant::now());
        let peer = PEER.parse().unwrap();
        let mut client = flight(None);
        let hello = whole(&mut flights, &client.datagrams(), now);
        let accepted = auth.accept_look(&hello, peer, || 9).unwrap();
        assert!(accepted.session.is_ready() && accepted.session.is_pq_active());
        assert!(auth.accept_look(&hello, peer, || 10).is_none(), "replayed");

        let answer = accepted.answer;
        let sent = flights.answered(peer, hello.dcid, answer.clone(), now);
        assert_eq!(sent, answer);
        let [first, second] = client.datagrams();
        let again = flights.take(&first, peer, now + ANSWER_INTERVAL / 2);
        assert!(matches!(again, LookInput::Again(a) if a.is_empty()));
        let again = flights.take(&second, peer, now + ANSWER_INTERVAL);
        assert!(matches!(again, LookInput::Again(a) if a == answer));
    }

    #[test]
    fn a_hello_that_somebody_spoiled_may_come_again() {
        let (mut flights, now) = (Flights::default(), Instant::now());
        let peer = PEER.parse().unwrap();
        let mut client = flight(None);
        let keys = InitialKeys::client(&client.dcid);
        let unknown_frame = [0x1f];
        let other_hello = [&[6, 0, 8][..], &[1, 0, 0, 4, 9, 9, 9, 9]].concat();
        for frames in [&unknown_frame[..], &other_hello] {
            let forged = keys.seal(&client.dcid, &[], 9, 1, frames, DATAGRAM_LEN);
            let [first, _] = client.datagrams();
            for datagram in [first, forged] {
                let taken = flights.take(&datagram, peer, now);
                assert!(matches!(taken, LookInput::Nothing));
            }
            whole(&mut flights, &client.datagrams(), now);
            flights.forget(peer, client.dcid);
        }
    }

    #[test]
    fn only_a_browsers_initial_packets_are_kept() {
        let (peer, now) = (PEER.parse().unwrap(), Instant::now());
        let dcid = [7; CID_LEN];
        let keys = InitialKeys::client(&dcid);
        let kept = |scid: &[u8], size| {
            let mut flights = Flights::default();
            flights.take(&keys.seal(&dcid, scid, 1, 1, &[1], size), peer, now);
            !flights.0.is_empty()
        };
        assert!(kept(&[], MIN_INITIAL_DATAGRAM));
        assert!(!kept(&[], MIN_INITIAL_DATAGRAM - 1));
        assert!(!kept(&[1], MIN_INITIAL_DATAGRAM));
    }

    #[test]
    fn half_a_hello_is_forgotten_in_time() {
        let (mut flights, now) = (Flights::default(), Instant::now());
        let peer = PEER.parse().unwrap();
        let [first, second] = flight(None).datagrams();
        flights.take(&first, peer, now);
        let late = flights.take(&second, peer, now + FLIGHT_LIFE);
        assert!(matches!(late, LookInput::Nothing));
    }

    #[test]
    fn a_response_has_to_name_a_session_and_the_version() {
        let config = ClientConfig::new(PEER.parse().unwrap(), PASSWORD);
        let (eph, kem) = (
            EphemeralKeyPair::generate(),
            MlKem768KeyPair::generate().unwrap(),
        );
        let (ct, _) = mlkem768_encapsulate(kem.encapsulation_key()).unwrap();
        let made = |session_id, version| {
            let answered = Answered {
                eph_s: *EphemeralKeyPair::generate().public_bytes(),
                ct,
                response: HelloPayload {
                    timestamp: 1,
                    session_id: Some(session_id),
                    versions: vec![version],
                    capabilities: local_caps(true),
                    path: None,
                    here: None,
                    piece: None,
                    spare_ports: Vec::new(),
                },
                finish: [Vec::new(), Vec::new()],
                server_cid: Vec::new(),
                ack: Vec::new(),
            };
            client_session(
                &config,
                &[1; PSK_LEN],
                &eph,
                &kem,
                local_caps(true),
                &answered,
            )
            .is_ok()
        };
        assert!(made(9, WIRE_VERSION));
        assert!(!made(0, WIRE_VERSION));
        assert!(!made(9, WIRE_VERSION + 1));
    }

    #[test]
    fn an_address_is_sent_three_times_what_it_sent() {
        let (mut flights, now) = (Flights::default(), Instant::now());
        let peer = PEER.parse().unwrap();
        let hello = whole(&mut flights, &flight(None).datagrams(), now);
        let answer = [vec![1; DATAGRAM_LEN], vec![2; DATAGRAM_LEN]];
        flights.answered(peer, hello.dcid, answer, now);
        let flight = flights.0.get_mut(&(peer, hello.dcid)).unwrap();
        let sent = (1..9)
            .filter(|&i| !flight.answer(now + i * ANSWER_INTERVAL).is_empty())
            .count();
        assert_eq!(sent, 2, "7500 bytes for 2500");
    }

    #[test]
    fn a_further_path_makes_no_session() {
        let (mut flights, mut auth, now) = (Flights::default(), auth(), Instant::now());
        let hello = whole(&mut flights, &flight(Some((9, 1, false))).datagrams(), now);
        let peer = PEER.parse().unwrap();
        assert!(auth.accept_look(&hello, peer, || 9).is_none());
    }

    #[test]
    fn hellos_that_never_end_take_little_room() {
        let (mut flights, now) = (Flights::default(), Instant::now());
        let peer: SocketAddr = PEER.parse().unwrap();
        let mut client = flight(None);
        let [half, rest] = client.datagrams();
        for _ in 0..MAX_FLIGHT_DATAGRAMS {
            assert!(matches!(flights.take(&half, peer, now), LookInput::Nothing));
        }
        assert!(flights.0.is_empty(), "given up");
        assert!(matches!(flights.take(&rest, peer, now), LookInput::Nothing));

        // An answered hello is kept when others need its place.
        let mut flights = Flights::default();
        let hello = whole(&mut flights, &flight(None).datagrams(), now);
        flights.answered(peer, hello.dcid, [vec![1], vec![2]], now);
        for port in 0..MAX_FLIGHTS as u16 + 10 {
            flights.take(
                &half,
                (peer.ip(), port).into(),
                now + Duration::from_millis(1),
            );
        }
        assert_eq!(flights.0.len(), MAX_FLIGHTS);
        assert!(flights.0.contains_key(&(peer, hello.dcid)));
        flights.prune(now + FLIGHT_LIFE + Duration::from_millis(1));
        assert!(flights.0.is_empty());
    }

    #[test]
    fn passwords_are_not_tried_without_end() {
        let mut tries = Tries::default();
        let users = TRIES_PER_SECOND as usize / 4;
        let allowed = (0..100).filter(|_| tries.take(users)).count();
        assert!((4..10).contains(&allowed), "{allowed}");
        tries.at -= Duration::from_secs(1);
        assert!(tries.take(users * 10), "a full second's tries do for all");
        assert!(!tries.take(users));
    }
}
