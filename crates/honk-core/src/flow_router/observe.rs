//! Userspace TCP/UDP flow observation wrapper for [`super::FlowRouter`].

use super::{decide::FlowDecision, source::FlowSnapshot};
use honk_inbound::TargetAddr;
use honk_outbound::proxy::{AsyncReadWrite, PacketTransport};
use std::{io, net::SocketAddr, sync::Arc};

#[cfg(feature = "native_api")]
mod active {
    use super::*;
    use crate::observe::{
        flows::FlowGuard,
        vocab::{ConnectionMilestone, ConnectionState, Network},
    };
    use honk_adapter::QuicSendToken;
    use std::{
        fmt,
        pin::Pin,
        sync::atomic::{AtomicBool, Ordering},
        task::{Context, Poll},
        time::Duration,
    };
    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

    pub(crate) struct FlowRecord {
        guard: Option<FlowGuard>,
    }

    impl FlowRecord {
        #[cfg(test)]
        pub(crate) fn none() -> Self {
            Self { guard: None }
        }

        pub(crate) fn begin(
            snap: &FlowSnapshot,
            udp: bool,
            src: SocketAddr,
            target: &TargetAddr,
        ) -> Self {
            let network = if udp { Network::Udp } else { Network::Tcp };
            let guard = snap.native.as_ref().and_then(|obs| match target {
                TargetAddr::Ip(dst) => obs.flows.begin(network, src, *dst),
                TargetAddr::Domain(host, port) => {
                    obs.flows.begin_domain(network, src, host.clone(), *port)
                }
            });
            Self { guard }
        }

        pub(crate) fn record_decision(&self, dec: &FlowDecision, proxy: &str) {
            let Some(guard) = &self.guard else {
                return;
            };
            let mut chain = dec.selection_chain.clone();
            if chain.is_empty() || chain.last().map(String::as_str) != Some(proxy) {
                chain.push(proxy.to_owned());
            }
            guard.selected(chain);
            guard.transition(
                ConnectionState::Active,
                "connected",
                ConnectionMilestone::TargetConfirmed,
                None,
            );
        }

        pub(crate) fn finish_err(&mut self, err: &io::Error) {
            if let Some(guard) = self.guard.take() {
                let (state, reason) = if err.kind() == io::ErrorKind::PermissionDenied {
                    (ConnectionState::Blocked, "blocked")
                } else {
                    (ConnectionState::Failed, "dial_failed")
                };
                guard.finish(state, reason);
            }
        }

        pub(crate) fn wrap_stream(
            mut self,
            inner: Box<dyn AsyncReadWrite>,
        ) -> Box<dyn AsyncReadWrite> {
            match self.guard.take() {
                Some(guard) => Box::new(ObservedStream {
                    inner,
                    guard: Some(guard),
                    read_eof: false,
                    write_shutdown: false,
                }),
                None => inner,
            }
        }

        pub(crate) fn wrap_packets(
            mut self,
            inner: Arc<dyn PacketTransport>,
        ) -> Arc<dyn PacketTransport> {
            match self.guard.take() {
                Some(guard) => Arc::new(ObservedPacketTransport {
                    inner,
                    guard,
                    had_io: AtomicBool::new(false),
                }),
                None => inner,
            }
        }
    }

    struct ObservedStream {
        inner: Box<dyn AsyncReadWrite>,
        guard: Option<FlowGuard>,
        read_eof: bool,
        write_shutdown: bool,
    }

    impl fmt::Debug for ObservedStream {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ObservedStream")
                .field("inner", &self.inner)
                .finish()
        }
    }

    impl ObservedStream {
        fn maybe_finish_clean(&mut self) {
            if self.read_eof
                && self.write_shutdown
                && let Some(guard) = self.guard.take()
            {
                guard.finish(ConnectionState::Closed, "closed");
            }
        }
    }

    impl Drop for ObservedStream {
        fn drop(&mut self) {
            if let Some(guard) = self.guard.take() {
                let (state, reason) = if self.read_eof || self.write_shutdown {
                    (ConnectionState::Closed, "closed")
                } else {
                    (ConnectionState::Failed, "cancelled")
                };
                guard.finish(state, reason);
            }
        }
    }

    impl AsyncRead for ObservedStream {
        fn poll_read(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            let before = buf.filled().len();
            let poll = Pin::new(&mut *self.inner).poll_read(cx, buf);
            if let Poll::Ready(Ok(())) = &poll {
                if buf.filled().len() == before {
                    self.read_eof = true;
                    self.maybe_finish_clean();
                } else if let Some(guard) = &self.guard {
                    let _ = guard.first_reply();
                }
            }
            poll
        }
    }

    impl AsyncWrite for ObservedStream {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            let poll = Pin::new(&mut *self.inner).poll_write(cx, buf);
            if let Poll::Ready(Ok(n)) = &poll
                && *n > 0
                && let Some(guard) = &self.guard
            {
                guard.accepted_send();
            }
            poll
        }

        fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Pin::new(&mut *self.inner).poll_flush(cx)
        }

        fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            let poll = Pin::new(&mut *self.inner).poll_shutdown(cx);
            if let Poll::Ready(Ok(())) = &poll {
                self.write_shutdown = true;
                self.maybe_finish_clean();
            }
            poll
        }
    }

    struct ObservedPacketTransport {
        inner: Arc<dyn PacketTransport>,
        guard: FlowGuard,
        had_io: AtomicBool,
    }

    impl fmt::Debug for ObservedPacketTransport {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("ObservedPacketTransport")
                .field("inner", &self.inner)
                .finish()
        }
    }

    impl Drop for ObservedPacketTransport {
        fn drop(&mut self) {
            let (state, reason) = if self.had_io.load(Ordering::Relaxed) {
                (ConnectionState::Closed, "closed")
            } else {
                (ConnectionState::Failed, "cancelled")
            };
            self.guard.finish(state, reason);
        }
    }

    #[async_trait::async_trait]
    impl PacketTransport for ObservedPacketTransport {
        fn relay_addr(&self) -> SocketAddr {
            self.inner.relay_addr()
        }
        fn allows_full_cone_replies(&self) -> bool {
            self.inner.allows_full_cone_replies()
        }
        fn send_timeout(&self) -> Duration {
            self.inner.send_timeout()
        }
        fn record_quic_send_started(&self) -> QuicSendToken {
            self.inner.record_quic_send_started()
        }
        fn record_quic_send_success(&self, token: QuicSendToken) {
            self.inner.record_quic_send_success(token);
        }
        fn record_quic_send_timeout(&self, token: QuicSendToken) {
            self.inner.record_quic_send_timeout(token);
        }
        fn record_quic_send_failure(&self, token: QuicSendToken) {
            self.inner.record_quic_send_failure(token);
        }
        fn quic_path_stalled(&self) -> bool {
            self.inner.quic_path_stalled()
        }
        fn send_timeout_is_congestion(&self) -> bool {
            self.inner.send_timeout_is_congestion()
        }
        fn try_send_packet(&self, data: &[u8]) -> io::Result<Option<()>> {
            let res = self.inner.try_send_packet(data);
            if matches!(res, Ok(Some(()))) {
                self.had_io.store(true, Ordering::Relaxed);
                self.guard.accepted_send();
            }
            res
        }
        async fn send_packet(&self, data: &[u8]) -> io::Result<()> {
            let res = self.inner.send_packet(data).await;
            if res.is_ok() {
                self.had_io.store(true, Ordering::Relaxed);
                self.guard.accepted_send();
            }
            res
        }
        async fn send_packet_confirmed(&self, data: &[u8]) -> io::Result<()> {
            let res = self.inner.send_packet_confirmed(data).await;
            if res.is_ok() {
                self.had_io.store(true, Ordering::Relaxed);
                self.guard.accepted_send();
            }
            res
        }
        async fn send_packet_checked(
            &self,
            data: &[u8],
            current: &(dyn Fn() -> bool + Send + Sync),
        ) -> io::Result<()> {
            let res = self.inner.send_packet_checked(data, current).await;
            if res.is_ok() {
                self.had_io.store(true, Ordering::Relaxed);
                self.guard.accepted_send();
            }
            res
        }
        async fn recv_packet(&self, buf: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
            let res = self.inner.recv_packet(buf).await;
            if res.is_ok() {
                self.had_io.store(true, Ordering::Relaxed);
                let _ = self.guard.first_reply();
            }
            res
        }
    }
}

#[cfg(not(feature = "native_api"))]
mod active {
    use super::*;

    pub(crate) struct FlowRecord;

    impl FlowRecord {
        #[cfg(test)]
        pub(crate) fn none() -> Self {
            Self
        }

        pub(crate) fn begin(
            _snap: &FlowSnapshot,
            _udp: bool,
            _src: SocketAddr,
            _target: &TargetAddr,
        ) -> Self {
            Self
        }
        pub(crate) fn record_decision(&self, _dec: &FlowDecision, _proxy: &str) {}
        pub(crate) fn finish_err(&mut self, _err: &io::Error) {}
        pub(crate) fn wrap_stream(self, inner: Box<dyn AsyncReadWrite>) -> Box<dyn AsyncReadWrite> {
            inner
        }
        pub(crate) fn wrap_packets(
            self,
            inner: Arc<dyn PacketTransport>,
        ) -> Arc<dyn PacketTransport> {
            inner
        }
    }
}

pub(crate) use active::FlowRecord;
