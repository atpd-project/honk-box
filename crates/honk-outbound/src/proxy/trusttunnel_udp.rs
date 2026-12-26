//! One UDP flow in its own TrustTunnel `_udp2` stream.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};

use async_trait::async_trait;
use bytes::{Buf, BytesMut};
use honk_proto_trusttunnel::{CodecError, decode_udp_reply_from, encode_udp_frame};
use tokio::io::{AsyncReadExt, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::sync::Mutex;

use super::{AsyncReadWrite, FramePoison, PacketRejection, PacketTransport};
use crate::runtime::flow_observation::request_write;

type Stream = Box<dyn AsyncReadWrite>;

/// Tells the flows of one stream apart, and this stream has only one.
const SOURCE: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);

pub(super) struct Udp2Transport {
    reader: Mutex<(ReadHalf<Stream>, BytesMut)>,
    writer: Mutex<WriteHalf<Stream>>,
    poison: FramePoison,
    target: SocketAddr,
}

impl Udp2Transport {
    pub(super) fn new(stream: Stream, target: SocketAddr) -> Self {
        let (reader, writer) = tokio::io::split(stream);
        Self {
            reader: Mutex::new((reader, BytesMut::new())),
            writer: Mutex::new(writer),
            poison: FramePoison::default(),
            target,
        }
    }

    fn frame(&self, data: &[u8]) -> io::Result<BytesMut> {
        let mut frame = BytesMut::new();
        encode_udp_frame(SOURCE, self.target, "", data, &mut frame)
            .map_err(|_| PacketRejection::InvalidSize)?;
        Ok(frame)
    }
}

impl std::fmt::Debug for Udp2Transport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Udp2Transport")
            .field("target", &self.target)
            .finish_non_exhaustive()
    }
}

#[async_trait]
impl PacketTransport for Udp2Transport {
    fn relay_addr(&self) -> SocketAddr {
        self.target
    }

    async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
        let frame = self.frame(data)?;
        let mut writer = self.writer.lock().await;
        let guard = self.poison.begin(None)?;
        writer.write_all(&frame).await?;
        writer.flush().await?;
        guard.complete();
        Ok(())
    }

    async fn send_packet_confirmed(&self, data: &[u8]) -> io::Result<()> {
        request_write(std::pin::pin!(self.send_packet(data))).await
    }

    async fn send_packet_checked(
        &self,
        data: &[u8],
        current: &(dyn Fn() -> bool + Send + Sync),
    ) -> io::Result<()> {
        let frame = self.frame(data)?;
        let mut writer = self.writer.lock().await;
        // Both HTTP versions report the bytes they queued, so nothing is sent before that.
        let write = self
            .poison
            .write_checked(&mut *writer, &frame, None, false, current);
        request_write(std::pin::pin!(write)).await
    }

    async fn recv_packet(&self, output: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let mut reader = self.reader.lock().await;
        let (stream, buffered) = &mut *reader;
        loop {
            let reply = decode_udp_reply_from(buffered)
                .map_err(|err: CodecError| io::Error::new(io::ErrorKind::InvalidData, err))?;
            if let Some((from, payload, used)) = reply {
                let size = payload.len().min(output.len());
                output[..size].copy_from_slice(&payload[..size]);
                buffered.advance(used);
                return Ok((size, from));
            }
            buffered.reserve(16 * 1024);
            if stream.read_buf(buffered).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
        }
    }
}
