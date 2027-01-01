//! Streams that end must not use up the connection window or memory.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use honk_proto_tsubasa::crypto::Role;
use honk_proto_tsubasa::stream_wire::{StreamPacket, StreamReportHeader, StreamSeen};
use honk_proto_tsubasa::wire::{OuterFrame, OuterPacket};
use honk_tsubasa::mux::{AcceptedFlow, MuxDriver};
use honk_tsubasa::{
    ClientConfig, DefaultUdpSocketFactory, IncomingStream, RESET_NOT_GIVEN, ServerConfig,
    StreamMux, TsubasaClient, TsubasaServer, TsubasaStream,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UdpSocket;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

const STREAM_WINDOW: u64 = 64 * 1024;
const CONN_WINDOW: u64 = 256 * 1024;
/// More than the connection window holds, at one stream window each.
const ENDED_EARLY: usize = 8;
const LIMIT: Duration = Duration::from_secs(20);

/// A connected client and the streams its server accepts.
async fn session() -> (
    TsubasaClient,
    mpsc::UnboundedReceiver<(String, TsubasaStream)>,
    CancellationToken,
) {
    let sock = UdpSocket::bind(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 0))
        .await
        .unwrap();
    let mut client_cfg = ClientConfig::new(sock.local_addr().unwrap(), "pw");
    client_cfg.stream_window = STREAM_WINDOW;
    client_cfg.conn_window = CONN_WINDOW;
    let mut server_cfg = ServerConfig::new(vec![("user".into(), "pw".into())]);
    server_cfg.stream_window = STREAM_WINDOW;
    server_cfg.conn_window = CONN_WINDOW;

    let (accept_tx, accept_rx) = mpsc::unbounded_channel();
    let shutdown = CancellationToken::new();
    let stop = shutdown.clone();
    tokio::spawn(async move {
        let handler = move |incoming| {
            let accept_tx = accept_tx.clone();
            async move {
                if let IncomingStream::Tcp { target, stream, .. } = incoming {
                    let _ = accept_tx.send((target, stream));
                }
            }
        };
        let _ = TsubasaServer::new(server_cfg)
            .serve(vec![Arc::new(sock)], handler, stop)
            .await;
    });
    let client = TsubasaClient::new(client_cfg, Arc::new(DefaultUdpSocketFactory));
    (client, accept_rx, shutdown)
}

/// Write until the peer refuses more.
async fn write_forever(mut stream: impl AsyncWriteExt + Unpin) {
    while stream.write_all(&[7; 4096]).await.is_ok() {}
}

/// Send 512 KiB, twice the connection window, from `tx` to `rx`.
async fn assert_transfer(mut tx: TsubasaStream, mut rx: TsubasaStream) {
    const LEN: usize = 512 * 1024;
    let send = async {
        tx.write_all(&vec![9; LEN]).await.unwrap();
        tx.shutdown().await.unwrap();
    };
    let mut got = Vec::new();
    let receive = async { rx.read_to_end(&mut got).await.unwrap() };
    let (_, len) = tokio::time::timeout(LIMIT, async { tokio::join!(send, receive) })
        .await
        .expect("streams that ended early must not block this one");
    assert_eq!(len, LEN);
}

#[tokio::test]
async fn cancelled_downloads_do_not_block_the_session() {
    let (client, mut accepted, shutdown) = session().await;
    for _ in 0..ENDED_EARLY {
        let mut download = client.open_tcp("a.example:80").await.unwrap();
        let (_, stream) = accepted.recv().await.unwrap();
        tokio::spawn(write_forever(stream));
        tokio::time::timeout(LIMIT, download.read_u8())
            .await
            .expect("earlier cancelled downloads must not block this one")
            .unwrap();
    }
    let rx = client.open_tcp("b.example:80").await.unwrap();
    let (_, tx) = accepted.recv().await.unwrap();
    assert_transfer(tx, rx).await;
    shutdown.cancel();
}

#[tokio::test]
async fn dropped_uploads_do_not_block_the_session() {
    let (client, mut accepted, shutdown) = session().await;
    for _ in 0..ENDED_EARLY {
        let upload = client.open_tcp("a.example:80").await.unwrap();
        tokio::spawn(write_forever(upload));
        let (_, mut stream) = accepted.recv().await.unwrap();
        tokio::time::timeout(LIMIT, stream.read_u8())
            .await
            .expect("earlier dropped uploads must not block this one")
            .unwrap();
    }
    let tx = client.open_tcp("b.example:80").await.unwrap();
    let (_, rx) = accepted.recv().await.unwrap();
    assert_transfer(tx, rx).await;
    shutdown.cancel();
}

/// Without this a server would hold a cancelled download, and its connection to the target, until
/// the session ends.
#[tokio::test]
async fn a_dropped_stream_stops_its_sender_and_still_delivers() {
    const LEN: usize = 32 * 1024;
    let (client, mut accepted, shutdown) = session().await;
    // Drop the stream while the sender is running, and once the stream window has stopped it.
    for wait in [Duration::ZERO, Duration::from_millis(500)] {
        let mut stream = client.open_tcp("a.example:80").await.unwrap();
        let (_, server) = accepted.recv().await.unwrap();
        let (mut rx, tx) = tokio::io::split(server);
        let sender = tokio::spawn(write_forever(tx));
        stream.read_u8().await.unwrap();
        tokio::time::sleep(wait).await;
        stream.write_all(&vec![5; LEN]).await.unwrap();
        drop(stream);

        tokio::time::timeout(LIMIT, sender)
            .await
            .expect("the sender must learn that nobody reads")
            .unwrap();
        let mut got = Vec::new();
        rx.read_to_end(&mut got)
            .await
            .expect("a clean end, not the RESET");
        assert_eq!(got.len(), LEN, "what was written before the drop arrives");
    }
    shutdown.cancel();
}

fn driver_pair() -> (
    StreamMux,
    MuxDriver,
    MuxDriver,
    mpsc::UnboundedReceiver<AcceptedFlow>,
) {
    let (accept_tx, accept_rx) = mpsc::unbounded_channel();
    let new_mux = |role, accept_tx| {
        StreamMux::new(
            role,
            7,
            1350,
            false,
            true,
            STREAM_WINDOW,
            CONN_WINDOW,
            accept_tx,
        )
    };
    let (mux, client) = new_mux(Role::Initiator, None);
    let (_, server) = new_mux(Role::Responder, Some(accept_tx));
    (mux, client, server, accept_rx)
}

/// Pass packets both ways until neither side has anything to send.
fn exchange(a: &mut MuxDriver, b: &mut MuxDriver) {
    loop {
        let from_a = a.poll_outbound().unwrap();
        let from_b = b.poll_outbound().unwrap();
        if from_a.is_empty() && from_b.is_empty() {
            return;
        }
        for pkt in from_a {
            b.on_outer_packet(pkt).unwrap();
        }
        for pkt in from_b {
            a.on_outer_packet(pkt).unwrap();
        }
    }
}

/// Write until flow control stops the stream; returns the bytes accepted.
async fn fill(stream: &mut TsubasaStream) -> usize {
    let mut sent = 0;
    while let Ok(n) = tokio::time::timeout(Duration::from_millis(1), stream.write(&[7; 1024])).await
    {
        sent += n.unwrap();
    }
    sent
}

/// Either end resets each stream while data is unread, and the RESET overtakes queued data.
#[tokio::test]
async fn reset_streams_return_their_unread_data() {
    for sender_resets in [true, false] {
        let (mux, mut client, mut server, mut accepted) = driver_pair();
        let mut kept = Vec::new();
        // One burst per stream is unread at the RESET, so it takes more streams to add up.
        for i in 0..3 * ENDED_EARLY {
            let mut upload = mux.open_tcp("a.example:80").unwrap();
            exchange(&mut client, &mut server);
            let Ok(AcceptedFlow::Tcp { stream, .. }) = accepted.try_recv() else {
                panic!("expected a TCP flow");
            };
            let sent = fill(&mut upload).await;
            assert_eq!(sent as u64, STREAM_WINDOW, "stream {i}");
            // Some of it arrives before the RESET, the rest after it.
            for pkt in client.poll_outbound_budget(24).unwrap() {
                server.on_outer_packet(pkt).unwrap();
            }
            if sender_resets {
                upload.reset(RESET_NOT_GIVEN);
            } else {
                stream.reset(RESET_NOT_GIVEN);
            }
            for _ in 0..8 {
                exchange(&mut client, &mut server);
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            kept.push((upload, stream));
        }
    }
}

#[tokio::test]
async fn reset_that_overtakes_its_open_wins() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let stream = mux.open_tcp("a.example:80").unwrap();
    let open = client.poll_outbound().unwrap();
    stream.reset(RESET_NOT_GIVEN);
    let reset = client.poll_outbound().unwrap();
    assert!(!open.is_empty() && !reset.is_empty());
    for pkt in reset.into_iter().chain(open) {
        server.on_outer_packet(pkt).unwrap();
    }
    assert!(
        accepted.try_recv().is_err(),
        "the client has already given up on this stream"
    );
}

#[tokio::test]
async fn a_dropped_stream_resends_its_data_before_the_reset() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let mut upload = mux.open_tcp("a.example:80").unwrap();
    exchange(&mut client, &mut server);
    let Ok(AcceptedFlow::Tcp { mut stream, .. }) = accepted.try_recv() else {
        panic!("expected a TCP flow");
    };

    upload.write_all(b"request").await.unwrap();
    assert!(!client.poll_outbound().unwrap().is_empty(), "lost packet");
    drop(upload);
    stream.write_all(b"answer").await.unwrap();
    for _ in 0..60 {
        exchange(&mut client, &mut server);
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    let mut got = Vec::new();
    stream.read_to_end(&mut got).await.unwrap();
    assert_eq!(got, b"request");
    assert!(
        stream.write_all(b"more").await.is_err(),
        "the RESET follows once the request has arrived"
    );
}

#[tokio::test]
async fn a_reset_wakes_a_writer_waiting_for_the_connection_window() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let mut unread = Vec::new();
    for _ in 0..CONN_WINDOW / STREAM_WINDOW {
        let mut upload = mux.open_tcp("a.example:80").unwrap();
        fill(&mut upload).await;
        unread.push(upload);
    }
    let mut blocked = mux.open_tcp("b.example:80").unwrap();
    let writer = tokio::spawn(async move { blocked.write_all(b"request").await });
    for _ in 0..8 {
        exchange(&mut client, &mut server);
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert!(!writer.is_finished(), "the connection window is used up");

    while let Ok(AcceptedFlow::Tcp { target, stream }) = accepted.try_recv() {
        if target == "b.example:80" {
            stream.reset(RESET_NOT_GIVEN);
        }
        unread.push(stream);
    }
    exchange(&mut client, &mut server);
    let result = tokio::time::timeout(LIMIT, writer)
        .await
        .expect("the writer must learn about the RESET");
    assert!(result.unwrap().is_err());
}

/// Let acknowledgements, resends and window updates through.
async fn settle(a: &mut MuxDriver, b: &mut MuxDriver) {
    for _ in 0..80 {
        exchange(a, b);
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// An open stream: the client's end, and the server's.
fn open_pair(
    mux: &StreamMux,
    client: &mut MuxDriver,
    server: &mut MuxDriver,
    accepted: &mut mpsc::UnboundedReceiver<AcceptedFlow>,
) -> (TsubasaStream, TsubasaStream) {
    let near = mux.open_tcp("a.example:80").unwrap();
    exchange(client, server);
    let Ok(AcceptedFlow::Tcp { stream, .. }) = accepted.try_recv() else {
        panic!("expected a TCP flow");
    };
    (near, stream)
}

#[tokio::test]
async fn finished_streams_are_forgotten() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let mut kept = Vec::new();
    for (client_reads, client_first) in [(true, true), (true, false), (false, true), (false, false)]
    {
        let (mut near, mut far) = open_pair(&mux, &mut client, &mut server, &mut accepted);
        near.write_all(b"request").await.unwrap();
        far.write_all(b"answer").await.unwrap();
        if client_first {
            near.shutdown().await.unwrap();
            exchange(&mut client, &mut server);
            far.shutdown().await.unwrap();
        } else {
            far.shutdown().await.unwrap();
            exchange(&mut client, &mut server);
            near.shutdown().await.unwrap();
        }
        settle(&mut client, &mut server).await;
        assert_eq!(client.open_tcp_streams(), 1, "the answer has not been read");

        let mut got = Vec::new();
        far.read_to_end(&mut got).await.unwrap();
        assert_eq!(got, b"request");
        if client_reads {
            got.clear();
            near.read_to_end(&mut got).await.unwrap();
            assert_eq!(got, b"answer");
            kept.push(near);
        } else {
            drop(near);
        }
        kept.push(far);
        settle(&mut client, &mut server).await;
        assert_eq!(client.open_tcp_streams(), 0);
        assert_eq!(server.open_tcp_streams(), 0);
    }
}

#[tokio::test]
async fn a_finished_stream_stays_until_the_peer_has_everything() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let (mut near, mut far) = open_pair(&mux, &mut client, &mut server, &mut accepted);
    far.shutdown().await.unwrap();
    exchange(&mut client, &mut server);
    near.write_all(b"request").await.unwrap();
    near.shutdown().await.unwrap();
    assert!(!client.poll_outbound().unwrap().is_empty(), "lost packets");
    assert_eq!(near.read(&mut [0; 8]).await.unwrap(), 0);
    exchange(&mut client, &mut server);
    assert_eq!(client.open_tcp_streams(), 1, "the request is still missing");

    settle(&mut client, &mut server).await;
    let mut got = Vec::new();
    far.read_to_end(&mut got).await.unwrap();
    assert_eq!(got, b"request");
    settle(&mut client, &mut server).await;
    assert_eq!(client.open_tcp_streams() + server.open_tcp_streams(), 0);
}

#[tokio::test]
async fn a_fin_ahead_of_its_data_does_not_end_the_stream() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let (mut near, mut far) = open_pair(&mux, &mut client, &mut server, &mut accepted);
    near.shutdown().await.unwrap();
    settle(&mut client, &mut server).await;

    far.write_all(b"answer").await.unwrap();
    let data = server.poll_outbound().unwrap();
    far.shutdown().await.unwrap();
    for pkt in server.poll_outbound().unwrap() {
        client.on_outer_packet(pkt).unwrap();
    }
    client.poll_outbound().unwrap();
    assert_eq!(client.open_tcp_streams(), 1);
    for pkt in data {
        client.on_outer_packet(pkt).unwrap();
    }
    let mut got = Vec::new();
    near.read_to_end(&mut got).await.unwrap();
    assert_eq!(got, b"answer");
}

#[tokio::test]
async fn a_late_copy_of_the_open_does_not_start_a_finished_stream_again() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let mut near = mux.open_tcp("a.example:80").unwrap();
    for pkt in client.poll_outbound().unwrap() {
        server.on_outer_packet(pkt).unwrap();
    }
    // The acknowledgement is lost, so the client sends the OPEN again; that copy is held up.
    server.poll_outbound().unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    let copy = client.poll_outbound().unwrap();
    assert!(!copy.is_empty());

    let Ok(AcceptedFlow::Tcp {
        stream: mut far, ..
    }) = accepted.try_recv()
    else {
        panic!("expected a TCP flow");
    };
    near.shutdown().await.unwrap();
    far.shutdown().await.unwrap();
    settle(&mut client, &mut server).await;
    assert_eq!(near.read(&mut [0; 8]).await.unwrap(), 0);
    assert_eq!(far.read(&mut [0; 8]).await.unwrap(), 0);
    settle(&mut client, &mut server).await;
    assert_eq!(server.open_tcp_streams(), 0);

    for pkt in copy {
        server.on_outer_packet(pkt).unwrap();
    }
    assert!(accepted.try_recv().is_err());
    assert_eq!(server.open_tcp_streams(), 0);
}

/// The data of a stream packet without the report in front of it.
fn without_report(pkt: OuterPacket) -> Option<OuterPacket> {
    let OuterFrame::Stream { token, packet } = pkt.frame else {
        return Some(pkt);
    };
    let mut packet = StreamPacket::decode(&packet).unwrap();
    packet.report = None;
    packet.number?;
    let packet = packet.encode(true).unwrap();
    Some(OuterPacket::new(OuterFrame::Stream { token, packet }))
}

#[tokio::test]
async fn a_finished_stream_ends_on_a_seen_report() {
    let (mux, mut client, mut server, mut accepted) = driver_pair();
    let (mut near, mut far) = open_pair(&mux, &mut client, &mut server, &mut accepted);
    near.write_all(b"request").await.unwrap();
    near.shutdown().await.unwrap();
    far.shutdown().await.unwrap();
    for pkt in client.poll_outbound().unwrap() {
        server.on_outer_packet(pkt).unwrap();
    }
    for pkt in server.poll_outbound().unwrap() {
        if let Some(pkt) = without_report(pkt) {
            client.on_outer_packet(pkt).unwrap();
        }
    }
    near.read_to_end(&mut Vec::new()).await.unwrap();
    client.poll_outbound().unwrap();
    assert_eq!(client.open_tcp_streams(), 1, "nothing is acknowledged yet");

    let packet = StreamPacket {
        report: Some(StreamReportHeader {
            seen: Some(StreamSeen {
                top: 63,
                mask: u64::MAX,
            }),
            ..Default::default()
        }),
        number: None,
        base: 0,
        frames: Vec::new(),
        membership: None,
        parity: None,
    };
    let packet = packet.encode(false).unwrap();
    let report = OuterPacket::new(OuterFrame::Stream { token: 7, packet });
    client.on_outer_packet(report).unwrap();
    client.poll_outbound().unwrap();
    assert_eq!(client.open_tcp_streams(), 0);
}
