//! Inbound payload retention, receive state, and frame-body timeout helpers.

use std::future::Future;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Weak};
use std::time::Duration;

use bytes::Bytes;
use parking_lot::Mutex;
use tokio::sync::{OwnedSemaphorePermit, mpsc};
use tokio::time::Instant;

use crate::overflow::OVERFLOW_STALL_GRACE;

pub const INBOUND_PAYLOAD_BUDGET: usize = 32 * 1024 * 1024;

/// Peer silence mid-frame after a budget wait. Independent of the overflow
/// reap grace: that one is tuned for reader progress, this one for a peer
/// that stops sending a frame body it announced.
pub const FRAME_BODY_STALL_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);

/// Inbound events delivered from the session demux to a stream task.
#[derive(Debug)]
pub enum StreamEvent<E> {
    Data(InboundPayload<E>),
    Fin,
    Error(E),
}

pub struct TcpInbound<E> {
    delivery: Mutex<()>,
    epoch: Instant,
    bytes: AtomicUsize,
    /// Encoded as `elapsed_ms + 1` from `epoch`; `0` means no retained bytes.
    last_progress_ms: AtomicU64,
    receive: Weak<Mutex<TcpReceiveState<E>>>,
}

impl<E> TcpInbound<E> {
    pub fn new(receive: &Arc<Mutex<TcpReceiveState<E>>>) -> Arc<Self> {
        Arc::new(Self {
            delivery: Mutex::new(()),
            epoch: Instant::now(),
            bytes: AtomicUsize::new(0),
            last_progress_ms: AtomicU64::new(0),
            receive: Arc::downgrade(receive),
        })
    }

    pub fn delivery_guard(&self) -> parking_lot::MutexGuard<'_, ()> {
        self.delivery.lock()
    }

    fn encode_now(&self) -> u64 {
        let ms = Instant::now()
            .saturating_duration_since(self.epoch)
            .as_millis();
        u64::try_from(ms).unwrap_or(u64::MAX - 1).saturating_add(1)
    }

    fn decode_instant(&self, encoded: u64) -> Option<Instant> {
        encoded
            .checked_sub(1)
            .map(|ms| self.epoch + Duration::from_millis(ms))
    }

    fn retain(&self, bytes: usize) {
        if self.bytes.fetch_add(bytes, Ordering::AcqRel) == 0 {
            self.last_progress_ms
                .store(self.encode_now(), Ordering::Release);
        }
    }

    fn release(&self, bytes: usize) {
        let prev = self.bytes.fetch_sub(bytes, Ordering::AcqRel);
        assert!(prev >= bytes, "AnyTLS inbound retention underflow");
        if prev == bytes {
            self.last_progress_ms.store(0, Ordering::Release);
        }
    }

    fn note_progress(&self) {
        if self.bytes.load(Ordering::Acquire) != 0 {
            self.last_progress_ms
                .store(self.encode_now(), Ordering::Release);
        }
    }

    pub fn stalled_since(&self) -> Option<Instant> {
        if self.bytes.load(Ordering::Acquire) == 0 {
            return None;
        }
        self.decode_instant(self.last_progress_ms.load(Ordering::Acquire))
    }

    pub fn reap_if_stalled<T>(
        &self,
        now: Instant,
        reap: impl FnOnce() -> T,
    ) -> Option<(Instant, usize, T)> {
        let receive = self.receive.upgrade()?;
        let mut receive = receive.lock();
        let bytes = self.bytes.load(Ordering::Acquire);
        let since = self.decode_instant(self.last_progress_ms.load(Ordering::Acquire))?;
        if bytes == 0 || now.saturating_duration_since(since) < OVERFLOW_STALL_GRACE {
            return None;
        }
        let result = reap();
        receive.reset = true;
        receive.discard_payloads();
        Some((since, bytes, result))
    }
}

pub struct TcpReceiveState<E> {
    pub rx: mpsc::Receiver<StreamEvent<E>>,
    pub read_buf: Option<InboundPayload<E>>,
    pub read_pos: usize,
    reset: bool,
}

impl<E> TcpReceiveState<E> {
    pub fn new(rx: mpsc::Receiver<StreamEvent<E>>) -> Self {
        Self {
            rx,
            read_buf: None,
            read_pos: 0,
            reset: false,
        }
    }

    pub fn discard_payloads(&mut self) {
        self.rx.close();
        self.read_buf = None;
        self.read_pos = 0;
        while self.rx.try_recv().is_ok() {}
    }

    pub fn was_reset(&self) -> bool {
        self.reset
    }
}

/// Per-session batched credit pool backed by one `OwnedSemaphorePermit`.
/// Dropping a [`LocalBudgetCredit`] only touches this session's own
/// `AtomicUsize`, keeping reader releases completely off the pool-wide
/// `Semaphore` cache line.
#[derive(Debug)]
pub struct SessionLocalBudget {
    permit: Mutex<Option<OwnedSemaphorePermit>>,
    returned: AtomicUsize,
}

impl SessionLocalBudget {
    pub fn new(permit: OwnedSemaphorePermit) -> Arc<Self> {
        Arc::new(Self {
            permit: Mutex::new(Some(permit)),
            returned: AtomicUsize::new(0),
        })
    }

    pub fn merge(&self, chunk: OwnedSemaphorePermit) {
        let mut guard = self.permit.lock();
        match guard.as_mut() {
            Some(existing) => existing.merge(chunk),
            None => *guard = Some(chunk),
        }
    }

    pub fn drain_returned(&self) -> usize {
        self.returned.swap(0, Ordering::Acquire)
    }

    /// Atomically move any reader-returned credits directly back to the global `Semaphore`.
    /// Safe to call concurrently with `drain_returned()` because `swap(0)` ensures each
    /// released byte is claimed exactly once.
    pub fn return_returned(&self) -> usize {
        let bytes = self.returned.swap(0, Ordering::Acquire);
        self.return_unused(bytes);
        bytes
    }

    /// Return `bytes` of currently unallocated local credit to the global `Semaphore`.
    pub fn return_unused(&self, bytes: usize) {
        if bytes == 0 {
            return;
        }
        let mut guard = self.permit.lock();
        if let Some(permit) = guard.as_mut() {
            let returned = permit.split(bytes);
            if permit.num_permits() == 0 {
                *guard = None;
            }
            drop(guard);
            drop(returned);
        }
    }
}

/// One in-flight payload's share of a [`SessionLocalBudget`].
#[derive(Debug)]
pub struct LocalBudgetCredit {
    pool: Arc<SessionLocalBudget>,
    bytes: usize,
}

impl LocalBudgetCredit {
    pub fn new(pool: Arc<SessionLocalBudget>, bytes: usize) -> Self {
        Self { pool, bytes }
    }

    pub fn add_bytes(&mut self, extra: usize) {
        self.bytes += extra;
    }
}

impl Drop for LocalBudgetCredit {
    fn drop(&mut self) {
        self.pool.returned.fetch_add(self.bytes, Ordering::Relaxed);
    }
}

/// Inbound budget credit guard held until a payload is consumed or dropped.
#[derive(Debug)]
pub enum PayloadCredit {
    Permit(OwnedSemaphorePermit),
    Local(LocalBudgetCredit),
}

pub struct InboundPayload<E> {
    data: Bytes,
    credit: Option<PayloadCredit>,
    retention: Option<Arc<TcpInbound<E>>>,
}

impl<E> std::fmt::Debug for InboundPayload<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InboundPayload")
            .field("len", &self.data.len())
            .finish()
    }
}

impl<E> InboundPayload<E> {
    pub fn new(data: Bytes, credit: OwnedSemaphorePermit) -> Self {
        debug_assert_eq!(data.len(), credit.num_permits());
        Self {
            data,
            credit: Some(PayloadCredit::Permit(credit)),
            retention: None,
        }
    }

    pub fn for_tcp(
        data: Bytes,
        credit: OwnedSemaphorePermit,
        retention: Arc<TcpInbound<E>>,
    ) -> Self {
        Self::for_tcp_credit(data, PayloadCredit::Permit(credit), retention)
    }

    pub fn for_tcp_credit(
        data: Bytes,
        credit: PayloadCredit,
        retention: Arc<TcpInbound<E>>,
    ) -> Self {
        retention.retain(data.len());
        Self {
            data,
            credit: Some(credit),
            retention: Some(retention),
        }
    }

    #[cfg(any(test, feature = "test_util"))]
    pub fn for_test(data: Vec<u8>) -> Self {
        let permits = Arc::new(tokio::sync::Semaphore::new(data.len()));
        let credit = permits
            .try_acquire_many_owned(data.len() as u32)
            .expect("test payload budget");
        Self::new(Bytes::from(data), credit)
    }

    pub fn note_progress(&self) {
        if let Some(retention) = &self.retention {
            retention.note_progress();
        }
    }

    pub fn delivery_owner(&self) -> Arc<TcpInbound<E>> {
        Arc::clone(
            self.retention
                .as_ref()
                .expect("TCP inbound payload owns delivery state"),
        )
    }

    pub fn into_parts(mut self) -> (Bytes, OwnedSemaphorePermit) {
        debug_assert!(self.retention.is_none());
        let data = std::mem::take(&mut self.data);
        let credit = match self.credit.take().expect("inbound payload owns credit") {
            PayloadCredit::Permit(permit) => permit,
            PayloadCredit::Local(_) => unreachable!("UoT payload always owns a Semaphore permit"),
        };
        (data, credit)
    }
}

impl<E> Drop for InboundPayload<E> {
    fn drop(&mut self) {
        if let Some(retention) = &self.retention {
            retention.release(self.data.len());
        }
    }
}

impl<E> std::ops::Deref for InboundPayload<E> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

#[cfg(any(test, feature = "test_util"))]
impl<E> PartialEq<Vec<u8>> for InboundPayload<E> {
    fn eq(&self, other: &Vec<u8>) -> bool {
        self.data.as_ref() == other.as_slice()
    }
}

pub async fn complete_frame_body<T>(
    budget_waited: bool,
    body: impl Future<Output = std::io::Result<T>>,
) -> std::io::Result<T> {
    if !budget_waited {
        return body.await;
    }
    tokio::time::timeout(FRAME_BODY_STALL_TIMEOUT, body)
        .await
        .map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "AnyTLS frame body stalled after inbound budget wait",
            )
        })?
}
