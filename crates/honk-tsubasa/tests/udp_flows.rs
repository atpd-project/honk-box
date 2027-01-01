//! Closed UDP flows must not get in the way of new ones.

use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::stream_wire::{StreamFrame, StreamPacket};
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};
use honk_tsubasa::mux::{AcceptedFlow, MuxDriver};
use honk_tsubasa::{StreamMux, TsubasaDatagram};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

/// More flows than a session keeps early datagrams for.
const FLOWS: usize = 20;
const LIMIT: Duration = Duration::from_secs(5);

struct Pair {
    mux: StreamMux,
    client: MuxDriver,
    server: MuxDriver,
    accepted: mpsc::UnboundedReceiver<AcceptedFlow>,
}

impl Pair {
    /// `datagram_packets`: datagrams travel outside the numbered stream packets.
    fn new(datagram_packets: bool) -> Self {
        let (accept_tx, accepted) = mpsc::unbounded_channel();
        let new_mux = |role, accept_tx| {
            StreamMux::new(
                role,
                7,
                1350,
                false,
                datagram_packets,
                64 * 1024,
                256 * 1024,
                accept_tx,
            )
        };
        let (mux, client) = new_mux(Role::Initiator, None);
        let (_, server) = new_mux(Role::Responder, Some(accept_tx));
        Self {
            mux,
            client,
            server,
            accepted,
        }
    }

    fn deliver(&mut self, packets: Vec<OuterPacket>) {
        for pkt in packets {
            self.server.on_outer_packet(pkt).unwrap();
        }
    }

    fn exchange(&mut self) {
        loop {
            let up = self.client.poll_outbound().unwrap();
            let down = self.server.poll_outbound().unwrap();
            if up.is_empty() && down.is_empty() {
                return;
            }
            self.deliver(up);
            for pkt in down {
                self.client.on_outer_packet(pkt).unwrap();
            }
        }
    }

    fn accept(&mut self) -> TsubasaDatagram {
        match self.accepted.try_recv() {
            Ok(AcceptedFlow::Udp { datagram, .. }) => datagram,
            _ => panic!("expected a UDP flow"),
        }
    }

    /// Open a flow whose first datagram arrives before its `OPEN`.
    async fn assert_early_datagram_arrives(&mut self) {
        let near = self.mux.open_udp("a.example:53").unwrap();
        let open = self.client.poll_outbound().unwrap();
        near.send(b"early").await.unwrap();
        let data = self.client.poll_outbound().unwrap();
        self.deliver(data);
        self.deliver(open);
        let far = self.accept();
        assert_eq!(receive(&far).await.as_deref(), Some(&b"early"[..]));
    }
}

async fn receive(flow: &TsubasaDatagram) -> Option<Vec<u8>> {
    tokio::time::timeout(LIMIT, flow.recv())
        .await
        .ok()?
        .ok()
        .map(|data| data.to_vec())
}

/// What is sent apart from packets of the stream layer, which may hold a report at any time.
fn application_packets(client: &mut MuxDriver) -> Vec<OuterPacket> {
    let mut sent = client.poll_outbound().unwrap();
    sent.retain(|pkt| !matches!(pkt.frame, OuterFrame::Stream { .. }));
    sent
}

/// A datagram of stream 1 as application data: type, token, stream, then the datagram itself.
fn as_application_data(datagram: &[u8]) -> Vec<u8> {
    [&[1, 0, 0, 0, 7, 1], datagram].concat()
}

#[tokio::test]
async fn application_data_holds_the_bare_datagram() {
    let mut pair = Pair::new(true);
    let near = pair.mux.open_udp("a.example:53").unwrap();
    pair.exchange();
    let far = pair.accept();

    near.send(b"query").await.unwrap();
    let sent = application_packets(&mut pair.client);
    assert!(
        matches!(&sent[..], [OuterPacket { frame: OuterFrame::Data { data, .. }, .. }]
            if *data == as_application_data(b"query")),
        "{sent:?}"
    );

    // The first byte says nothing about pieces here.
    for datagram in [&b"\0zero"[..], &[9, 0, 2, 7], b"q"] {
        pair.deliver(vec![OuterPacket::new(OuterFrame::Data {
            seq: 0,
            data: as_application_data(datagram),
        })]);
        assert_eq!(receive(&far).await.as_deref(), Some(datagram));
    }
}

#[tokio::test]
async fn application_data_before_the_open_arrives_unchanged() {
    let mut pair = Pair::new(true);
    let _near = pair.mux.open_udp("a.example:53").unwrap();
    let open = pair.client.poll_outbound().unwrap();
    pair.deliver(vec![OuterPacket::new(OuterFrame::Data {
        seq: 0,
        data: as_application_data(&[9, 0, 2, 7]),
    })]);
    pair.deliver(open);
    let far = pair.accept();
    assert_eq!(receive(&far).await, Some(vec![9, 0, 2, 7]));
}

#[tokio::test]
async fn long_datagrams_before_the_open_take_little_room() {
    let mut pair = Pair::new(true);
    let near = pair.mux.open_udp("a.example:53").unwrap();
    let open = pair.client.poll_outbound().unwrap();
    for n in [1, 2] {
        near.send(&[n; 40_000]).await.unwrap();
    }
    near.send(&[3]).await.unwrap();
    loop {
        let sent = application_packets(&mut pair.client);
        if sent.is_empty() {
            break;
        }
        pair.deliver(sent);
    }
    pair.deliver(open);
    let far = pair.accept();
    assert!(receive(&far).await == Some(vec![1; 40_000]));
    assert_eq!(receive(&far).await, Some(vec![3]));
}

#[tokio::test]
async fn a_long_datagram_goes_in_pieces() {
    let mut pair = Pair::new(true);
    let near = pair.mux.open_udp("a.example:53").unwrap();
    pair.exchange();
    let far = pair.accept();
    let long: Vec<u8> = (0..3000).map(|i| i as u8).collect();
    near.send(b"first").await.unwrap();
    near.send(&long).await.unwrap();
    near.send(&long).await.unwrap();
    let sent = application_packets(&mut pair.client);

    let mut bodies = [Vec::new(), Vec::new()];
    for pkt in &sent[1..] {
        let OuterFrame::Frag {
            message,
            seq,
            offset,
            total,
            data,
        } = &pkt.frame
        else {
            panic!("{pkt:?}");
        };
        assert!(pkt.encode(0).unwrap().len() <= 1350 - 30);
        assert_eq!(u32::from(*message), *seq);
        assert_eq!(usize::from(*total), long.len() + 6);
        let body = &mut bodies[*seq as usize - 1];
        assert_eq!(usize::from(*offset), body.len());
        body.extend_from_slice(data);
    }
    assert_eq!(bodies, [(); 2].map(|()| as_application_data(&long)));

    // A peer may send any of them in FECDATA.
    for (i, pkt) in sent.into_iter().rev().enumerate() {
        let pkt = match i % 2 {
            0 => pkt,
            _ => OuterPacket::new(OuterFrame::FecData {
                generation: 0,
                index: i as u16,
                inner: pkt.encode(0).unwrap(),
            }),
        };
        pair.deliver(vec![pkt]);
    }
    for expected in [&long[..], &long, b"first"] {
        assert_eq!(receive(&far).await.as_deref(), Some(expected));
    }

    let longest = vec![5; 65520];
    near.send(&longest).await.unwrap();
    pair.exchange();
    assert!(receive(&far).await == Some(longest));
    assert!(near.send(&[5; 65521]).await.is_err());
}

#[tokio::test]
async fn the_stream_layer_holds_the_bare_datagram_or_none() {
    let mut pair = Pair::new(false);
    let near = pair.mux.open_udp("a.example:53").unwrap();
    pair.exchange();
    let far = pair.accept();
    near.send(&[1; 3000]).await.unwrap();
    near.send(&[9, 0, 2, 7]).await.unwrap();
    let sent = pair.client.poll_outbound().unwrap();
    let [
        OuterPacket {
            frame: OuterFrame::Stream { packet, .. },
            ..
        },
    ] = &sent[..]
    else {
        panic!("{sent:?}");
    };
    let frames = StreamPacket::decode(packet).unwrap().frames;
    let id = near.stream_id();
    let data = vec![9, 0, 2, 7];
    assert_eq!(
        frames,
        [StreamFrame::Datagram {
            id,
            data: data.clone()
        }]
    );
    pair.deliver(sent);
    assert_eq!(receive(&far).await, Some(data));
}

#[tokio::test]
async fn late_datagrams_of_closed_flows_take_no_slots() {
    for datagram_packets in [true, false] {
        let mut pair = Pair::new(datagram_packets);
        let mut open = Vec::new(); // dropping one would send a RESET, which frees its slot
        for _ in 0..FLOWS {
            let near = pair.mux.open_udp("a.example:53").unwrap();
            pair.exchange();
            let far = pair.accept();
            near.send(b"late").await.unwrap();
            let late = pair.client.poll_outbound().unwrap();
            far.close();
            pair.server.poll_outbound().unwrap();
            pair.deliver(late);
            open.push(near);
        }
        pair.assert_early_datagram_arrives().await;
    }
}

#[tokio::test]
async fn a_reset_frees_the_slot_of_a_flow_that_never_opened() {
    for datagram_packets in [true, false] {
        let mut pair = Pair::new(datagram_packets);
        for _ in 0..FLOWS {
            let near = pair.mux.open_udp("a.example:53").unwrap();
            pair.client.poll_outbound().unwrap(); // the OPEN is lost
            near.send(b"early").await.unwrap();
            let data = pair.client.poll_outbound().unwrap();
            pair.deliver(data);
            near.close();
            let reset = pair.client.poll_outbound().unwrap();
            pair.deliver(reset);
        }
        pair.assert_early_datagram_arrives().await;
    }
}

#[tokio::test]
async fn a_datagram_sent_just_before_the_close_arrives() {
    for datagram_packets in [true, false] {
        let mut pair = Pair::new(datagram_packets);
        let near = pair.mux.open_udp("a.example:53").unwrap();
        // More than one call of `poll_outbound` sends.
        for n in 0..60 {
            near.send(&[n]).await.unwrap();
        }
        near.close();
        pair.exchange();
        let far = pair.accept();
        for n in 0..60 {
            assert_eq!(receive(&far).await.as_deref(), Some(&[n][..]));
        }
        assert!(far.recv().await.is_err(), "the flow is closed");
    }
}

#[tokio::test]
async fn a_close_does_not_wait_for_queued_tcp_data() {
    for datagram_packets in [true, false] {
        let mut pair = Pair::new(datagram_packets);
        let near = pair.mux.open_udp("a.example:53").unwrap();
        let mut upload = pair.mux.open_tcp("a.example:80").unwrap();
        pair.exchange();
        let far = pair.accept();
        // More than one call of `poll_outbound` sends.
        upload.write_all(&[0; 60 * 1024]).await.unwrap();
        near.close();
        let first = pair.client.poll_outbound().unwrap();
        pair.deliver(first);
        let end = tokio::time::timeout(LIMIT, far.recv()).await;
        assert!(end.expect("the RESET was not sent yet").is_err());
    }
}
