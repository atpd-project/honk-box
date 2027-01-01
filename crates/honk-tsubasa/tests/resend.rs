//! Resends slow down while the peer is silent and speed up again once it answers.

use std::time::{Duration, Instant};

use honk_proto_tsubasa::crypto::Role;
use honk_tsubasa::mux::{AcceptedFlow, MuxDriver};
use honk_tsubasa::{StreamMux, TsubasaStream};
use tokio::sync::mpsc;

/// The wait before the first resend when no round trip is known.
const FIRST: Duration = Duration::from_millis(120);
/// The same once a short round trip is known.
const SETTLED: Duration = Duration::from_millis(250);

fn driver_pair() -> (
    StreamMux,
    MuxDriver,
    MuxDriver,
    mpsc::UnboundedReceiver<AcceptedFlow>,
) {
    let new_mux =
        |role, accept_tx| StreamMux::new(role, 7, 1350, false, true, 1 << 16, 1 << 18, accept_tx);
    let (accept_tx, accept_rx) = mpsc::unbounded_channel();
    let (mux, client) = new_mux(Role::Initiator, None);
    let (_, server) = new_mux(Role::Responder, Some(accept_tx));
    (mux, client, server, accept_rx)
}

/// Lose everything `driver` sends for `time`; returns the packets sent in each poll that sent any.
async fn lose(driver: &mut MuxDriver, time: Duration) -> Vec<usize> {
    let start = Instant::now();
    let mut sent = Vec::new();
    while start.elapsed() < time {
        let packets = driver.poll_outbound().unwrap().len();
        if packets > 0 {
            sent.push(packets);
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    sent
}

#[tokio::test]
async fn a_silent_peer_is_sent_less_and_less() {
    let (mux, mut client, _server, _accepted) = driver_pair();
    let _stream = mux.open_tcp("a.example:80").unwrap();
    // At 0, 1, 3 and 7 times the first wait; without a backoff, 11 times.
    let sent = lose(&mut client, FIRST * 10).await;
    assert!((3..=4).contains(&sent.len()), "{sent:?}");
}

/// Pass what `client` sends to `server`, and its answer back; returns whether there was one.
fn exchange(client: &mut MuxDriver, server: &mut MuxDriver) -> bool {
    for packet in client.poll_outbound().unwrap() {
        server.on_outer_packet(packet).unwrap();
    }
    let answer = server.poll_outbound().unwrap();
    let answered = !answer.is_empty();
    for packet in answer {
        client.on_outer_packet(packet).unwrap();
    }
    answered
}

/// Open a stream and let the server answer.
async fn settle(mux: &StreamMux, client: &mut MuxDriver, server: &mut MuxDriver) -> TsubasaStream {
    let stream = mux.open_tcp("a.example:80").unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !exchange(client, server) {
        assert!(Instant::now() < deadline, "no answer");
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    // Let the last reports pass.
    for _ in 0..20 {
        exchange(client, server);
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    stream
}

#[tokio::test]
async fn an_answer_ends_the_backoff() {
    let (mux, mut client, mut server, _accepted) = driver_pair();
    let _before = settle(&mux, &mut client, &mut server).await;
    let _lost = mux.open_tcp("a.example:80").unwrap();
    lose(&mut client, SETTLED * 8).await;
    let _stream = settle(&mux, &mut client, &mut server).await;

    let _next = mux.open_tcp("a.example:80").unwrap();
    // At 0, 1 and 3 times the usual wait; with the old backoff, or the outage taken for a round trip,
    // the first resend comes much later.
    let sent = lose(&mut client, SETTLED * 5).await;
    assert!(sent.len() >= 3, "{sent:?}");
}

/// Two packets in a row are lost. The peer reports the resend of the first one, but cannot count
/// past the second.
#[tokio::test]
async fn a_second_lost_packet_does_not_wait_longer() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let _stream = settle(&mux, &mut client, &mut server).await;

    let _one = mux.open_tcp("one.example:80").unwrap();
    assert!(!client.poll_outbound().unwrap().is_empty(), "lost");
    tokio::time::sleep(SETTLED / 2).await;
    let _two = mux.open_tcp("two.example:80").unwrap();
    assert!(!client.poll_outbound().unwrap().is_empty(), "lost");
    let lost = Instant::now();

    let mut flows = Vec::new();
    while !flows
        .iter()
        .any(|flow| matches!(flow, AcceptedFlow::Tcp { target, .. } if target == "two.example:80"))
    {
        assert!(lost.elapsed() < SETTLED * 19 / 10, "{:?}", lost.elapsed());
        exchange(&mut client, &mut server);
        flows.extend(std::iter::from_fn(|| accepted.try_recv().ok()));
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
