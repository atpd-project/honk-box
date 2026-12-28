//! Bidirectional TCP relay, adaptive buffer promotion, and plain-TCP splice dispatch.

use std::io;
use std::sync::Arc;

use honk_adapter::AsyncReadWrite;
use honk_transport::tasks::AbortOnDrop;
use tracing::warn;

#[cfg(target_os = "linux")]
use crate::splice;

#[cfg(target_os = "linux")]
async fn relay_plain_tcp(a: tokio::net::TcpStream, b: tokio::net::TcpStream, label: &str) {
    splice::relay_tcp_splice(a, b, label).await;
}

#[cfg(target_os = "linux")]
async fn relay_plain_tcp_tracked(
    a: tokio::net::TcpStream,
    b: tokio::net::TcpStream,
    counters: Option<(
        Arc<std::sync::atomic::AtomicU64>,
        Arc<std::sync::atomic::AtomicU64>,
    )>,
    label: &str,
) {
    splice::relay_tcp_splice_tracked(a, b, counters, label).await;
}

#[cfg(not(target_os = "linux"))]
async fn relay_plain_tcp_tracked(
    a: tokio::net::TcpStream,
    b: tokio::net::TcpStream,
    counters: Option<(
        Arc<std::sync::atomic::AtomicU64>,
        Arc<std::sync::atomic::AtomicU64>,
    )>,
    label: &str,
) {
    copy_plain_tcp(a, b, counters, label).await;
}

#[cfg(not(target_os = "linux"))]
async fn relay_plain_tcp(a: tokio::net::TcpStream, b: tokio::net::TcpStream, label: &str) {
    copy_plain_tcp(a, b, None, label).await;
}

/// Relays through userspace buffers, counting `(a to b, b to a)` as it goes.
pub(crate) async fn copy_plain_tcp(
    mut a: tokio::net::TcpStream,
    mut b: tokio::net::TcpStream,
    counters: Option<(
        Arc<std::sync::atomic::AtomicU64>,
        Arc<std::sync::atomic::AtomicU64>,
    )>,
    label: &str,
) {
    let (mut a2b, mut b2a) = (CopyDir::new(&[]), CopyDir::new(&[]));
    if let Some((up, down)) = counters {
        a2b.counter = Some(up);
        b2a.counter = Some(down);
    }
    if let Err(err) =
        tokio::task::coop::unconstrained(copy_both(&mut a, &mut b, &mut a2b, &mut b2a)).await
    {
        warn!(inbound = label, error = %err, "inbound TCP relay ended with error");
    }
}

async fn relay_vless_plain_then_fast(
    mut tcp_a: tokio::net::TcpStream,
    mut boxed_b: Box<dyn AsyncReadWrite>,
    label: &str,
) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let mut c2s_buf = [0u8; 4096];
    let mut s2c_buf = [0u8; 16 * 1024];
    let mut c2s_eof = false;

    loop {
        let s2c_res = if c2s_eof {
            boxed_b.read(&mut s2c_buf).await
        } else {
            tokio::select! {
                biased;
                res = tcp_a.read(&mut c2s_buf) => {
                    match res {
                        Ok(0) => {
                            c2s_eof = true;
                            let _ = boxed_b.shutdown().await;
                        }
                        Ok(n) => {
                            if let Err(err) = boxed_b.write_all(&c2s_buf[..n]).await {
                                warn!(inbound = label, error = %err, "VLESS plain client handshake write failed");
                                return;
                            }
                        }
                        Err(err) => {
                            warn!(inbound = label, error = %err, "VLESS plain client handshake read failed");
                            return;
                        }
                    }
                    continue;
                }
                res = boxed_b.read(&mut s2c_buf) => res,
            }
        };

        match s2c_res {
            Ok(0) => {
                let _ = tcp_a.shutdown().await;
                return;
            }
            Ok(n) => {
                if let Err(err) = tcp_a.write_all(&s2c_buf[..n]).await {
                    warn!(inbound = label, error = %err, "VLESS plain client response forward failed");
                    return;
                }
                match honk_outbound::proxy::try_unwrap_plain_tcp(boxed_b) {
                    Ok((tcp_b, _guard)) => {
                        if c2s_eof {
                            // Client already closed its write half; drain remaining server -> client via splice/copy.
                            let mut tcp_b = tcp_b;
                            let _ = tokio::io::copy(&mut tcp_b, &mut tcp_a).await;
                            let _ = tcp_a.shutdown().await;
                        } else {
                            relay_plain_tcp(tcp_a, tcp_b, label).await;
                        }
                        return;
                    }
                    Err(mut still_wrapped) => {
                        warn!(
                            inbound = label,
                            "VLESS plain unwrap failed; falling back to copy_bidirectional"
                        );
                        if let Err(err) = tokio::io::copy_bidirectional_with_sizes(
                            &mut tcp_a,
                            &mut still_wrapped,
                            256 * 1024,
                            256 * 1024,
                        )
                        .await
                        {
                            warn!(inbound = label, error = %err, "inbound TCP relay ended with error");
                        }
                        return;
                    }
                }
            }
            Err(err) => {
                warn!(inbound = label, error = %err, "VLESS plain server handshake read failed");
                return;
            }
        }
    }
}

/// Sends the bytes that sniffing took from the client. The flush matters: the relay
/// flushes only after its own writes, and the client may be waiting for an answer.
pub(crate) async fn send_sniffed(
    upstream: &mut (impl tokio::io::AsyncWrite + Unpin),
    sniffed: &[u8],
) -> io::Result<()> {
    use tokio::io::AsyncWriteExt;
    if sniffed.is_empty() {
        return Ok(());
    }
    upstream.write_all(sniffed).await?;
    upstream.flush().await
}

pub async fn relay_bidirectional<A, B>(a: A, b: B, label: &str)
where
    A: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + 'static,
    B: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + 'static,
{
    relay_bidirectional_with_reply_prefix(a, b, &[], label).await;
}

pub(crate) async fn relay_bidirectional_with_reply_prefix<A, B>(
    a: A,
    b: B,
    reply_prefix: &[u8],
    label: &str,
) where
    A: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + 'static,
    B: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + 'static,
{
    let (mut a, mut b) = {
        use std::any::{Any, TypeId};
        use tokio::io::AsyncWriteExt;
        use tokio::net::TcpStream;

        if TypeId::of::<A>() == TypeId::of::<TcpStream>()
            && TypeId::of::<B>() == TypeId::of::<Box<dyn AsyncReadWrite>>()
        {
            let boxed_b = *(Box::new(b) as Box<dyn Any>)
                .downcast::<Box<dyn AsyncReadWrite>>()
                .expect("checked TypeId");
            if (*boxed_b).as_any().is::<honk_adapter::GuardedPlainTcp>() {
                let guarded = *boxed_b
                    .into_any()
                    .downcast::<honk_adapter::GuardedPlainTcp>()
                    .expect("checked GuardedPlainTcp");
                let mut tcp_a = *(Box::new(a) as Box<dyn Any>)
                    .downcast::<TcpStream>()
                    .expect("checked TypeId");
                if !reply_prefix.is_empty()
                    && let Err(err) = tcp_a.write_all(reply_prefix).await
                {
                    warn!(
                        inbound = label,
                        error = %err,
                        "inbound TCP reply prefix write failed"
                    );
                    return;
                }
                let _guard = guarded.guard;
                tokio::select! {
                    biased;
                    _ = guarded.close.closed() => {}
                    () = relay_plain_tcp_tracked(
                        tcp_a,
                        guarded.stream,
                        Some((guarded.upload, guarded.download)),
                        label,
                    ) => {}
                }
                return;
            }
            match honk_outbound::proxy::try_unwrap_plain_tcp(boxed_b) {
                Ok((tcp_b, _guard)) => {
                    let mut tcp_a = *(Box::new(a) as Box<dyn Any>)
                        .downcast::<TcpStream>()
                        .expect("checked TypeId");
                    if !reply_prefix.is_empty()
                        && let Err(err) = tcp_a.write_all(reply_prefix).await
                    {
                        warn!(
                            inbound = label,
                            error = %err,
                            "inbound TCP reply prefix write failed"
                        );
                        return;
                    }
                    relay_plain_tcp(tcp_a, tcp_b, label).await;
                    return;
                }
                Err(boxed_b) => {
                    if let Some(runtime) = honk_outbound::proxy::relay_runtime(&*boxed_b) {
                        let tcp_a = *(Box::new(a) as Box<dyn Any>)
                            .downcast::<TcpStream>()
                            .expect("checked TypeId");
                        relay_on_runtime(runtime, tcp_a, boxed_b, reply_prefix, label).await;
                        return;
                    }
                    if reply_prefix.is_empty()
                        && honk_outbound::proxy::is_plain_vless_tcp(&*boxed_b)
                    {
                        let tcp_a = *(Box::new(a) as Box<dyn Any>)
                            .downcast::<TcpStream>()
                            .expect("checked TypeId");
                        Box::pin(relay_vless_plain_then_fast(tcp_a, boxed_b, label)).await;
                        return;
                    }
                    let b = *(Box::new(boxed_b) as Box<dyn Any>)
                        .downcast::<B>()
                        .expect("original B");
                    (a, b)
                }
            }
        } else {
            (a, b)
        }
    };

    if let Err(err) = Box::pin(tokio::task::coop::unconstrained(
        adaptive_copy_bidirectional(&mut a, &mut b, reply_prefix),
    ))
    .await
    {
        warn!(inbound = label, error = %err, "inbound TCP relay ended with error");
    }
}

/// Relays on `runtime` instead of the caller's, moving the inbound socket's
/// registration there; aborting the caller aborts the relay.
async fn relay_on_runtime(
    runtime: tokio::runtime::Handle,
    a: tokio::net::TcpStream,
    mut b: Box<dyn honk_adapter::AsyncReadWrite>,
    reply_prefix: &[u8],
    label: &str,
) {
    let a = match a.into_std() {
        Ok(a) => a,
        Err(err) => {
            warn!(inbound = label, error = %err, "inbound TCP relay handoff failed");
            return;
        }
    };
    let reply_prefix = reply_prefix.to_vec();
    let task = runtime.spawn(async move {
        let mut a = tokio::net::TcpStream::from_std(a)?;
        tokio::task::coop::unconstrained(adaptive_copy_bidirectional(&mut a, &mut b, &reply_prefix))
            .await
    });
    let _abort = AbortOnDrop(Some(task.abort_handle()));
    match task.await {
        Ok(Ok(())) => {}
        Ok(Err(err)) => warn!(inbound = label, error = %err, "inbound TCP relay ended with error"),
        Err(err) if err.is_cancelled() => {}
        Err(err) => warn!(inbound = label, error = %err, "inbound TCP relay task failed"),
    }
}

#[cfg(feature = "server_inbounds")]
pub(crate) async fn copy_one_way_adaptive<R, W>(reader: &mut R, writer: &mut W) -> io::Result<()>
where
    R: tokio::io::AsyncRead + Unpin,
    W: tokio::io::AsyncWrite + Unpin,
{
    let mut dir = CopyDir::new(&[]);
    tokio::task::coop::unconstrained(std::future::poll_fn(|cx| dir.poll_step(cx, reader, writer)))
        .await
}

/// Inline stack/future head pre-reader avoiding a `512 B` heap `BufReader` and
/// `Vec` copy on every accepted VLESS/Trojan connection.
#[cfg(feature = "server_inbounds")]
pub(crate) struct HeadBuf<S> {
    inner: S,
    buf: [u8; 512],
    pos: usize,
    len: usize,
    bypass: bool,
}

#[cfg(feature = "server_inbounds")]
impl<S> HeadBuf<S> {
    pub(crate) fn new(inner: S) -> Self {
        Self {
            inner,
            buf: [0u8; 512],
            pos: 0,
            len: 0,
            bypass: false,
        }
    }

    pub(crate) fn get_mut(&mut self) -> &mut S {
        &mut self.inner
    }

    pub(crate) fn finish_head(&mut self) {
        self.bypass = true;
    }

    pub(crate) fn into_parts(self) -> (S, [u8; 512], usize, usize) {
        (self.inner, self.buf, self.pos, self.len)
    }
}

#[cfg(feature = "server_inbounds")]
impl<S: tokio::io::AsyncRead + Unpin> tokio::io::AsyncRead for HeadBuf<S> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        dst: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        use std::task::{Poll, ready};

        let this = self.as_mut().get_mut();
        if this.pos < this.len {
            let n = dst.remaining().min(this.len - this.pos);
            dst.put_slice(&this.buf[this.pos..this.pos + n]);
            this.pos += n;
            return Poll::Ready(Ok(()));
        }
        if this.bypass || dst.remaining() >= this.buf.len() {
            return std::pin::Pin::new(&mut this.inner).poll_read(cx, dst);
        }
        let mut rb = tokio::io::ReadBuf::new(&mut this.buf);
        ready!(std::pin::Pin::new(&mut this.inner).poll_read(cx, &mut rb))?;
        let filled = rb.filled().len();
        if filled == 0 {
            return Poll::Ready(Ok(()));
        }
        let n = dst.remaining().min(filled);
        dst.put_slice(&this.buf[..n]);
        this.pos = n;
        this.len = filled;
        Poll::Ready(Ok(()))
    }
}

#[cfg(feature = "server_inbounds")]
impl<S: tokio::io::AsyncWrite + Unpin> tokio::io::AsyncWrite for HeadBuf<S> {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<io::Result<usize>> {
        std::pin::Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

const RELAY_BUF_MIN: usize = 4 * 1024;
// 288 KiB = 294,912 bytes: fits four max SS-2022 wire chunks (4 × 65,569 = 262,276 bytes)
// plus carry headroom so steady-state reads avoid ~65 KiB tail double-copy.
const RELAY_BUF_MAX: usize = 288 * 1024;
#[cfg(target_os = "windows")]
const RELAY_POLL_BUDGET: usize = 2 * 1024 * 1024;
#[cfg(not(target_os = "windows"))]
const RELAY_POLL_BUDGET: usize = 4 * 1024 * 1024;

#[allow(clippy::large_enum_variant)]
enum RelayBuf {
    Inline([std::mem::MaybeUninit<u8>; RELAY_BUF_MIN]),
    Bulk(Box<[std::mem::MaybeUninit<u8>]>),
}

impl RelayBuf {
    fn inline() -> Self {
        Self::Inline([std::mem::MaybeUninit::uninit(); RELAY_BUF_MIN])
    }

    fn as_slice(&self) -> &[std::mem::MaybeUninit<u8>] {
        match self {
            Self::Inline(buf) => buf,
            Self::Bulk(buf) => buf,
        }
    }

    fn as_mut_slice(&mut self) -> &mut [std::mem::MaybeUninit<u8>] {
        match self {
            Self::Inline(buf) => buf,
            Self::Bulk(buf) => buf,
        }
    }

    fn len(&self) -> usize {
        self.as_slice().len()
    }

    fn promote_bulk(&mut self) {
        if matches!(self, Self::Inline(_)) {
            *self = Self::Bulk(Box::new_uninit_slice(RELAY_BUF_MAX));
        }
    }
}

struct CopyDir {
    buf: RelayBuf,
    pos: usize,
    len: usize,
    reserved_prefix: usize,
    need_flush: bool,
    promote_bulk: bool,
    shutting_down: bool,
    done: bool,
    counter: Option<Arc<std::sync::atomic::AtomicU64>>,
}

impl CopyDir {
    fn new(prefix: &[u8]) -> Self {
        debug_assert!(prefix.len() <= RELAY_BUF_MIN / 2);
        let mut buf = RelayBuf::inline();
        if !prefix.is_empty() {
            for (dst, &b) in buf.as_mut_slice()[..prefix.len()].iter_mut().zip(prefix) {
                dst.write(b);
            }
        }
        Self {
            buf,
            pos: 0,
            len: 0,
            reserved_prefix: prefix.len(),
            need_flush: false,
            promote_bulk: false,
            shutting_down: false,
            done: false,
            counter: None,
        }
    }

    fn poll_step<R, W>(
        &mut self,
        cx: &mut std::task::Context<'_>,
        rd: &mut R,
        wr: &mut W,
    ) -> std::task::Poll<io::Result<()>>
    where
        R: tokio::io::AsyncRead + Unpin,
        W: tokio::io::AsyncWrite + Unpin,
    {
        use std::pin::Pin;
        use std::task::{Poll, ready};

        if self.done {
            return Poll::Ready(Ok(()));
        }

        let mut poll_bytes = 0usize;
        loop {
            while self.pos < self.len {
                // SAFETY: `reserved_prefix` and `poll_read` initialized `buf[..self.len]`.
                let pending = unsafe {
                    std::slice::from_raw_parts(
                        self.buf.as_slice().as_ptr().add(self.pos).cast::<u8>(),
                        self.len - self.pos,
                    )
                };
                match Pin::new(&mut *wr).poll_write(cx, pending) {
                    Poll::Ready(Ok(0)) => {
                        return Poll::Ready(Err(io::Error::from(io::ErrorKind::WriteZero)));
                    }
                    Poll::Ready(Ok(written)) => {
                        self.need_flush = true;
                        self.pos += written;
                        poll_bytes += written;
                        if let Some(counter) = &self.counter {
                            counter.fetch_add(written as u64, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                    Poll::Ready(Err(err)) => return Poll::Ready(Err(err)),
                    Poll::Pending => return Poll::Pending,
                }
            }
            self.pos = 0;
            self.len = 0;

            if self.shutting_down {
                if self.need_flush {
                    ready!(Pin::new(&mut *wr).poll_flush(cx))?;
                    self.need_flush = false;
                }
                ready!(Pin::new(&mut *wr).poll_shutdown(cx))?;
                self.done = true;
                return Poll::Ready(Ok(()));
            }

            if poll_bytes >= RELAY_POLL_BUDGET {
                cx.waker().wake_by_ref();
                return Poll::Pending;
            }

            if self.promote_bulk {
                self.buf.promote_bulk();
                self.promote_bulk = false;
            }

            let reserved = self.reserved_prefix;
            let mut rb = tokio::io::ReadBuf::uninit(&mut self.buf.as_mut_slice()[reserved..]);
            match Pin::new(&mut *rd).poll_read(cx, &mut rb) {
                Poll::Ready(Ok(())) => {
                    let n = rb.filled().len();
                    if n == 0 {
                        if reserved > 0 {
                            self.len = reserved;
                            self.reserved_prefix = 0;
                        }
                        self.shutting_down = true;
                        continue;
                    }
                    self.len = reserved + n;
                    self.reserved_prefix = 0;
                    if self.len == self.buf.len() && self.buf.len() < RELAY_BUF_MAX {
                        self.promote_bulk = true;
                    }
                }
                Poll::Ready(Err(err)) => return Poll::Ready(Err(err)),
                Poll::Pending => {
                    if self.need_flush {
                        match Pin::new(&mut *wr).poll_flush(cx) {
                            Poll::Ready(Ok(())) => self.need_flush = false,
                            Poll::Ready(Err(err)) => return Poll::Ready(Err(err)),
                            Poll::Pending => {}
                        }
                    }
                    return Poll::Pending;
                }
            }
        }
    }
}

async fn adaptive_copy_bidirectional<A, B>(
    a: &mut A,
    b: &mut B,
    b_to_a_prefix: &[u8],
) -> io::Result<()>
where
    A: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    B: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    let mut a2b = CopyDir::new(&[]);
    let mut b2a = CopyDir::new(b_to_a_prefix);
    copy_both(a, b, &mut a2b, &mut b2a).await
}

async fn copy_both<A, B>(
    a: &mut A,
    b: &mut B,
    a2b: &mut CopyDir,
    b2a: &mut CopyDir,
) -> io::Result<()>
where
    A: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
    B: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin,
{
    use std::task::Poll;

    std::future::poll_fn(|cx| {
        let a_res = a2b.poll_step(cx, a, b)?;
        let b_res = b2a.poll_step(cx, b, a)?;
        if a_res.is_ready() && b_res.is_ready() {
            Poll::Ready(Ok(()))
        } else {
            Poll::Pending
        }
    })
    .await
}

/// Replays already-read prefix bytes before delegating reads to `inner`.
#[cfg(feature = "server_inbounds")]
pub(crate) struct PrependStream<S> {
    inner: S,
    prefix: Vec<u8>,
    offset: usize,
}

#[cfg(feature = "server_inbounds")]
impl<S> std::fmt::Debug for PrependStream<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PrependStream")
            .field(
                "remaining",
                &(self.prefix.len().saturating_sub(self.offset)),
            )
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "server_inbounds")]
impl<S> PrependStream<S> {
    pub(crate) fn new(inner: S, prefix: Vec<u8>) -> Self {
        Self {
            inner,
            prefix,
            offset: 0,
        }
    }
}

#[cfg(feature = "server_inbounds")]
impl<S: tokio::io::AsyncRead + Unpin> tokio::io::AsyncRead for PrependStream<S> {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        if self.offset < self.prefix.len() {
            let remaining = &self.prefix[self.offset..];
            let n = remaining.len().min(buf.remaining());
            buf.put_slice(&remaining[..n]);
            self.offset += n;
            return std::task::Poll::Ready(Ok(()));
        }
        std::pin::Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

#[cfg(feature = "server_inbounds")]
impl<S: tokio::io::AsyncWrite + Unpin> tokio::io::AsyncWrite for PrependStream<S> {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<io::Result<usize>> {
        std::pin::Pin::new(&mut self.inner).poll_write(cx, buf)
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_flush(cx)
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<io::Result<()>> {
        std::pin::Pin::new(&mut self.inner).poll_shutdown(cx)
    }
}

#[cfg(test)]
mod adaptive_relay_tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[tokio::test]
    async fn the_copy_relay_counts_both_directions() {
        use std::sync::atomic::{AtomicU64, Ordering};
        use tokio::net::{TcpListener, TcpStream};
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).await.unwrap();
        let (accepted, _) = listener.accept().await.unwrap();
        let upstream = TcpStream::connect(address).await.unwrap();
        let (mut server, _) = listener.accept().await.unwrap();
        let (up, down) = (Arc::new(AtomicU64::new(0)), Arc::new(AtomicU64::new(0)));
        let relay = tokio::spawn(copy_plain_tcp(
            accepted,
            upstream,
            Some((Arc::clone(&up), Arc::clone(&down))),
            "test",
        ));
        client.write_all(b"request").await.unwrap();
        server.write_all(b"reply").await.unwrap();
        client.shutdown().await.unwrap();
        server.shutdown().await.unwrap();
        let mut received = Vec::new();
        client.read_to_end(&mut received).await.unwrap();
        assert_eq!(received, b"reply");
        relay.await.unwrap();
        assert_eq!(
            (up.load(Ordering::Relaxed), down.load(Ordering::Relaxed)),
            (7, 5)
        );
    }

    /// The relay takes the socket out of its wrapper, so it must watch the close itself.
    #[tokio::test]
    async fn closing_a_guarded_socket_ends_a_plain_tcp_relay() {
        use tokio::net::{TcpListener, TcpStream};
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let mut client = TcpStream::connect(address).await.unwrap();
        let (accepted, _) = listener.accept().await.unwrap();
        let upstream = TcpStream::connect(address).await.unwrap();
        let (mut server, _) = listener.accept().await.unwrap();
        let close = Arc::new(honk_adapter::StreamClose::default());
        let guarded: Box<dyn AsyncReadWrite> = Box::new(honk_adapter::GuardedPlainTcp {
            stream: upstream,
            guard: Box::new(()),
            upload: Default::default(),
            download: Default::default(),
            close: Arc::clone(&close),
        });
        let relay =
            tokio::spawn(async move { relay_bidirectional(accepted, guarded, "test").await });
        client.write_all(b"ping").await.unwrap();
        let mut ping = [0; 4];
        server.read_exact(&mut ping).await.unwrap();

        close.close();
        tokio::time::timeout(std::time::Duration::from_secs(5), relay)
            .await
            .expect("the relay ends")
            .unwrap();
        assert_eq!(client.read(&mut ping).await.unwrap(), 0);
        assert_eq!(server.read(&mut ping).await.unwrap(), 0);
    }

    #[tokio::test]
    async fn adaptive_relay_coalesces_reply_prefix_with_first_upstream_chunk() {
        let (mut cli_end, srv_end) = tokio::io::duplex(4096);
        let (up_srv, mut up_end) = tokio::io::duplex(4096);

        let relay = tokio::spawn(async move {
            relay_bidirectional_with_reply_prefix(srv_end, up_srv, &[0x00, 0x00], "test").await;
        });

        cli_end.write_all(b"ping").await.unwrap();
        let mut req = [0u8; 4];
        up_end.read_exact(&mut req).await.unwrap();
        assert_eq!(&req, b"ping");

        up_end.write_all(b"pong").await.unwrap();
        up_end.shutdown().await.unwrap();
        cli_end.shutdown().await.unwrap();

        let mut resp = Vec::new();
        cli_end.read_to_end(&mut resp).await.unwrap();
        assert_eq!(&resp, b"\x00\x00pong");
        relay.await.unwrap();
    }

    /// A `current_thread` runtime on its own thread, like the Windows QUIC thread.
    fn side_runtime() -> (
        tokio::runtime::Handle,
        tokio::sync::oneshot::Sender<()>,
        std::thread::JoinHandle<()>,
    ) {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let handle = runtime.handle().clone();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let thread = std::thread::spawn(move || {
            let _ = runtime.block_on(stopped);
        });
        (handle, stop, thread)
    }

    async fn tcp_pair() -> (tokio::net::TcpStream, tokio::net::TcpStream) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (client, accepted) =
            tokio::join!(tokio::net::TcpStream::connect(addr), listener.accept());
        (client.unwrap(), accepted.unwrap().0)
    }

    /// Records the thread that last read the upstream side.
    #[derive(Debug)]
    struct ThreadProbe {
        inner: tokio::io::DuplexStream,
        read_on: std::sync::Arc<std::sync::Mutex<Option<std::thread::ThreadId>>>,
    }

    impl tokio::io::AsyncRead for ThreadProbe {
        fn poll_read(
            mut self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
            buf: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            *self.read_on.lock().unwrap() = Some(std::thread::current().id());
            std::pin::Pin::new(&mut self.inner).poll_read(cx, buf)
        }
    }

    impl tokio::io::AsyncWrite for ThreadProbe {
        fn poll_write(
            mut self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
            buf: &[u8],
        ) -> std::task::Poll<io::Result<usize>> {
            std::pin::Pin::new(&mut self.inner).poll_write(cx, buf)
        }

        fn poll_flush(
            mut self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            std::pin::Pin::new(&mut self.inner).poll_flush(cx)
        }

        fn poll_shutdown(
            mut self: std::pin::Pin<&mut Self>,
            cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<io::Result<()>> {
            std::pin::Pin::new(&mut self.inner).poll_shutdown(cx)
        }
    }

    #[tokio::test]
    async fn relay_on_runtime_relays_intact_on_the_target_runtime() {
        let (handle, stop, thread) = side_runtime();
        let side_thread = thread.thread().id();
        let (mut client, inbound) = tcp_pair().await;
        let (up_srv, mut up_end) = tokio::io::duplex(64 * 1024);
        let read_on = std::sync::Arc::default();
        let probe = ThreadProbe {
            inner: up_srv,
            read_on: std::sync::Arc::clone(&read_on),
        };
        let relay = tokio::spawn(async move {
            relay_on_runtime(handle, inbound, Box::new(probe), &[0x00, 0x00], "handoff").await;
        });

        client.write_all(b"ping").await.unwrap();
        let mut ping = [0u8; 4];
        up_end.read_exact(&mut ping).await.unwrap();
        assert_eq!(&ping, b"ping");

        let payload: Vec<u8> = (0..512 * 1024).map(|i| (i % 251) as u8).collect();
        let sent = payload.clone();
        let writer = tokio::spawn(async move {
            up_end.write_all(&sent).await.unwrap();
            up_end.shutdown().await.unwrap();
            up_end
        });
        client.shutdown().await.unwrap();
        let mut got = Vec::new();
        client.read_to_end(&mut got).await.unwrap();
        assert_eq!(&got[..2], &[0x00, 0x00]);
        assert_eq!(&got[2..], &payload[..]);
        let _ = writer.await.unwrap();
        relay.await.unwrap();

        assert_eq!(*read_on.lock().unwrap(), Some(side_thread));
        stop.send(()).unwrap();
        thread.join().unwrap();
    }

    #[tokio::test]
    async fn relay_on_runtime_aborts_with_its_caller() {
        let (handle, stop, thread) = side_runtime();
        let (mut client, inbound) = tcp_pair().await;
        let (up_srv, mut up_end) = tokio::io::duplex(4096);
        let relay = tokio::spawn(async move {
            relay_on_runtime(handle, inbound, Box::new(up_srv), &[], "abort").await;
        });
        client.write_all(b"x").await.unwrap();
        let mut one = [0u8; 1];
        up_end.read_exact(&mut one).await.unwrap();

        relay.abort();
        let _ = relay.await;
        let mut rest = [0u8; 1];
        let eof = tokio::time::timeout(std::time::Duration::from_secs(5), client.read(&mut rest))
            .await
            .expect("aborting the caller closes the relayed socket");
        assert_eq!(eof.unwrap(), 0);
        stop.send(()).unwrap();
        thread.join().unwrap();
    }

    #[tokio::test]
    async fn adaptive_relay_promotes_to_bulk_across_large_payload() {
        let (cli_end, srv_end) = tokio::io::duplex(64 * 1024);
        let (up_srv, mut up_end) = tokio::io::duplex(64 * 1024);
        let (mut cli_rd, mut cli_wr) = tokio::io::split(cli_end);

        let relay = tokio::spawn(async move {
            relay_bidirectional_with_reply_prefix(srv_end, up_srv, &[0x00, 0x00], "bulk").await;
        });

        let payload: Vec<u8> = (0..512 * 1024).map(|i| (i % 251) as u8).collect();
        let send_p = payload.clone();
        let writer = tokio::spawn(async move {
            up_end.write_all(&send_p).await.unwrap();
            up_end.shutdown().await.unwrap();
            let _ = cli_wr.shutdown().await;
            up_end
        });

        let mut got = Vec::new();
        cli_rd.read_to_end(&mut got).await.unwrap();
        assert_eq!(&got[..2], &[0x00, 0x00]);
        assert_eq!(&got[2..], &payload);
        let _ = writer.await.unwrap();
        relay.await.unwrap();
    }

    #[tokio::test]
    async fn head_buf_pre_reads_and_exposes_leftover_zero_alloc() {
        let (mut cli, srv) = tokio::io::duplex(1024);
        cli.write_all(b"HEADBODY").await.unwrap();
        cli.shutdown().await.unwrap();

        let mut hb = HeadBuf::new(srv);
        let mut head = [0u8; 4];
        hb.read_exact(&mut head).await.unwrap();
        assert_eq!(&head, b"HEAD");

        let (_inner, buf, pos, len) = hb.into_parts();
        assert_eq!(&buf[pos..len], b"BODY");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod relay_downcast_tests {
    use super::*;
    use tokio::net::{TcpListener, TcpStream};

    #[tokio::test]
    async fn boxed_async_read_write_downcasts_inner_tcp_stream() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (c, _) = tokio::join!(TcpStream::connect(addr), listener.accept());
        let boxed: Box<dyn AsyncReadWrite> = Box::new(c.unwrap());
        assert!((*boxed).as_any().is::<TcpStream>());
        let tcp = boxed.into_any().downcast::<TcpStream>();
        assert!(tcp.is_ok());
    }

    #[tokio::test]
    async fn sniffed_bytes_reach_the_server_before_the_client_sends_more() {
        use tokio::io::AsyncReadExt;
        let (client, mut server) = tokio::io::duplex(64);
        let mut upstream = tokio::io::BufWriter::new(client);
        send_sniffed(&mut upstream, b"hello").await.unwrap();
        let mut hello = [0; 5];
        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            server.read_exact(&mut hello),
        )
        .await
        .expect("the bytes were flushed")
        .unwrap();
        assert_eq!(&hello, b"hello");
    }
}
