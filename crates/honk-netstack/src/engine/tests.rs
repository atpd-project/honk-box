use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::AsyncWriteExt;

use super::*;
use crate::seq::Seq;
use crate::tcp::Reset;
use crate::wire::{
    FLAG_ACK, FLAG_FIN, FLAG_RST, FLAG_SYN, L4Checksum, Parsed, TcpHeader, TcpOptions, emit_tcp,
    parse_packet, parse_tcp,
};

#[derive(Default)]
struct Sent(Vec<Vec<u8>>);

impl Egress for Sent {
    fn send(&mut self, build: &mut dyn FnMut(&mut [u8]) -> Option<usize>) -> bool {
        let mut buf = vec![0; 2048];
        if let Some(len) = build(&mut buf) {
            buf.truncate(len);
            self.0.push(buf);
        }
        true
    }
}

fn sent_end(out: &mut Sent) -> u32 {
    let packet = out.0.pop().unwrap();
    out.0.clear();
    let Ok(Parsed::Packet(view)) = parse_packet(&packet) else {
        panic!("invalid packet");
    };
    let segment = parse_tcp(view.l4).unwrap();
    segment
        .seq
        .wrapping_add(segment.payload.len() as u32)
        .wrapping_add(u32::from(segment.has(FLAG_SYN)))
}

fn from_peer(stack: &mut TcpStack, out: &mut Sent, flags: u8, seq: u32, ack: u32) {
    let local: SocketAddr = "10.0.0.2:40000".parse().unwrap();
    let remote: SocketAddr = "10.0.0.1:443".parse().unwrap();
    let header = TcpHeader {
        src: remote,
        dst: local,
        seq,
        ack,
        flags,
        window: 65_535,
    };
    let mut packet = [0; 128];
    let len = emit_tcp(
        &mut packet,
        &header,
        &TcpOptions::default(),
        0,
        L4Checksum::Full,
        |_| Some(()),
    )
    .unwrap();
    let Ok(Parsed::Packet(view)) = parse_packet(&packet[..len]) else {
        panic!("invalid peer packet");
    };
    stack.input(view.src, view.dst, view.l4, out, |_, _| Admit::Reject);
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_connection_that_keeps_going_idle_holds_a_bounded_number_of_timers() {
    let mut stack = TcpStack::new(StackConfig::default());
    let mut out = Sent::default();
    let mut stream = stack
        .connect(
            "10.0.0.2:40000".parse().unwrap(),
            "10.0.0.1:443".parse().unwrap(),
            Congestion::Cubic,
        )
        .unwrap();
    stack.poll(&mut out);
    let start = sent_end(&mut out);
    from_peer(&mut stack, &mut out, FLAG_SYN | FLAG_ACK, 999, start);
    stack.poll(&mut out);
    out.0.clear();

    for _ in 0..600 {
        stream.write_all(b"x").await.unwrap();
        stack.poll(&mut out);
        let end = sent_end(&mut out);
        from_peer(&mut stack, &mut out, FLAG_ACK, 1000, end);
        stack.poll(&mut out);
        tokio::time::advance(Duration::from_secs(1)).await;
        stack.poll(&mut out);
        out.0.clear();
    }

    assert_eq!(stack.len(), 1);
    assert!(
        stack.timers.len() <= 2,
        "{} timer entries for one connection after ten minutes",
        stack.timers.len()
    );
}

fn sent_flags(out: &mut Sent) -> Vec<(u8, u32)> {
    out.0
        .drain(..)
        .map(|packet| {
            let Ok(Parsed::Packet(view)) = parse_packet(&packet) else {
                panic!("invalid packet");
            };
            let segment = parse_tcp(view.l4).unwrap();
            (segment.flags, segment.seq)
        })
        .collect()
}

/// A connection reopened on the same addresses in the same clock tick takes the same ISS
/// (RFC 6528), so the peer's SYN-ACK to the first can reach the second before its SYN is out.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_syn_ack_before_the_syn_is_sent_does_not_open_the_connection() {
    let local: SocketAddr = "10.0.0.2:40000".parse().unwrap();
    let remote: SocketAddr = "10.0.0.1:443".parse().unwrap();
    let mut stack = TcpStack::new(StackConfig::default());
    let mut out = Sent::default();
    let first = stack.connect(local, remote, Congestion::Cubic).unwrap();
    stack.poll(&mut out);
    let acked = sent_end(&mut out);
    from_peer(&mut stack, &mut out, FLAG_RST | FLAG_ACK, 0, acked);
    drop(first);
    stack.poll(&mut out);
    out.0.clear();
    let _second = stack.connect(local, remote, Congestion::Cubic).unwrap();
    from_peer(&mut stack, &mut out, FLAG_SYN | FLAG_ACK, 999, acked);
    stack.poll(&mut out);
    let sent: Vec<_> = sent_flags(&mut out)
        .into_iter()
        .map(|(flags, seq)| (flags & (FLAG_SYN | FLAG_RST), seq))
        .collect();
    assert_eq!(
        sent,
        [(FLAG_RST, acked), (FLAG_SYN, acked.wrapping_sub(1))],
        "the SYN-ACK acknowledged a SYN not yet sent"
    );
}

/// A peer still holding an older connection on the same addresses answers the new SYN with a
/// challenge ACK for that connection; only a reset at its ACK number clears it (RFC 9293
/// §3.10.7.3).
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_syn_sent_reset_takes_its_sequence_from_the_unacceptable_ack() {
    let mut stack = TcpStack::new(StackConfig::default());
    let mut out = Sent::default();
    let _stream = stack
        .connect(
            "10.0.0.2:40000".parse().unwrap(),
            "10.0.0.1:443".parse().unwrap(),
            Congestion::Cubic,
        )
        .unwrap();
    stack.poll(&mut out);
    let syn_end = sent_end(&mut out);
    let stale = syn_end.wrapping_add(0x4000_0000);
    from_peer(&mut stack, &mut out, FLAG_ACK, 7_000, stale);
    stack.poll(&mut out);
    assert_eq!(sent_flags(&mut out), [(FLAG_RST, stale)]);

    from_peer(&mut stack, &mut out, FLAG_SYN | FLAG_ACK, 999, syn_end);
    stack.poll(&mut out);
    assert_eq!(sent_flags(&mut out), [(FLAG_ACK, syn_end)]);
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn no_flow_resets_stop_at_the_burst_until_the_next_poll() {
    let mut stack = TcpStack::new(StackConfig::default());
    let mut out = Sent::default();
    for seq in 0..RESET_BURST + 8 {
        from_peer(&mut stack, &mut out, FLAG_ACK, seq, 1);
    }
    assert_eq!(out.0.len(), RESET_BURST as usize);
    out.0.clear();
    let abort = Reset::Abort {
        seq: Seq(5),
        ack: Seq(6),
    };
    stack.send_reset(
        &mut out,
        "10.0.0.2:40000".parse().unwrap(),
        "10.0.0.1:443".parse().unwrap(),
        abort,
    );
    assert_eq!(
        sent_flags(&mut out),
        [(FLAG_RST | FLAG_ACK, 5)],
        "a connection's own reset is not held back by the budget"
    );
    stack.poll(&mut out);
    from_peer(&mut stack, &mut out, FLAG_ACK, 0, 1);
    assert_eq!(sent_flags(&mut out), [(FLAG_RST, 1)]);
}

/// Takes every segment. Once given the stack, the driver handles a peer segment while the second
/// one is written: an ACK of the first, with the ring then full, or with `fin` the peer's FIN.
#[derive(Default)]
struct DirectRing {
    stack: std::sync::OnceLock<std::sync::Weak<std::sync::Mutex<TcpStack>>>,
    taken: std::sync::Mutex<Vec<Vec<u8>>>,
    interrupted: std::sync::atomic::AtomicBool,
    fin: bool,
}

impl DirectTxSink for DirectRing {
    fn try_send_tcp_with(
        &self,
        total: usize,
        fill: &mut dyn FnMut(&mut [u8]),
    ) -> io::Result<usize> {
        let mut taken = self.taken.lock().unwrap();
        if let Some(stack) = self.stack.get()
            && !taken.is_empty()
        {
            // Once only: three duplicates would start loss recovery and hide the skipped bytes.
            if !self
                .interrupted
                .swap(true, std::sync::atomic::Ordering::Relaxed)
            {
                let end = sent_end(&mut Sent(taken.clone()));
                let stack = stack.upgrade().unwrap();
                let mut stack = stack.lock().unwrap();
                let (flags, ack) = if self.fin {
                    (FLAG_ACK | FLAG_FIN, end.wrapping_sub(536))
                } else {
                    (FLAG_ACK, end)
                };
                from_peer(&mut stack, &mut Sent::default(), flags, 1000, ack);
            }
            if !self.fin {
                return Err(io::ErrorKind::WouldBlock.into());
            }
        }
        let mut packet = vec![0; total];
        fill(&mut packet);
        taken.push(packet);
        Ok(total)
    }
}

fn established_with(ring: &Arc<DirectRing>) -> (TcpStack, NetStream) {
    let sink: Arc<dyn DirectTxSink> = Arc::<DirectRing>::clone(ring);
    let mut stack = TcpStack::new(StackConfig::default()).with_direct_tx(Some(sink));
    let mut out = Sent::default();
    let stream = stack
        .connect(
            "10.0.0.2:40000".parse().unwrap(),
            "10.0.0.1:443".parse().unwrap(),
            Congestion::Cubic,
        )
        .unwrap();
    stack.poll(&mut out);
    let start = sent_end(&mut out);
    from_peer(&mut stack, &mut out, FLAG_SYN | FLAG_ACK, 999, start);
    stack.poll(&mut out);
    (stack, stream)
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn an_ack_during_a_direct_burst_does_not_skip_what_the_full_ring_refused() {
    let ring = Arc::new(DirectRing::default());
    let (stack, mut stream) = established_with(&ring);
    let stack = Arc::new(std::sync::Mutex::new(stack));
    assert!(ring.stack.set(Arc::downgrade(&stack)).is_ok());

    stream.write_all(&[7; 1000]).await.unwrap();
    let mut direct = Sent(ring.taken.lock().unwrap().clone());
    assert_eq!(direct.0.len(), 1, "the ring took one segment");
    let refused_from = sent_end(&mut direct);

    let mut out = Sent::default();
    stack.lock().unwrap().poll(&mut out);
    let packet = out.0.first().expect("the refused bytes were skipped");
    let Ok(Parsed::Packet(view)) = parse_packet(packet) else {
        panic!("invalid packet");
    };
    let segment = parse_tcp(view.l4).unwrap();
    assert_eq!(segment.seq, refused_from);
    assert_eq!(segment.payload, [7; 1000 - 536]);
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_fin_during_a_direct_burst_is_still_acknowledged() {
    let ring = Arc::new(DirectRing {
        fin: true,
        ..DirectRing::default()
    });
    let (stack, mut stream) = established_with(&ring);
    let stack = Arc::new(std::sync::Mutex::new(stack));
    assert!(ring.stack.set(Arc::downgrade(&stack)).is_ok());

    stream.write_all(&[7; 1000]).await.unwrap();
    assert_eq!(ring.taken.lock().unwrap().len(), 2);

    let mut out = Sent::default();
    stack.lock().unwrap().poll(&mut out);
    let packet = out.0.first().expect("the FIN is never acknowledged");
    let Ok(Parsed::Packet(view)) = parse_packet(packet) else {
        panic!("invalid packet");
    };
    assert_eq!(parse_tcp(view.l4).unwrap().ack, 1001);
}

#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn a_direct_send_is_recorded_at_the_time_the_caller_sent_it() {
    let ring = Arc::new(DirectRing::default());
    let (stack, mut stream) = established_with(&ring);
    tokio::time::advance(Duration::from_millis(3)).await;
    let sent_at = stack.now();
    stream.write_all(&[7; 100]).await.unwrap();
    tokio::time::advance(Duration::from_millis(5)).await;

    let conn = stack.slots[0].conn.as_ref().unwrap();
    let state = conn.shared.lock();
    assert_eq!(state.direct_sent.len(), 1);
    assert_eq!(state.direct_sent[0].at, sent_at);
}
