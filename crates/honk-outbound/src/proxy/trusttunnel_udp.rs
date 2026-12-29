//! UDP of one client source in a TrustTunnel `_udp2` stream.

use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::AtomicBool;

use async_trait::async_trait;
use bytes::{Buf, BytesMut};
use honk_proto_trusttunnel::{CodecError, decode_udp_reply_from, encode_udp_frame};
use tokio::io::{AsyncReadExt, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::sync::Mutex;

use super::{AsyncReadWrite, FramePoison, MultiTargetTransport, PacketRejection, PacketTransport};
use crate::runtime::flow_observation::request_write;

type Stream = Box<dyn AsyncReadWrite>;

/// Tells the sources of one stream apart, and this stream has only one.
const SOURCE: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::UNSPECIFIED), 0);

pub(super) struct Udp2Transport {
    reader: Mutex<(ReadHalf<Stream>, BytesMut)>,
    writer: Mutex<WriteHalf<Stream>>,
    poison: FramePoison,
    /// The destination it was dialed for; its address is unspecified when only a name is known.
    requested: SocketAddr,
    /// `requested` with the address its name resolved to.
    target: SocketAddr,
}

impl Udp2Transport {
    pub(super) fn new(stream: Stream, requested: SocketAddr, target: SocketAddr) -> Self {
        let (reader, writer) = tokio::io::split(stream);
        Self {
            reader: Mutex::new((reader, BytesMut::new())),
            writer: Mutex::new(writer),
            poison: FramePoison::default(),
            requested,
            target,
        }
    }

    async fn send_inner(
        &self,
        target: SocketAddr,
        data: &[u8],
        confirmed: bool,
        admitted: Option<&AtomicBool>,
        current: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> io::Result<()> {
        let target = if target == self.requested {
            self.target
        } else {
            target
        };
        let mut frame = BytesMut::new();
        encode_udp_frame(SOURCE, target, "", data, &mut frame)
            .map_err(|_| PacketRejection::InvalidSize)?;
        let mut writer = self.writer.lock().await;
        let write = async {
            if let Some(current) = current {
                // Both HTTP versions report the bytes they queued, so nothing is sent before that.
                return self
                    .poison
                    .write_checked(&mut *writer, &frame, admitted, false, current)
                    .await;
            }
            let guard = self.poison.begin(admitted)?;
            writer.write_all(&frame).await?;
            writer.flush().await?;
            guard.complete();
            Ok(())
        };
        if confirmed {
            request_write(std::pin::pin!(write)).await
        } else {
            write.await
        }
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

    fn allows_full_cone_replies(&self) -> bool {
        true
    }

    async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
        self.send_inner(self.target, data, false, None, None).await
    }

    async fn send_packet_confirmed(&self, data: &[u8]) -> io::Result<()> {
        self.send_inner(self.target, data, true, None, None).await
    }

    async fn send_packet_checked(
        &self,
        data: &[u8],
        current: &(dyn Fn() -> bool + Send + Sync),
    ) -> io::Result<()> {
        self.send_inner(self.target, data, true, None, Some(current))
            .await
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

#[async_trait]
impl MultiTargetTransport for Udp2Transport {
    async fn send_to(
        &self,
        target: SocketAddr,
        _domain: Option<&str>,
        data: &[u8],
        confirmed: bool,
        admitted: Option<&AtomicBool>,
    ) -> io::Result<()> {
        self.send_inner(target, data, confirmed, admitted, None)
            .await
    }

    async fn send_to_checked(
        &self,
        target: SocketAddr,
        _domain: Option<&str>,
        data: &[u8],
        admitted: Option<&AtomicBool>,
        current: &(dyn Fn() -> bool + Send + Sync),
    ) -> io::Result<()> {
        self.send_inner(target, data, true, admitted, Some(current))
            .await
    }

    fn frame_stream_torn(&self) -> bool {
        self.poison.is_set()
    }
}
