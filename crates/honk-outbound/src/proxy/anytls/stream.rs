use super::*;

/// Direct `AsyncRead`/`AsyncWrite` over a session stream. Avoiding an
/// intermediate duplex bridge removes two task hops and two copies per byte.
pub(crate) struct AnyTlsStream {
    pub(super) session: Arc<AnyTlsSession>,
    pub(super) sid: u32,
    pub(super) receive: Arc<parking_lot::Mutex<TcpReceiveState>>,
    /// Set when the Fin/disconnect event was consumed in the same poll
    /// that also delivered data: the data goes out now, the zero-byte
    /// EOF is owed to the next poll (a consumed Fin is otherwise lost
    /// and the relay hangs forever).
    pub(super) read_eof: bool,
    /// A stream-level failure consumed after data was already delivered
    /// in the same poll: the error is owed to the next poll (data
    /// first, then the error — never silently merge them).
    pub(super) read_err: Option<std::io::Error>,
    /// Writer-queue permit wait of a write that returned `Pending`, with the
    /// payload bytes it reserves. Nothing is copied before the permit is in
    /// hand: the call that collects it copies its own buffer once, so a
    /// cancelled write leaves nothing behind to send, and `poll_write` only
    /// ever answers `Ok(n)` after queueing exactly those `n` bytes.
    permit_wait: Option<(PermitWait, usize)>,
    /// Stream-slot capacity, held until either endpoint closes the stream.
    /// A server FIN releases it immediately even if callers retain the EOF
    /// stream object.
    pub(super) _permit: Option<honk_transport::session::SessionPermit<AnyTlsSession>>,
}

impl AnyTlsStream {
    #[cfg(test)]
    pub(super) fn new(
        session: Arc<AnyTlsSession>,
        sid: u32,
        rx: mpsc::Receiver<StreamEvent>,
        permit: honk_transport::session::SessionPermit<AnyTlsSession>,
    ) -> Self {
        let receive = Arc::new(parking_lot::Mutex::new(TcpReceiveState::new(rx)));
        let inbound = TcpInbound::new(&receive);
        session.tcp_inbound.lock().insert(sid, inbound);
        Self::from_receive(session, sid, receive, permit)
    }

    pub(super) fn from_receive(
        session: Arc<AnyTlsSession>,
        sid: u32,
        receive: Arc<parking_lot::Mutex<TcpReceiveState>>,
        permit: honk_transport::session::SessionPermit<AnyTlsSession>,
    ) -> Self {
        Self {
            session,
            sid,
            receive,
            read_eof: false,
            read_err: None,
            permit_wait: None,
            _permit: Some(permit),
        }
    }
}

impl std::fmt::Debug for AnyTlsStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let receive = self.receive.lock();
        f.debug_struct("AnyTlsStream")
            .field("sid", &self.sid)
            .field(
                "pending_read",
                &receive
                    .read_buf
                    .as_ref()
                    .map_or(0, |data| data.len() - receive.read_pos),
            )
            .finish()
    }
}

impl Drop for AnyTlsStream {
    fn drop(&mut self) {
        self.session.end_stream(self.sid, true);
    }
}

impl tokio::io::AsyncWrite for AnyTlsStream {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        /// Largest PSH payload whose framed wire size (`FRAME_HEADER_LEN + payload`)
        /// fills four 16 KiB TLS records exactly without a 6-byte trailing record.
        const MAX_ALIGNED_FRAME_PAYLOAD: usize = 64 * 1024 - FRAME_HEADER_LEN;
        /// Pack up to four aligned frames (exact 16 x 16 KiB TLS records) into
        /// one allocation, permit, queue lock, and TLS write (sing-anytls parity).
        const MAX_WRITE_BATCH_PAYLOAD: usize = 4 * MAX_ALIGNED_FRAME_PAYLOAD;
        let chunk = buf.len().min(MAX_WRITE_BATCH_PAYLOAD);
        if chunk == 0 {
            return std::task::Poll::Ready(Ok(0));
        }
        let this = self.as_mut().get_mut();

        // Copy `buf` only with the queue's permit in hand, so a cancelled
        // Pending write leaves nothing behind to send.
        let (mut wait, reserved) = match this.permit_wait.take() {
            Some(wait) => wait,
            None => {
                if let Some(permit) = this.session.try_data_permit(chunk) {
                    let frame = data_frames(this.sid, &buf[..chunk], MAX_ALIGNED_FRAME_PAYLOAD);
                    return std::task::Poll::Ready(
                        this.session
                            .push(FrameCommand::Data {
                                sid: this.sid,
                                frame,
                                _permit: permit,
                                completion: None,
                            })
                            .map(|()| chunk),
                    );
                }
                let session = Arc::clone(&this.session);
                let wait: PermitWait =
                    Box::pin(async move { session.acquire_data_permit(chunk).await });
                (wait, chunk)
            }
        };
        let permit = match wait.as_mut().poll(cx) {
            std::task::Poll::Pending => {
                // Keep this exact future: it holds the semaphore's place in
                // line and its waker registration.
                this.permit_wait = Some((wait, reserved));
                return std::task::Poll::Pending;
            }
            std::task::Poll::Ready(Ok(permit)) => permit,
            std::task::Poll::Ready(Err(error)) => return std::task::Poll::Ready(Err(error)),
        };
        // The call that collects the permit may pass another buffer than the
        // one that started the wait; it queues up to the reserved bytes. A
        // smaller buffer leaves the difference reserved until the writer has
        // sent the frame.
        let n = chunk.min(reserved);
        let frame = data_frames(this.sid, &buf[..n], MAX_ALIGNED_FRAME_PAYLOAD);
        std::task::Poll::Ready(
            this.session
                .enqueue_data_with_permit(this.sid, frame, permit)
                .map(|()| n),
        )
    }

    /// Every accepted byte is already in the ordered queue. A write that
    /// returned `Pending` copied nothing, so flush only drops its wait.
    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        self.as_mut().get_mut().permit_wait = None;
        std::task::Poll::Ready(Ok(()))
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        self.as_mut().poll_flush(cx)
    }
}

#[async_trait]
impl WarmableOutbound for AnyTlsHandler {
    async fn warm(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        connect_timeout: Duration,
        _requirement: WarmRequirement,
    ) -> anyhow::Result<()> {
        if runtime.node.anytls().is_some_and(|c| c.disable_reuse) {
            return Ok(());
        }
        let node = Arc::clone(&runtime.node);
        let addr = format!("{}:{}", node.host(), node.port);
        let dial_runtime = Arc::clone(&runtime);
        let pool = runtime.anytls_pool()?;
        let padding_state = pool.padding_state();
        let inbound_payload_budget = pool.inbound_payload_budget();
        Self::warm_pool_with(runtime, move || async move {
            let tls_connector = dial_runtime.anytls_tls_connector()?;
            dial_runtime
                .transport_quality()
                .scope(dial_session(
                    &node,
                    &addr,
                    connect_timeout,
                    Some(tls_connector),
                    padding_state,
                    inbound_payload_budget,
                ))
                .await
        })
        .await
    }
}

#[async_trait]
impl TcpOutbound for AnyTlsHandler {
    async fn dial(
        &self,
        node: &Node,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let owner = crate::runtime::NodeRuntime::try_ephemeral_guarded(node)?;
        let stream = self
            .dial_runtime(owner.runtime(), target, target_domain, connect_timeout)
            .await?;
        Ok(stream.with_owner(owner))
    }

    async fn dial_runtime(
        &self,
        runtime: Arc<crate::runtime::NodeRuntime>,
        target: SocketAddr,
        target_domain: Option<&str>,
        connect_timeout: Duration,
    ) -> anyhow::Result<ProxyStream> {
        let pool = runtime.anytls_pool()?;
        let node = Arc::clone(&runtime.node);
        let padding_state = pool.padding_state();
        let inbound_payload_budget = pool.inbound_payload_budget();
        let dial_addr = format!("{}:{}", node.host(), node.port);
        if node.anytls().is_some_and(|c| c.disable_reuse) {
            use honk_transport::session::ManagedSession as _;
            let tls_connector = runtime.anytls_tls_connector()?;
            let session = runtime
                .transport_quality()
                .scope(dial_session(
                    &node,
                    &dial_addr,
                    connect_timeout,
                    Some(tls_connector),
                    padding_state,
                    inbound_payload_budget,
                ))
                .await?;
            session.mark_single_use();
            let permit = session
                .try_reserve()
                .ok_or_else(|| anyhow::anyhow!("fresh single-use AnyTLS session exhausted"))?;
            let stream = session
                .open_stream(permit, target, target_domain)
                .await
                .map_err(|error| match error {
                    honk_transport::session::OpenError::Session(error)
                    | honk_transport::session::OpenError::Draining(error)
                    | honk_transport::session::OpenError::Refused(error) => error,
                })?;
            return Ok(ProxyStream {
                stream: Box::new(stream),
                target_addr: target,
                target_domain: target_domain.map(str::to_string),
            });
        }
        if !runtime.is_ephemeral() {
            Self::ensure_janitor(&node, &pool, Some(Arc::clone(&runtime)));
        }
        let dial_node = Arc::clone(&node);
        let dial_runtime = Arc::clone(&runtime);
        let domain = target_domain.map(str::to_string);
        // Match sing-anytls (`client.go:99-115`): prefer an idle (0-stream)
        // session; otherwise dial in parallel while under the pool session cap
        // instead of serializing concurrent opens behind `SessionPool::dial_done`.
        if let Some((session, permit)) = pool.take_idle() {
            match Arc::clone(&session)
                .open_stream(permit, target, domain.as_deref())
                .await
            {
                Ok(stream) => {
                    return Ok(ProxyStream {
                        stream: Box::new(stream),
                        target_addr: target,
                        target_domain: domain,
                    });
                }
                Err(
                    honk_transport::session::OpenError::Session(_)
                    | honk_transport::session::OpenError::Draining(_),
                ) => {
                    pool.invalidate(&session);
                }
                Err(honk_transport::session::OpenError::Refused(error)) => {
                    return Err(error);
                }
            }
        }
        if pool.can_dial_parallel(8) {
            let tls_connector = runtime.anytls_tls_connector()?;
            let session = runtime
                .transport_quality()
                .scope(dial_session(
                    &node,
                    &dial_addr,
                    connect_timeout,
                    Some(tls_connector),
                    Arc::clone(&padding_state),
                    Arc::clone(&inbound_payload_budget),
                ))
                .await?;
            let Some(permit) = pool.publish_and_reserve(&session) else {
                session.close();
                anyhow::bail!("AnyTLS session pool closed");
            };
            let stream = match Arc::clone(&session)
                .open_stream(permit, target, domain.as_deref())
                .await
            {
                Ok(stream) => stream,
                Err(honk_transport::session::OpenError::Session(error))
                | Err(honk_transport::session::OpenError::Draining(error)) => {
                    pool.invalidate(&session);
                    return Err(error);
                }
                Err(honk_transport::session::OpenError::Refused(error)) => {
                    return Err(error);
                }
            };
            return Ok(ProxyStream {
                stream: Box::new(stream),
                target_addr: target,
                target_domain: domain,
            });
        }
        let stream = pool
            .open_with(
                move || {
                    let node = Arc::clone(&dial_node);
                    let addr = dial_addr.clone();
                    let runtime = Arc::clone(&dial_runtime);
                    let padding_state = Arc::clone(&padding_state);
                    let inbound_payload_budget = Arc::clone(&inbound_payload_budget);
                    async move {
                        let tls_connector = runtime.anytls_tls_connector()?;
                        runtime
                            .transport_quality()
                            .scope(dial_session(
                                &node,
                                &addr,
                                connect_timeout,
                                Some(tls_connector),
                                padding_state,
                                inbound_payload_budget,
                            ))
                            .await
                    }
                },
                move |session, permit| {
                    let domain = domain.clone();
                    async move { session.open_stream(permit, target, domain.as_deref()).await }
                },
            )
            .await?;
        Ok(ProxyStream {
            stream: Box::new(stream),
            target_addr: target,
            target_domain: target_domain.map(str::to_string),
        })
    }
}

#[async_trait]
impl ProbeableOutbound for AnyTlsHandler {}
