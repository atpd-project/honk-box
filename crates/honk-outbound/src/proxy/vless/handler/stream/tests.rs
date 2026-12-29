use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::io::AsyncReadExt as _;

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::BytesMut;
use honk_proto_vless::vision_tls::Terminal;
use tokio::io::{AsyncRead, ReadBuf};

use super::direct_io::DirectIo;
use super::vision::{VISION_COMMAND_DIRECT, VisionStream, encode_frame};

#[derive(Debug)]
struct SplitDirectReader {
    framed: VecDeque<u8>,
    direct: VecDeque<u8>,
    framed_chunks: VecDeque<usize>,
    direct_chunk: usize,
    direct_polls: Arc<AtomicUsize>,
}

impl AsyncRead for SplitDirectReader {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let limit = self.framed_chunks.pop_front().unwrap_or(self.framed.len());
        let count = limit.min(self.framed.len()).min(buf.remaining());
        let (front, _) = self.framed.as_slices();
        buf.put_slice(&front[..count]);
        self.framed.drain(..count);
        Poll::Ready(Ok(()))
    }
}

impl DirectIo for SplitDirectReader {
    fn poll_direct_read(
        mut self: Pin<&mut Self>,
        _cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Option<Poll<io::Result<()>>> {
        self.direct_polls.fetch_add(1, Ordering::Relaxed);
        let count = self
            .direct_chunk
            .min(self.direct.len())
            .min(buf.remaining());
        let (front, _) = self.direct.as_slices();
        buf.put_slice(&front[..count]);
        self.direct.drain(..count);
        Some(Poll::Ready(Ok(())))
    }
}

#[tokio::test]
async fn direct_waits_for_partial_frame_and_buffered_plaintext() {
    let uuid = [7_u8; 16];
    let mut framed = uuid.to_vec();
    framed.extend_from_slice(&[VISION_COMMAND_DIRECT, 0, 7, 0, 1]);
    framed.extend_from_slice(b"framed-");
    framed.push(0);
    framed.extend_from_slice(b"buffered-");
    let direct_polls = Arc::new(AtomicUsize::new(0));
    let reader = SplitDirectReader {
        framed: framed.into(),
        direct: b"direct".iter().copied().collect(),
        framed_chunks: vec![18, usize::MAX].into(),
        direct_chunk: 1,
        direct_polls: Arc::clone(&direct_polls),
    };
    let mut stream = VisionStream::new(reader, uuid);
    let mut output = Vec::new();

    stream.read_to_end(&mut output).await.unwrap();

    assert_eq!(output, b"framed-buffered-direct");
    assert!(direct_polls.load(Ordering::Relaxed) > 1);
}

#[test]
fn encode_frame_fills_random_padding_bytes() {
    let mut a = BytesMut::new();
    let mut b = BytesMut::new();
    encode_frame(&mut a, Terminal::Continue, b"hi", true);
    encode_frame(&mut b, Terminal::Continue, b"hi", true);
    let pad_a = &a[5 + 2..];
    let pad_b = &b[5 + 2..];
    assert!(pad_a.len() >= 898);
    assert!(pad_a.iter().any(|&byte| byte != 0));
    assert_ne!(pad_a, pad_b);
}
