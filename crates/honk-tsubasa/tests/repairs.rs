//! Repairs wait for room to send without piling up, and only as long as they are needed.

use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::wire::OuterPacket;
use honk_tsubasa::mux::{AcceptedFlow, MuxDriver};
use honk_tsubasa::{StreamMux, TsubasaStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

/// Several stripes.
const DATA: usize = 180 * 1024;
const BURST: usize = 24;
/// Packets that went missing in the first stripe.
const FIRST_STRIPE: usize = 24;

struct Transfer {
    client: MuxDriver,
    server: MuxDriver,
    /// The packets that did not reach the server.
    missing: Vec<OuterPacket>,
    far: TsubasaStream,
    _near: TsubasaStream,
}

impl Transfer {
    /// Send `DATA` bytes, of which every second packet goes missing.
    async fn start() -> Self {
        let (accept_tx, mut accepted) = mpsc::unbounded_channel();
        let new_mux = |role, accept_tx| {
            StreamMux::new(role, 7, 1350, true, true, 1 << 18, 1 << 18, accept_tx)
        };
        let (mux, mut client) = new_mux(Role::Initiator, None);
        let (_, mut server) = new_mux(Role::Responder, Some(accept_tx));
        client.set_rtt(Duration::from_millis(20));
        client.set_loss_rate(0.2);
        let mut near = mux.open_tcp("a.example:80").unwrap();
        for packet in client.poll_outbound_budget(BURST).unwrap() {
            server.on_outer_packet(packet).unwrap();
        }
        let Ok(AcceptedFlow::Tcp { stream: far, .. }) = accepted.try_recv() else {
            panic!("expected a TCP flow");
        };
        near.write_all(&[7; DATA]).await.unwrap();
        let mut missing = Vec::new();
        loop {
            let packets = client.poll_outbound_budget(BURST).unwrap();
            if packets.is_empty() {
                break;
            }
            for (at, packet) in packets.into_iter().enumerate() {
                if at % 2 == 0 {
                    missing.push(packet);
                } else {
                    server.on_outer_packet(packet).unwrap();
                }
            }
        }
        Self {
            client,
            server,
            missing,
            far,
            _near: near,
        }
    }

    /// The server reports again and again while the client may not send.
    async fn report(&mut self, time: Duration) {
        let end = tokio::time::Instant::now() + time;
        while tokio::time::Instant::now() < end {
            for packet in self.server.poll_outbound().unwrap() {
                self.client.on_outer_packet(packet).unwrap();
            }
            self.client.poll_outbound_budget(0).unwrap();
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    /// Everything the client sends once it may.
    fn release(&mut self) -> Vec<OuterPacket> {
        let mut sent = Vec::new();
        while self.client.has_pending_data() {
            sent.extend(self.client.poll_outbound_budget(BURST).unwrap());
        }
        sent
    }
}

#[tokio::test]
async fn waiting_repairs_do_not_pile_up() {
    let mut transfer = Transfer::start().await;
    transfer.report(Duration::from_millis(300)).await;
    let sent = transfer.release();
    let lost = transfer.missing.len();
    assert!(
        (lost / 4..=lost * 3).contains(&sent.len()),
        "{} for {lost}",
        sent.len()
    );

    for packet in sent {
        transfer.server.on_outer_packet(packet).unwrap();
    }
    let mut got = vec![0; DATA];
    let read = transfer.far.read_exact(&mut got);
    (tokio::time::timeout(Duration::from_secs(1), read).await)
        .expect("one round of repairs must be enough")
        .unwrap();
    assert!(got.iter().all(|&byte| byte == 7));
}

#[tokio::test]
async fn a_complete_stripe_gets_no_repairs() {
    let mut transfer = Transfer::start().await;
    transfer.report(Duration::from_millis(100)).await;
    assert!(
        transfer.client.has_pending_data(),
        "repairs must be waiting"
    );
    // The packets were late, not lost, except those of the first stripe. It stays open, so the
    // client must forget the others because they are complete, not because everything arrived.
    for packet in transfer.missing.drain(FIRST_STRIPE..) {
        transfer.server.on_outer_packet(packet).unwrap();
    }
    transfer.report(Duration::from_millis(50)).await;
    let sent = transfer.release().len();
    assert!((1..=FIRST_STRIPE * 2).contains(&sent), "{sent}");
}

#[tokio::test]
async fn the_end_of_a_transfer_gets_more_repairs() {
    let (mux, mut client) =
        StreamMux::new(Role::Initiator, 7, 1350, true, true, 1 << 16, 1 << 18, None);
    client.set_loss_rate(0.3);
    let mut stream = mux.open_tcp("a.example:80").unwrap();
    client.poll_outbound().unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    client.poll_outbound().unwrap();
    stream.write_all(&[7; 3000]).await.unwrap();
    let mut sent = client.poll_outbound().unwrap().len();
    tokio::time::sleep(Duration::from_millis(20)).await;
    sent += client.poll_outbound().unwrap().len();
    // Three packets at most carry the data. Later data would hide a repair's round trip.
    assert!(sent >= 8, "{sent}");
}
