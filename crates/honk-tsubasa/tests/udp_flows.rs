//! Closed UDP flows must not get in the way of new ones.

use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::wire::OuterPacket;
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
