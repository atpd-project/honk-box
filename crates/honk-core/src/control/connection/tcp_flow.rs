//! Ownership of one intercepted TCP flow: its kernel pin, its tracker entry and its retirement.

use std::collections::HashMap;
#[cfg(test)]
use std::collections::HashSet;
use std::sync::Arc;

#[cfg(test)]
use honk_ebpf_common::RedirectTuple;
use honk_ebpf_common::TuplesKey;
use tokio::net::TcpStream;
use tracing::error;

use crate::connection_tracker::ConnectionTracker;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(in crate::control) struct TcpFlowKey {
    src_ip: [u8; 16],
    dst_ip: [u8; 16],
    src_port: u16,
    dst_port: u16,
    l4proto: u8,
}

impl TcpFlowKey {
    pub(in crate::control) fn from_tuples(tuples: &TuplesKey) -> Self {
        Self {
            src_ip: *tuples.src_ip.as_bytes(),
            dst_ip: *tuples.dst_ip.as_bytes(),
            src_port: tuples.src_port,
            dst_port: tuples.dst_port,
            l4proto: tuples.l4proto,
        }
    }

    #[cfg(test)]
    pub(in crate::control) fn from_redirect(tuple: &RedirectTuple) -> Self {
        Self {
            src_ip: *tuple.src_ip.as_bytes(),
            dst_ip: *tuple.dst_ip.as_bytes(),
            src_port: tuple.src_port,
            dst_port: tuple.dst_port,
            l4proto: tuple.l4proto,
        }
    }
}

#[derive(Default)]
pub(in crate::control) struct TcpFlowPins {
    inner: parking_lot::Mutex<HashMap<TcpFlowKey, usize>>,
    pub(in crate::control) reloads: super::reload_signal::ReloadSignal,
}

impl TcpFlowPins {
    pub(in crate::control) fn contains(&self, tuples: &TuplesKey) -> bool {
        self.inner
            .lock()
            .contains_key(&TcpFlowKey::from_tuples(tuples))
    }

    fn retain(&self, key: TcpFlowKey) {
        *self.inner.lock().entry(key).or_default() += 1;
    }

    fn release(&self, key: TcpFlowKey) -> Option<bool> {
        let mut pins = self.inner.lock();
        let owners = pins.get_mut(&key)?;
        if *owners > 1 {
            *owners -= 1;
            Some(false)
        } else {
            pins.remove(&key);
            Some(true)
        }
    }

    #[cfg(test)]
    pub(in crate::control) fn snapshot(&self) -> HashSet<TcpFlowKey> {
        self.inner.lock().keys().copied().collect()
    }

    #[cfg(test)]
    pub(in crate::control) fn retain_for_test(&self, key: TcpFlowKey) {
        self.retain(key);
    }

    #[cfg(test)]
    pub(in crate::control) fn release_for_test(&self, key: TcpFlowKey) -> Option<bool> {
        self.release(key)
    }
}

struct LocalPin {
    pins: Arc<TcpFlowPins>,
    key: Option<TcpFlowKey>,
}

impl LocalPin {
    fn release_once(&mut self) -> anyhow::Result<()> {
        if let Some(key) = self.key.take() {
            anyhow::ensure!(
                self.pins.release(key).is_some(),
                "TCP flow lost its local pin"
            );
        }
        Ok(())
    }

    fn release(mut self) -> anyhow::Result<()> {
        self.release_once()
    }
}

impl Drop for LocalPin {
    fn drop(&mut self) {
        if let Err(error) = self.release_once() {
            error!(%error, "TCP flow pin release found no owner");
        }
    }
}

struct FlowPin {
    local: Option<LocalPin>,
    kernel: Option<honk_ebpf_runtime::ebpf::TcpPin>,
}

impl FlowPin {
    fn new(
        pins: Arc<TcpFlowPins>,
        key: TcpFlowKey,
        kernel: honk_ebpf_runtime::ebpf::TcpPin,
    ) -> Self {
        pins.retain(key);
        Self {
            local: Some(LocalPin {
                pins,
                key: Some(key),
            }),
            kernel: Some(kernel),
        }
    }

    fn release(&mut self) -> anyhow::Result<()> {
        let local = self
            .local
            .take()
            .ok_or_else(|| anyhow::anyhow!("TCP retirement lost its local pin"))
            .and_then(LocalPin::release);
        let native = self
            .kernel
            .take()
            .map(honk_ebpf_runtime::ebpf::TcpPin::release)
            .unwrap_or(Ok(()));
        match (local, native) {
            (Ok(()), Ok(())) => Ok(()),
            (Err(local), Err(native)) => {
                Err(local.context(format!("native TCP pin release also failed: {native:#}")))
            }
            (Err(error), _) | (_, Err(error)) => Err(error),
        }
    }
}

#[derive(Default)]
pub(in crate::control) struct RetireAck {
    pub(in crate::control) close: Option<crate::connection_tracker::CloseCompletion>,
    pub(in crate::control) outbound: Option<crate::stats::ActiveConnectionGuard>,
}

pub(in crate::control) struct TcpFlowGuard {
    stream: Option<TcpStream>,
    pub(in crate::control) tuples: TuplesKey,
    pub(in crate::control) incarnation: u64,
    pin: FlowPin,
    retirement: Arc<crate::control::retirement_worker::RetirementPort>,
    tracker: Arc<ConnectionTracker>,
    tracker_id: Option<String>,
    ack: RetireAck,
}

impl TcpFlowGuard {
    pub(in crate::control) fn new(
        stream: TcpStream,
        tuples: TuplesKey,
        incarnation: u64,
        pins: Arc<TcpFlowPins>,
        tracker: Arc<ConnectionTracker>,
        retirement: Arc<crate::control::retirement_worker::RetirementPort>,
        kernel: honk_ebpf_runtime::ebpf::TcpPin,
    ) -> Self {
        let pin_key = TcpFlowKey::from_tuples(&tuples);
        Self {
            stream: Some(stream),
            tuples,
            incarnation,
            pin: FlowPin::new(pins, pin_key, kernel),
            retirement,
            tracker,
            tracker_id: None,
            ack: RetireAck::default(),
        }
    }

    pub(in crate::control) fn stream_mut(&mut self) -> &mut TcpStream {
        self.stream
            .as_mut()
            .expect("accepted socket is closed only by retirement")
    }

    /// Fully close the accepted socket while its redirect entry still exists,
    /// so the client's reply or RST reaches daens instead of the host
    /// forwarding path.
    pub(in crate::control) fn close_transport(&mut self) {
        self.stream = None;
    }

    #[cfg(test)]
    pub(in crate::control) fn track(&mut self, entry: crate::connection_tracker::ConnectionEntry) {
        assert!(
            self.tracker_id.is_none(),
            "TCP flow tracker attached more than once"
        );
        self.tracker_id = Some(self.tracker.register(entry));
    }

    pub(super) fn track_if_enabled(
        &mut self,
        make_entry: impl FnOnce() -> crate::connection_tracker::ConnectionEntry,
        owner: crate::connection_tracker::ConnectionOwner,
    ) -> Option<String> {
        assert!(
            self.tracker_id.is_none(),
            "TCP flow tracker attached more than once"
        );
        if !self.tracker.is_enabled() {
            return None;
        }
        let id = self.tracker.register_owned(make_entry(), owner);
        self.tracker_id = Some(id.clone());
        Some(id)
    }

    fn untrack(&mut self) {
        if let Some(id) = self.tracker_id.take() {
            self.tracker.remove(&id);
        }
    }

    pub(in crate::control) fn release_pin(&mut self) -> anyhow::Result<()> {
        self.pin.release()
    }

    pub(in crate::control) fn finish_retirement(mut self, success: bool) {
        let close = self.ack.close.take();
        let outbound = self.ack.outbound.take();
        drop(self);
        drop(outbound);
        if let Some(close) = close {
            close.0.finish(success);
        }
    }

    pub(in crate::control) async fn retire(mut self, ack: RetireAck) -> bool {
        self.ack = ack;
        let sender = self.retirement.sink.lock().clone();
        let Some(sender) = sender else {
            error!(?self.tuples, "TCP retirement worker is unavailable");
            return false;
        };
        // Before this admission point cancellation only drops the guard. After
        // it, the joined worker owns the socket, pins and tracker to completion.
        let Ok(permit) = sender.reserve_owned().await else {
            error!(?self.tuples, "TCP retirement worker closed admission");
            return false;
        };
        let (completion, result) = tokio::sync::oneshot::channel();
        permit.send(crate::control::retirement_worker::TcpRetirement {
            flow: self,
            completion,
        });
        result.await.unwrap_or(false)
    }
}

impl Drop for TcpFlowGuard {
    fn drop(&mut self) {
        self.untrack();
    }
}

#[cfg(test)]
#[path = "tcp_flow_lifecycle_tests.rs"]
mod tcp_flow_lifecycle_tests;
