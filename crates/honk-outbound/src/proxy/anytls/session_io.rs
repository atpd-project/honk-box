//! Session-bound AnyTLS I/O tasks: demux, writer loop, overflow flushing,
//! pool-wide inbound payload budget, and `AsyncRead` for `AnyTlsStream`.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Weak};

use bytes::{Buf, Bytes, BytesMut};
use parking_lot::Mutex;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError, mpsc};
use tokio::time::Instant;
use tracing::{debug, warn};

use honk_proto_anytls::inbound::{LocalBudgetCredit, PayloadCredit, SessionLocalBudget};
use honk_proto_anytls::padding::write_padded;
use honk_proto_anytls::writer::write_batch;

use super::{
    AnyTlsSession, AnyTlsStream, BoxedReader, BoxedWriter, CMD_ALERT, CMD_FIN, CMD_HEART_REQUEST,
    CMD_HEART_RESPONSE, CMD_PSH, CMD_SERVER_SETTINGS, CMD_SETTINGS, CMD_SYN, CMD_SYNACK,
    CMD_UPDATE_PADDING_SCHEME, CMD_WASTE, FrameCommand, InboundPayload,
    MAX_STREAM_ERROR_SOURCE_BYTES, OVERFLOW_EMERGENCY_WAIT, OVERFLOW_STALL_GRACE, OverflowAction,
    OverflowUsage, OverflowVictim, StreamEvent, StreamSink, WRITER_BATCH_MAX_BYTES,
    WRITER_BATCH_MAX_FRAMES, WRITER_IO_TIMEOUT, WriterQueue, complete_frame_body,
    server_synack_setting,
};

pub(super) struct BudgetWait(Arc<AnyTlsSession>);

impl BudgetWait {
    fn new(session: &Arc<AnyTlsSession>) -> Self {
        let previous = session.inbound_budget_epoch.fetch_add(1, Ordering::SeqCst);
        debug_assert_eq!(previous & 1, 0, "only one demux may wait per session");
        Self(Arc::clone(session))
    }
}

impl Drop for BudgetWait {
    fn drop(&mut self) {
        let previous = self.0.inbound_budget_epoch.fetch_add(1, Ordering::SeqCst);
        debug_assert_eq!(previous & 1, 1, "budget wait state must be active");
    }
}

const LOCAL_BUDGET_CHUNK_BYTES: usize = 256 * 1024;

pub(super) struct InboundPayloadBudget {
    limit: usize,
    tcp_permits: Arc<Semaphore>,
    uot_permits: Arc<Semaphore>,
    sessions: Mutex<Vec<Weak<AnyTlsSession>>>,
    local_budgets: Mutex<Vec<Weak<SessionLocalBudget>>>,
}

impl std::fmt::Debug for InboundPayloadBudget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InboundPayloadBudget")
            .field("tcp_available", &self.tcp_permits.available_permits())
            .finish()
    }
}

impl InboundPayloadBudget {
    pub(super) fn new(limit: usize) -> Arc<Self> {
        Arc::new(Self {
            limit,
            tcp_permits: Arc::new(Semaphore::new(limit)),
            uot_permits: Arc::new(Semaphore::new(limit)),
            sessions: Mutex::new(Vec::new()),
            local_budgets: Mutex::new(Vec::new()),
        })
    }

    pub(super) fn register_local_budget(&self, pool: &Arc<SessionLocalBudget>) {
        let mut pools = self.local_budgets.lock();
        pools.retain(|p| p.strong_count() != 0);
        pools.push(Arc::downgrade(pool));
    }

    fn reclaim_local_budgets(&self) {
        let pools: Vec<Arc<SessionLocalBudget>> = {
            let mut registered = self.local_budgets.lock();
            let mut live = Vec::with_capacity(registered.len());
            registered.retain(|p| {
                if let Some(pool) = p.upgrade() {
                    live.push(pool);
                    true
                } else {
                    false
                }
            });
            live
        };
        for pool in pools {
            pool.return_returned();
        }
    }

    pub(super) fn try_acquire_chunk(&self, min_len: usize) -> Option<OwnedSemaphorePermit> {
        if self.limit < LOCAL_BUDGET_CHUNK_BYTES * 2 {
            return None;
        }
        let want = u32::try_from(LOCAL_BUDGET_CHUNK_BYTES.max(min_len)).ok()?;
        if let Ok(permit) = Arc::clone(&self.tcp_permits).try_acquire_many_owned(want) {
            return Some(permit);
        }
        self.reclaim_local_budgets();
        Arc::clone(&self.tcp_permits)
            .try_acquire_many_owned(want)
            .ok()
    }

    pub(super) fn register(&self, session: &Arc<AnyTlsSession>) {
        let mut sessions = self.sessions.lock();
        sessions.retain(|session| session.strong_count() != 0);
        sessions.push(Arc::downgrade(session));
    }

    pub(super) async fn acquire(
        &self,
        owner: &Arc<AnyTlsSession>,
        sid: u32,
        len: usize,
    ) -> Result<(Option<OwnedSemaphorePermit>, Option<BudgetWait>), tokio::sync::AcquireError> {
        let count = u32::try_from(len).expect("AnyTLS frame length fits u32");
        let permits = Arc::clone(&self.tcp_permits);
        if let Ok(permit) = Arc::clone(&permits).try_acquire_many_owned(count) {
            return Ok((Some(permit), None));
        }
        self.reclaim_local_budgets();
        if let Ok(permit) = Arc::clone(&permits).try_acquire_many_owned(count) {
            return Ok((Some(permit), None));
        }
        if permits.is_closed() {
            return permits
                .acquire_many_owned(count)
                .await
                .map(|permit| (Some(permit), None));
        }

        let waiting = BudgetWait::new(owner);
        let acquire = permits.acquire_many_owned(count);
        tokio::pin!(acquire);
        loop {
            tokio::select! {
                biased;
                result = &mut acquire => {
                    return result.map(|permit| (Some(permit), Some(waiting)));
                }
                _ = tokio::time::sleep(OVERFLOW_EMERGENCY_WAIT) => {
                    if !owner.tcp_sink_is_live(sid) {
                        return Ok((None, Some(waiting)));
                    }
                    self.reclaim_local_budgets();
                    self.reap_stalled();
                }
            }
        }
    }

    pub(super) fn try_acquire(&self, len: usize) -> Result<OwnedSemaphorePermit, TryAcquireError> {
        Arc::clone(&self.uot_permits)
            .try_acquire_many_owned(u32::try_from(len).expect("AnyTLS frame length fits u32"))
    }

    #[cfg(test)]
    pub(super) fn available_permits(&self) -> usize {
        self.tcp_permits.available_permits()
    }

    fn reap_stalled(&self) {
        let sessions = {
            let mut registered = self.sessions.lock();
            let mut sessions = Vec::with_capacity(registered.len());
            registered.retain(|session| {
                if let Some(session) = session.upgrade() {
                    sessions.push(session);
                    true
                } else {
                    false
                }
            });
            sessions
        };
        let now = Instant::now();
        let victim = sessions
            .into_iter()
            .filter_map(|session| {
                session
                    .oldest_inbound_stall()
                    .map(|(since, sid)| (since, session.seq, sid, session))
            })
            .min_by_key(|(since, seq, sid, _)| (*since, *seq, *sid));
        if let Some((since, _, sid, session)) = victim
            && now.saturating_duration_since(since) >= OVERFLOW_STALL_GRACE
        {
            session.reap_inbound_stall(sid, now);
        }
    }
}

impl AnyTlsSession {
    fn overflow_sink_is_live(&self, sid: u32) -> bool {
        let closed = match self.streams.lock().unwrap().get(&sid) {
            Some(StreamSink::Tcp(tx)) => tx.is_closed(),
            Some(StreamSink::Uot(_)) | None => return false,
        };
        if closed {
            self.end_stream(sid, false);
            false
        } else {
            true
        }
    }

    pub(super) fn overflow_has(&self, sid: u32) -> bool {
        if !self.overflow_active.load(Ordering::Acquire) {
            return false;
        }
        self.overflow.lock().has(sid)
    }

    pub(super) fn discard_overflow(&self, sid: u32) -> OverflowUsage {
        if !self.overflow_active.load(Ordering::Acquire) {
            return OverflowUsage::default();
        }
        self.overflow.lock().remove_stream(sid)
    }

    pub(super) fn clear_overflow(&self) -> OverflowUsage {
        let usage = self.overflow.lock().clear();
        self.overflow_active.store(false, Ordering::Release);
        usage
    }

    pub(super) fn kill_overflow_victim(&self, victim: OverflowVictim) {
        let Some(queue_capacity) = self.kill_stream(victim.sid) else {
            return;
        };
        let stall_ms = u64::try_from(victim.stalled_for.as_millis()).unwrap_or(u64::MAX);
        warn!(
            session = self.seq,
            victim_sid = victim.sid,
            session_frames = victim.session.frames,
            session_bytes = victim.session.bytes,
            stream_frames = victim.stream.frames,
            stream_bytes = victim.stream.bytes,
            stall_ms,
            queue_capacity,
            "AnyTLS overflow killed stream"
        );
        if self
            .enqueue_control(CMD_FIN, victim.sid, bytes::Bytes::new())
            .is_err()
        {
            self.fail(anyhow::anyhow!("writer queue unavailable on overflow kill"));
        }
    }

    pub(super) async fn park_overflow(self: &Arc<Self>, sid: u32, mut event: StreamEvent) {
        loop {
            if !self.overflow_sink_is_live(sid) {
                self.discard_overflow(sid);
                return;
            }

            let wait = self.overflow_notify.notified();
            tokio::pin!(wait);
            wait.as_mut().enable();

            self.overflow_active.store(true, Ordering::Release);
            let action = self.overflow.lock().admit(sid, event);
            match action {
                OverflowAction::Parked => {
                    self.flush_overflow(sid);
                    if !self.overflow_sink_is_live(sid) {
                        self.discard_overflow(sid);
                    }
                    return;
                }
                OverflowAction::Dropped => return,
                OverflowAction::Kill(victim, returned) => {
                    let own = victim.sid == sid;
                    self.kill_overflow_victim(victim);
                    if own {
                        return;
                    }
                    event = returned;
                }
                OverflowAction::Wait(returned, wait_for) => {
                    event = returned;
                    let _ = tokio::time::timeout(wait_for, wait).await;
                }
            }
        }
    }

    pub(super) fn flush_overflow(&self, sid: u32) {
        if !self.overflow_active.load(Ordering::Acquire) {
            return;
        }
        if self.drain_overflow(sid) {
            self.overflow_notify.notify_waiters();
        }
    }

    /// Returns whether any parked event reached the stream queue.
    fn drain_overflow(&self, sid: u32) -> bool {
        {
            let mut overflow = self.overflow.lock();
            if !overflow.has(sid) || !overflow.request_flush(sid) {
                return false;
            }
        }

        let mut moved = false;
        loop {
            let tx = match self.streams.lock().unwrap().get(&sid).cloned() {
                Some(StreamSink::Tcp(tx)) => tx,
                _ => {
                    let mut overflow = self.overflow.lock();
                    overflow.remove_stream(sid);
                    overflow.cancel_flush(sid);
                    drop(overflow);
                    return moved;
                }
            };

            let mut overflow = self.overflow.lock();
            let last_progress_at = overflow.last_progress_at(sid);
            let Some(event) = overflow.pop_front(sid) else {
                if overflow.finish_flush(sid) {
                    drop(overflow);
                    continue;
                }
                drop(overflow);
                return moved;
            };
            match tx.try_send(event) {
                Ok(()) => {
                    overflow.note_progress(sid);
                    moved = true;
                }
                Err(mpsc::error::TrySendError::Full(event)) => {
                    overflow.push_front(sid, event);
                    overflow.restore_last_progress_at(sid, last_progress_at);
                    if overflow.finish_flush(sid) {
                        drop(overflow);
                        continue;
                    }
                    drop(overflow);
                    return moved;
                }
                Err(mpsc::error::TrySendError::Closed(_)) => {
                    overflow.remove_stream(sid);
                    overflow.cancel_flush(sid);
                    drop(overflow);
                    self.end_stream(sid, false);
                    return moved;
                }
            }
        }
    }
}

pub(super) async fn session_writer(
    session: Arc<AnyTlsSession>,
    mut write: BoxedWriter,
    queue: Arc<WriterQueue>,
) {
    let mut batch: Vec<FrameCommand> = Vec::new();
    let mut buf = bytes::BytesMut::new();
    let mut packet = 0u32;
    let mut send_padding = true;
    loop {
        let Some(first) = queue.pop().await else {
            break;
        };
        let initial = matches!(
            &first,
            FrameCommand::Control {
                cmd: CMD_SETTINGS,
                ..
            }
        );
        batch.push(first);
        let next_packet = packet.wrapping_add(1);
        let padding = send_padding
            .then(|| session.padding_state.snapshot())
            .filter(|padding| next_packet < padding.stop);
        send_padding = padding.is_some();
        let extra_frames = if initial {
            2
        } else if padding.is_some() {
            0
        } else {
            WRITER_BATCH_MAX_FRAMES - 1
        };
        queue.drain_available(&mut batch, extra_frames, WRITER_BATCH_MAX_BYTES);
        packet = next_packet;
        let pre_write_activity = session.rx_frame_seq.load(Ordering::Relaxed);
        let control_only = !batch
            .iter()
            .any(|cmd| matches!(cmd, FrameCommand::Data { .. }));
        let write_op = async {
            if let Some(padding) = &padding {
                buf.clear();
                buf.reserve(batch.iter().map(FrameCommand::wire_len).sum());
                for cmd in &batch {
                    cmd.encode_into(&mut buf);
                }
                write_padded(&mut write, &buf, padding, packet).await?;
            } else {
                write_batch(&mut write, &batch, &mut buf).await?;
            }
            write.flush().await
        };
        let write_result = if control_only {
            tokio::time::timeout(WRITER_IO_TIMEOUT, write_op).await
        } else {
            Ok(write_op.await)
        };
        let write_error = match write_result {
            Ok(Ok(())) => None,
            Ok(Err(error)) => Some(anyhow::Error::new(error)),
            Err(error) => Some(
                anyhow::Error::new(error)
                    .context(format!("write timed out after {WRITER_IO_TIMEOUT:?}")),
            ),
        };
        let succeeded = write_error.is_none();
        if let Some(reason) = write_error {
            debug!(
                "AnyTLS session {} writer failed, closing: {}",
                session.seq, reason
            );
            let _ = session.terminal_error.set(crate::SharedError::fanout(
                crate::proxy::NodeFailure(reason.context("writer task write failed")).into(),
            ));
        }
        for command in &mut batch {
            match command {
                FrameCommand::Control {
                    cmd: CMD_SYN, sid, ..
                } if succeeded => {
                    session.start_synack_deadline(*sid, pre_write_activity);
                }
                FrameCommand::Control {
                    cmd: CMD_PSH, sid, ..
                } if succeeded => {
                    session.observe_request(*sid, false);
                }
                FrameCommand::Data {
                    sid, completion, ..
                } => {
                    if succeeded {
                        session.observe_request(*sid, true);
                    }
                    if let Some(completion) = completion.take() {
                        let _ = completion.send(succeeded);
                    }
                }
                _ => {}
            }
        }

        batch.clear();
        if !succeeded {
            session.close();
            break;
        }
        if session.is_closed() {
            break;
        }
    }
}

const DEMUX_SLAB_CAP: usize = 512 * 1024;
const DEMUX_SLAB_MIN_FREE: usize = 64 * 1024;

/// Single-slab buffered reader for `session_demux`: reads TLS plaintext
/// directly into a reusable `BytesMut` slab and hands out frame bodies via
/// zero-copy `split_to().freeze()` instead of double-copying through a
/// separate `BufReader`.
struct SlabReader<R> {
    reader: R,
    buf: BytesMut,
}

impl<R: AsyncReadExt + Unpin> SlabReader<R> {
    fn new(reader: R) -> Self {
        Self {
            reader,
            buf: BytesMut::with_capacity(DEMUX_SLAB_CAP),
        }
    }

    async fn ensure(&mut self, need: usize) -> std::io::Result<()> {
        while self.buf.len() < need {
            let missing = need - self.buf.len();
            if self.buf.capacity() - self.buf.len() < missing.max(DEMUX_SLAB_MIN_FREE) {
                self.buf.reserve(DEMUX_SLAB_CAP.max(missing));
            }
            if self.reader.read_buf(&mut self.buf).await? == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "AnyTLS frame ended early",
                ));
            }
        }
        Ok(())
    }

    async fn read_frame_header(&mut self) -> std::io::Result<(u8, u32, usize)> {
        self.ensure(7).await?;
        let cmd = self.buf[0];
        let sid = u32::from_be_bytes([self.buf[1], self.buf[2], self.buf[3], self.buf[4]]);
        let len = u16::from_be_bytes([self.buf[5], self.buf[6]]) as usize;
        self.buf.advance(7);
        Ok((cmd, sid, len))
    }

    async fn read_frame_body(&mut self, len: usize) -> std::io::Result<Bytes> {
        if len == 0 {
            return Ok(Bytes::new());
        }
        self.ensure(len).await?;
        Ok(self.buf.split_to(len).freeze())
    }

    /// Opportunistically coalesce already-buffered consecutive small PSH frames
    /// for the same `sid` into `scratch`, while leaving large frames (>= 16 KiB)
    /// and isolated frames completely zero-copy.
    fn coalesce_small_psh(
        &mut self,
        sid: u32,
        first: Bytes,
        max_total: usize,
        max_extra: usize,
        scratch: &mut BytesMut,
    ) -> (Bytes, usize, u64) {
        let peek_match = |buf: &[u8], limit: usize| -> Option<usize> {
            let [cmd, s0, s1, s2, s3, l0, l1, rest @ ..] = buf else {
                return None;
            };
            if *cmd != CMD_PSH || u32::from_be_bytes([*s0, *s1, *s2, *s3]) != sid {
                return None;
            }
            let len = u16::from_be_bytes([*l0, *l1]) as usize;
            if len == 0 || len > limit || rest.len() < len {
                return None;
            }
            Some(len)
        };
        let budget = max_total.saturating_sub(first.len()).min(max_extra);
        let Some(next_len) = peek_match(&self.buf, budget) else {
            return (first, 0, 0);
        };
        scratch.clear();
        let cap_need = first.len() + budget;
        if scratch.capacity() < cap_need {
            *scratch = BytesMut::with_capacity(cap_need.max(max_total));
        }
        scratch.extend_from_slice(&first);
        scratch.extend_from_slice(&self.buf[7..7 + next_len]);
        self.buf.advance(7 + next_len);
        let mut extra = next_len;
        let mut frames = 1u64;
        while extra < budget {
            let Some(len) = peek_match(&self.buf, budget - extra) else {
                break;
            };
            scratch.extend_from_slice(&self.buf[7..7 + len]);
            self.buf.advance(7 + len);
            extra += len;
            frames += 1;
        }
        let merged = scratch.split_to(first.len() + extra).freeze();
        (merged, extra, frames)
    }

    async fn drain_frame_body(&mut self, mut len: usize) -> std::io::Result<()> {
        while len > 0 {
            if !self.buf.is_empty() {
                let take = self.buf.len().min(len);
                self.buf.advance(take);
                len -= take;
                continue;
            }
            if self.buf.capacity() < DEMUX_SLAB_MIN_FREE {
                self.buf = BytesMut::with_capacity(DEMUX_SLAB_CAP);
            }
            if self.reader.read_buf(&mut self.buf).await? == 0 {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "AnyTLS frame body ended early",
                ));
            }
        }
        Ok(())
    }
}

pub(super) async fn session_demux(session: Arc<AnyTlsSession>, read: BoxedReader) {
    // Buffer the split TLS read half in a single `BytesMut` slab so 7-byte
    // frame headers do not bounce through `tokio::io::split`'s `BiLock` and
    // frame bodies freeze zero-copy without a second `memcpy`.
    let mut read = SlabReader::new(read);
    let mut coalesce_buf = BytesMut::new();
    let mut local_budget: Option<Arc<SessionLocalBudget>> = None;
    let mut local_avail: usize = 0;
    type TcpCacheEntry = (u32, mpsc::Sender<StreamEvent>, Arc<super::TcpInbound>);
    let mut tcp_cache: [Option<TcpCacheEntry>; 8] = std::array::from_fn(|_| None);
    let mut tcp_cache_next: usize = 0;
    let mut fail_reason: Option<anyhow::Error> = None;
    loop {
        let (cmd, sid, payload_len) = match read.read_frame_header().await {
            Ok(header) => header,
            Err(e) => {
                debug!("AnyTLS session {} demux read failed: {}", session.seq, e);
                fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                break;
            }
        };

        if cmd == CMD_PSH && payload_len != 0 {
            let (sink, cached_inbound) = match tcp_cache.iter().find_map(|slot| {
                let (cached_sid, tx, inb) = slot.as_ref()?;
                if *cached_sid == sid && !tx.is_closed() {
                    Some((tx.clone(), Arc::clone(inb)))
                } else {
                    None
                }
            }) {
                Some((tx, inb)) => (Some(StreamSink::Tcp(tx)), Some(inb)),
                None => (session.streams.lock().unwrap().get(&sid).cloned(), None),
            };
            match sink {
                Some(StreamSink::Tcp(tx)) => {
                    let inbound = match cached_inbound {
                        Some(inb) => Some(inb),
                        None => {
                            let found = session.tcp_inbound.lock().get(&sid).cloned();
                            if let Some(inb) = &found {
                                let idx = tcp_cache_next;
                                tcp_cache_next = (tcp_cache_next + 1) % tcp_cache.len();
                                tcp_cache[idx] = Some((sid, tx.clone(), Arc::clone(inb)));
                            }
                            found
                        }
                    };
                    let Some(inbound) = inbound else {
                        for slot in &mut tcp_cache {
                            if matches!(slot, Some((cached_sid, _, _)) if *cached_sid == sid) {
                                *slot = None;
                            }
                        }
                        session.end_stream(sid, false);
                        if let Err(e) = read.drain_frame_body(payload_len).await {
                            fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                            break;
                        }
                        session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                        continue;
                    };
                    let (credit, budget_wait) = {
                        if local_avail < payload_len
                            && let Some(pool) = &local_budget
                        {
                            local_avail += pool.drain_returned();
                        }
                        if local_avail >= payload_len
                            && let Some(pool) = &local_budget
                        {
                            local_avail -= payload_len;
                            (
                                Some(PayloadCredit::Local(LocalBudgetCredit::new(
                                    Arc::clone(pool),
                                    payload_len,
                                ))),
                                None,
                            )
                        } else if let Some(chunk) = session
                            .inbound_payload_budget
                            .try_acquire_chunk(payload_len)
                        {
                            let gained = chunk.num_permits();
                            let pool = match &local_budget {
                                Some(pool) => {
                                    pool.merge(chunk);
                                    Arc::clone(pool)
                                }
                                None => {
                                    let pool = SessionLocalBudget::new(chunk);
                                    session.inbound_payload_budget.register_local_budget(&pool);
                                    local_budget = Some(Arc::clone(&pool));
                                    pool
                                }
                            };
                            local_avail += gained;
                            local_avail -= payload_len;
                            (
                                Some(PayloadCredit::Local(LocalBudgetCredit::new(
                                    pool,
                                    payload_len,
                                ))),
                                None,
                            )
                        } else {
                            if let Some(pool) = &local_budget
                                && local_avail > 0
                            {
                                pool.return_unused(local_avail);
                                local_avail = 0;
                            }
                            match session
                                .inbound_payload_budget
                                .acquire(&session, sid, payload_len)
                                .await
                            {
                                Ok((permit, wait)) => (permit.map(PayloadCredit::Permit), wait),
                                Err(e) => {
                                    fail_reason = Some(
                                        anyhow::Error::new(e)
                                            .context("inbound payload budget closed"),
                                    );
                                    break;
                                }
                            }
                        }
                    };
                    let Some(credit) = credit else {
                        session.end_stream(sid, false);
                        if let Err(e) = complete_frame_body(
                            budget_wait.is_some(),
                            read.drain_frame_body(payload_len),
                        )
                        .await
                        {
                            fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                            break;
                        }
                        session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                        drop(budget_wait);
                        continue;
                    };
                    if tx.is_closed() {
                        drop(credit);
                        session.end_stream(sid, false);
                        if let Err(e) = complete_frame_body(
                            budget_wait.is_some(),
                            read.drain_frame_body(payload_len),
                        )
                        .await
                        {
                            fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                            break;
                        }
                        session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                        drop(budget_wait);
                        continue;
                    }
                    let mut credit = credit;
                    let mut data = match complete_frame_body(
                        budget_wait.is_some(),
                        read.read_frame_body(payload_len),
                    )
                    .await
                    {
                        Ok(data) => data,
                        Err(e) => {
                            fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                            break;
                        }
                    };
                    session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                    drop(budget_wait);
                    // Keep large frames (>= 16 KiB) strictly zero-copy; only coalesce
                    // already-buffered consecutive small frames (e.g. sing-box's smaller
                    // PSH chunks) so channel wakeups stay low without extra copies on bulk.
                    const SMALL_COALESCE_MIN: usize = 512;
                    const SMALL_COALESCE_MAX_FIRST: usize = 16 * 1024;
                    const SMALL_COALESCE_CAP: usize = 64 * 1024;
                    if let PayloadCredit::Local(local_credit) = &mut credit
                        && (SMALL_COALESCE_MIN..SMALL_COALESCE_MAX_FIRST).contains(&payload_len)
                        && local_avail > 0
                    {
                        let (merged, extra, extra_frames) = read.coalesce_small_psh(
                            sid,
                            data,
                            SMALL_COALESCE_CAP,
                            local_avail,
                            &mut coalesce_buf,
                        );
                        data = merged;
                        if extra > 0 {
                            local_avail -= extra;
                            local_credit.add_bytes(extra);
                            session
                                .rx_frame_seq
                                .fetch_add(extra_frames, Ordering::Relaxed);
                        }
                    }
                    session
                        .dispatch_payload_with_tx(
                            sid,
                            &tx,
                            InboundPayload::for_tcp_credit(data, credit, inbound),
                        )
                        .await;
                }
                Some(StreamSink::Uot(tx)) => {
                    let queue = match tx.try_reserve_owned() {
                        Ok(queue) => queue,
                        Err(_) => {
                            session.end_uot_stream(sid, true);
                            if let Err(e) = read.drain_frame_body(payload_len).await {
                                fail_reason =
                                    Some(anyhow::Error::new(e).context("demux read failed"));
                                break;
                            }
                            session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                    };
                    let credit = match session.inbound_payload_budget.try_acquire(payload_len) {
                        Ok(credit) => credit,
                        Err(_) => {
                            drop(queue);
                            session.end_uot_stream(sid, true);
                            if let Err(e) = read.drain_frame_body(payload_len).await {
                                fail_reason =
                                    Some(anyhow::Error::new(e).context("demux read failed"));
                                break;
                            }
                            session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                            continue;
                        }
                    };
                    let live = matches!(
                        session.streams.lock().unwrap().get(&sid),
                        Some(StreamSink::Uot(tx)) if !tx.is_closed()
                    );
                    if !live {
                        drop(queue);
                        drop(credit);
                        session.end_uot_stream(sid, true);
                        if let Err(e) = read.drain_frame_body(payload_len).await {
                            fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                            break;
                        }
                        session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                        continue;
                    }
                    let data = match read.read_frame_body(payload_len).await {
                        Ok(data) => data,
                        Err(e) => {
                            fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                            break;
                        }
                    };
                    session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                    queue.send(StreamEvent::Data(InboundPayload::new(data, credit)));
                }
                None => {
                    debug!(
                        "AnyTLS session {} PSH for unknown sid={} ({} bytes)",
                        session.seq, sid, payload_len
                    );
                    if let Err(e) = read.drain_frame_body(payload_len).await {
                        fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                        break;
                    }
                    session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
                }
            }
            continue;
        }

        let retain_body = matches!(
            cmd,
            CMD_SYNACK | CMD_ALERT | CMD_SERVER_SETTINGS | CMD_UPDATE_PADDING_SCHEME
        );
        let data = if retain_body {
            match read.read_frame_body(payload_len).await {
                Ok(data) => data,
                Err(e) => {
                    fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                    break;
                }
            }
        } else {
            if let Err(e) = read.drain_frame_body(payload_len).await {
                fail_reason = Some(anyhow::Error::new(e).context("demux read failed"));
                break;
            }
            Bytes::new()
        };

        session.rx_frame_seq.fetch_add(1, Ordering::Relaxed);
        match cmd {
            CMD_FIN => {
                for slot in &mut tcp_cache {
                    if matches!(slot, Some((cached_sid, _, _)) if *cached_sid == sid) {
                        *slot = None;
                    }
                }
                session.dispatch_fin(sid).await;
            }
            CMD_SYNACK => {
                session.settle_syn_pending(sid);
                session.observe_synack(sid, data.is_empty());
                if !data.is_empty() {
                    let shown = &data[..data.len().min(MAX_STREAM_ERROR_SOURCE_BYTES)];
                    let suffix = if shown.len() == data.len() {
                        ""
                    } else {
                        " [truncated]"
                    };
                    let message: Arc<str> = Arc::from(format!(
                        "target refused: {}{suffix}",
                        String::from_utf8_lossy(shown)
                    ));
                    debug!(
                        "AnyTLS session {} sid={} remote dial error: {}",
                        session.seq, sid, message
                    );
                    let error = anyhow::Error::msg(message.to_string());
                    let error = if session.tcp_sink_is_live(sid) {
                        anyhow::Error::new(crate::proxy::TargetFailure(error))
                    } else {
                        anyhow::Error::new(crate::proxy::NodeFailure(error))
                    };
                    session
                        .dispatch_error(sid, crate::SharedError::new(error))
                        .await;
                }
            }
            CMD_HEART_REQUEST => {
                if session
                    .enqueue_control(CMD_HEART_RESPONSE, sid, bytes::Bytes::new())
                    .is_err()
                {
                    break;
                }
            }
            CMD_ALERT if !data.is_empty() => {
                let shown = &data[..data.len().min(MAX_STREAM_ERROR_SOURCE_BYTES)];
                let suffix = if shown.len() == data.len() {
                    ""
                } else {
                    " [truncated]"
                };
                let alert = String::from_utf8_lossy(shown);
                warn!(
                    "AnyTLS session {} alert from server: {}{suffix}",
                    session.seq, alert
                );
                fail_reason = Some(anyhow::anyhow!("server alert: {alert}{suffix}"));
                break;
            }
            CMD_SERVER_SETTINGS => {
                if let Some(supports_synack) = server_synack_setting(&data) {
                    session
                        .peer_supports_synack
                        .store(supports_synack, Ordering::Release);
                }
            }
            CMD_UPDATE_PADDING_SCHEME if !data.is_empty() => {
                if session.padding_state.update(&data) {
                    debug!(
                        session = session.seq,
                        md5 = %session.padding_state.snapshot().md5,
                        "AnyTLS padding scheme updated"
                    );
                } else {
                    debug!(
                        session = session.seq,
                        "AnyTLS server sent an invalid padding scheme"
                    );
                }
            }
            CMD_WASTE
            | CMD_SETTINGS
            | CMD_HEART_RESPONSE
            | CMD_SYN
            | CMD_PSH
            | CMD_ALERT
            | CMD_UPDATE_PADDING_SCHEME => {}
            other => {
                debug!(
                    "AnyTLS session {} ignoring unknown cmd {}",
                    session.seq, other
                );
            }
        }
    }
    match fail_reason {
        Some(e) => session.fail(e),
        None => session.close(),
    }
}

impl tokio::io::AsyncRead for AnyTlsStream {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        out: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        let this = self.as_mut().get_mut();
        if this.read_eof {
            return std::task::Poll::Ready(Ok(()));
        }
        if let Some(e) = this.read_err.take() {
            this.read_eof = true;
            this._permit.take();
            return std::task::Poll::Ready(Err(e));
        }

        let mut receive = this.receive.lock();
        let mut got_any = receive
            .read_buf
            .as_ref()
            .is_some_and(|data| receive.read_pos < data.len());
        loop {
            let n = receive.read_buf.as_ref().map_or(0, |data| {
                (data.len() - receive.read_pos).min(out.remaining())
            });
            if n > 0 {
                let data = receive.read_buf.as_ref().expect("read payload present");
                out.put_slice(&data[receive.read_pos..receive.read_pos + n]);
                if receive.read_pos + n < data.len() {
                    data.note_progress();
                }
                receive.read_pos += n;
            }
            if receive
                .read_buf
                .as_ref()
                .is_some_and(|data| receive.read_pos == data.len())
            {
                receive.read_buf = None;
                receive.read_pos = 0;
            }
            if out.remaining() == 0 {
                return std::task::Poll::Ready(Ok(()));
            }

            let next = if got_any {
                match receive.rx.try_recv() {
                    Ok(ev) => std::task::Poll::Ready(Some(ev)),
                    Err(tokio::sync::mpsc::error::TryRecvError::Empty) => std::task::Poll::Pending,
                    Err(tokio::sync::mpsc::error::TryRecvError::Disconnected) => {
                        std::task::Poll::Ready(None)
                    }
                }
            } else {
                receive.rx.poll_recv(cx)
            };

            if matches!(next, std::task::Poll::Ready(Some(_))) {
                this.session.flush_overflow(this.sid);
            }
            match next {
                std::task::Poll::Ready(Some(StreamEvent::Data(data))) => {
                    receive.read_buf = Some(data);
                    got_any = true;
                }
                std::task::Poll::Ready(Some(StreamEvent::Error(e))) => {
                    receive.discard_payloads();
                    let killed = this.session.end_stream(this.sid, true);
                    let err = if killed {
                        std::io::Error::new(
                            std::io::ErrorKind::ConnectionReset,
                            "stream killed: slow consumer (HOL)",
                        )
                    } else {
                        std::io::Error::new(std::io::ErrorKind::ConnectionReset, e)
                    };

                    if got_any {
                        this.read_err = Some(err);
                        return std::task::Poll::Ready(Ok(()));
                    }
                    this.read_eof = true;
                    this._permit.take();
                    return std::task::Poll::Ready(Err(err));
                }
                std::task::Poll::Ready(Some(StreamEvent::Fin)) => {
                    receive.discard_payloads();
                    let killed = this.session.end_stream(this.sid, false);
                    if killed {
                        let err = std::io::Error::new(
                            std::io::ErrorKind::ConnectionReset,
                            "stream killed: slow consumer (HOL)",
                        );
                        if got_any {
                            this.read_err = Some(err);
                            return std::task::Poll::Ready(Ok(()));
                        }
                        this.read_eof = true;
                        this._permit.take();
                        return std::task::Poll::Ready(Err(err));
                    }
                    this.read_eof = true;
                    this._permit.take();
                    return std::task::Poll::Ready(Ok(()));
                }
                std::task::Poll::Ready(None) => {
                    receive.discard_payloads();
                    let killed = this.session.end_stream(this.sid, false);
                    let pending: Option<std::io::Error> =
                        if let Some(e) = this.session.terminal_error.get() {
                            Some(std::io::Error::new(
                                std::io::ErrorKind::ConnectionAborted,
                                e.clone(),
                            ))
                        } else if killed || receive.was_reset() {
                            Some(std::io::Error::new(
                                std::io::ErrorKind::ConnectionReset,
                                "stream reset: inbound payload budget",
                            ))
                        } else {
                            None
                        };
                    if let Some(err) = pending {
                        if got_any {
                            this.read_err = Some(err);
                            return std::task::Poll::Ready(Ok(()));
                        }
                        this.read_eof = true;
                        this._permit.take();
                        return std::task::Poll::Ready(Err(err));
                    }
                    this.read_eof = true;
                    this._permit.take();
                    return std::task::Poll::Ready(Ok(()));
                }
                std::task::Poll::Pending => {
                    return if got_any {
                        std::task::Poll::Ready(Ok(()))
                    } else {
                        std::task::Poll::Pending
                    };
                }
            }
        }
    }
}
