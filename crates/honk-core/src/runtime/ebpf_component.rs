//! Unix eBPF datapath lifecycle boundary hosting `ControlPlane`.
use std::sync::{
    Arc, Weak,
    atomic::{AtomicBool, Ordering},
};

use honk_adapter::{InboundRouter, InboundStatus, Lifecycle, StartStage};
use tokio::sync::{Mutex, mpsc, oneshot};

use crate::control::{ControlPlane, RuntimeEpoch};
use crate::engine::{ControlMutationCommand, EngineCore};

type EpochTask = tokio::task::JoinHandle<(Box<ControlPlane>, Option<anyhow::Error>)>;

enum EbpfSlot {
    Idle(Box<ControlPlane>),
    Prepared {
        plane: Box<ControlPlane>,
        epoch: Box<RuntimeEpoch>,
    },
    Running {
        stop_tx: oneshot::Sender<bool>,
        task: EpochTask,
    },
    Drained(Box<ControlPlane>),
    Closed,
}

/// Idempotent singleton lifecycle owner for `ControlPlane`.
///
/// Transitions strictly monotonically under `slot`:
/// `Idle -> Prepared -> Running -> Drained -> Closed`.
pub(crate) struct EbpfDatapathHandle {
    tag: String,
    core: Arc<EngineCore>,
    slot: Mutex<EbpfSlot>,
    fatal_tx: parking_lot::Mutex<Option<oneshot::Sender<anyhow::Error>>>,
    router: parking_lot::Mutex<Option<Weak<dyn InboundRouter>>>,
    running: Arc<AtomicBool>,
    drained: AtomicBool,
}

impl EbpfDatapathHandle {
    pub(crate) fn new(
        tag: String,
        plane: ControlPlane,
        fatal_tx: oneshot::Sender<anyhow::Error>,
    ) -> Self {
        let core = Arc::clone(plane.core());
        Self {
            tag,
            core,
            slot: Mutex::new(EbpfSlot::Idle(Box::new(plane))),
            fatal_tx: parking_lot::Mutex::new(Some(fatal_tx)),
            router: parking_lot::Mutex::new(None),
            running: Arc::new(AtomicBool::new(false)),
            drained: AtomicBool::new(false),
        }
    }

    pub(crate) fn tag(&self) -> &str {
        &self.tag
    }

    #[cfg(test)]
    pub(crate) fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub(crate) async fn prepare(&self) -> anyhow::Result<()> {
        let mut slot = self.slot.lock().await;
        let EbpfSlot::Idle(mut plane) = std::mem::replace(&mut *slot, EbpfSlot::Closed) else {
            anyhow::bail!("ebpf_inbound started from unexpected state");
        };
        let listeners = match plane.bind_runtime_listeners().await {
            Ok(listeners) => listeners,
            Err(err) => {
                *slot = EbpfSlot::Idle(plane);
                return Err(err);
            }
        };
        let epoch = match plane.prepare_epoch(listeners).await {
            Ok(epoch) => epoch,
            Err(err) => {
                *slot = EbpfSlot::Idle(plane);
                return Err(err);
            }
        };
        plane.configure_health_loop().await;
        *slot = EbpfSlot::Prepared {
            plane,
            epoch: Box::new(epoch),
        };
        Ok(())
    }

    /// Opens the prepared epoch (Step A, only fallible operation) and wires the
    /// executor, epoch loop, and `InboundStatus` (Step B, infallible).
    pub(crate) async fn open(&self, router: Option<&Arc<dyn InboundRouter>>) -> anyhow::Result<()> {
        let mut slot = self.slot.lock().await;
        let EbpfSlot::Prepared {
            mut plane,
            mut epoch,
        } = std::mem::replace(&mut *slot, EbpfSlot::Closed)
        else {
            anyhow::bail!("ebpf_inbound entered Started from unexpected state");
        };
        // Step A: on failure, nothing has been installed or spawned; keep Prepared
        // so BoxRuntime::start() unwinds via pre_close_drain + close().
        if let Err(err) = plane.open_epoch(&mut epoch).await {
            *slot = EbpfSlot::Prepared { plane, epoch };
            return Err(err);
        }
        // Step B: infallible maintenance/executor/loop wiring.
        plane.start_epoch_maintenance(&mut epoch).await;
        let (mut_tx, mut mut_rx) = mpsc::channel::<ControlMutationCommand>(64);
        self.core.set_datapath_executor(Some(mut_tx));
        let mut commands = plane.take_command_rx();
        let mut authorizations = self.core.authorizations.lock().clone();
        let (stop_tx, mut stop_rx) = oneshot::channel::<bool>();
        let core = Arc::clone(&self.core);
        let fatal_tx = self.fatal_tx.lock().take();
        self.running.store(true, Ordering::Release);
        let running = Arc::clone(&self.running);
        if let Some(router) = router {
            *self.router.lock() = Some(Arc::downgrade(router));
            let status_running = Arc::clone(&self.running);
            router.inbound_started(InboundStatus {
                tag: self.tag.clone(),
                kind: "ebpf",
                listen: None,
                running: Box::new(move || status_running.load(Ordering::Acquire)),
                tun: None,
            });
        }
        let task = tokio::spawn(async move {
            let fatal = plane
                .drive_epoch_loop(
                    &mut epoch,
                    &mut commands,
                    &mut authorizations,
                    Some(&mut mut_rx),
                    Some(&mut stop_rx),
                )
                .await;
            core.set_datapath_executor(None);
            running.store(false, Ordering::Release);
            if let (Some(tx), Some(err)) = (fatal_tx, fatal.as_ref()) {
                let _ = tx.send(anyhow::anyhow!("{err:#}"));
            }
            let drained = plane.drain_and_retire(Some(&mut epoch), fatal).await;
            (plane, drained.err())
        });
        *slot = EbpfSlot::Running { stop_tx, task };
        Ok(())
    }

    /// Stop mutation admission, drain and retire `ControlPlane` outside the 10s
    /// `BoxRuntime::close()` timeout (including unbounded `join_retirement_owner`).
    /// Idempotent across `pre_close_drain`, `abort_startup`, and normal shutdown.
    pub(crate) async fn drain_and_retire(&self, fatal: bool) -> anyhow::Result<()> {
        self.core.set_datapath_executor(None);
        self.core.close_inflight_mutations();
        self.core.wait_inflight_mutations().await;
        let mut slot = self.slot.lock().await;
        let current = std::mem::replace(&mut *slot, EbpfSlot::Closed);
        let (plane, result) = match current {
            EbpfSlot::Idle(mut plane) => {
                if fatal {
                    plane.mark_failed();
                }
                let res = plane.drain_and_retire(None, None).await;
                (Some(plane), res)
            }
            EbpfSlot::Prepared {
                mut plane,
                mut epoch,
            } => {
                if fatal {
                    plane.mark_failed();
                }
                let res = plane.drain_and_retire(Some(&mut epoch), None).await;
                (Some(plane), res)
            }
            EbpfSlot::Running { stop_tx, task } => {
                let _ = stop_tx.send(fatal);
                match task.await {
                    Ok((plane, err)) => (Some(plane), err.map_or(Ok(()), Err)),
                    Err(join_err) => (
                        None,
                        Err(anyhow::anyhow!("ebpf control task panicked: {join_err}")),
                    ),
                }
            }
            other => {
                *slot = other;
                return Ok(());
            }
        };
        if let Some(plane) = plane {
            *slot = EbpfSlot::Drained(plane);
        }
        self.running.store(false, Ordering::Release);
        self.drained.store(true, Ordering::Release);
        result
    }

    /// Perform the single `Drained -> Closed` transition and stop `InboundStatus`.
    /// Idempotent across repeated calls.
    pub(crate) async fn finalize_shutdown(&self) -> anyhow::Result<()> {
        let drain_res = if !self.drained.load(Ordering::Acquire) {
            self.drain_and_retire(true).await
        } else {
            Ok(())
        };
        if let Some(router) = self.router.lock().take().and_then(|w| w.upgrade()) {
            router.inbound_stopped(&self.tag);
        }
        let finalize_res = match std::mem::replace(&mut *self.slot.lock().await, EbpfSlot::Closed) {
            EbpfSlot::Drained(mut plane) => plane.finalize_shutdown().await,
            _ => Ok(()),
        };
        drain_res.and(finalize_res)
    }
}

pub(crate) struct EbpfInboundComponent(Arc<EbpfDatapathHandle>);

impl EbpfInboundComponent {
    pub(crate) fn new(plane: ControlPlane, fatal_tx: oneshot::Sender<anyhow::Error>) -> Self {
        let tag = plane
            .core()
            .state
            .config
            .try_read()
            .map(|cfg| cfg.ebpf_inbound().effective_tag().to_owned())
            .unwrap_or_else(|_| "ebpf-in".to_owned());
        Self(Arc::new(EbpfDatapathHandle::new(tag, plane, fatal_tx)))
    }

    pub(crate) async fn drain_and_retire(&self, fatal: bool) -> anyhow::Result<()> {
        self.0.drain_and_retire(fatal).await
    }
}

#[async_trait::async_trait]
impl Lifecycle for EbpfInboundComponent {
    fn name(&self) -> &str {
        self.0.tag()
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        match stage {
            StartStage::Initialize | StartStage::PostStart => Ok(()),
            StartStage::Start => self.0.prepare().await,
            StartStage::Started => self.0.open(None).await,
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.0.finalize_shutdown().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::box_runtime::BoxRuntime;

    struct FailingLaterComponent {
        log: Arc<parking_lot::Mutex<Vec<&'static str>>>,
    }

    #[async_trait::async_trait]
    impl Lifecycle for FailingLaterComponent {
        fn name(&self) -> &str {
            "failing_later"
        }

        async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
            if stage == StartStage::Start {
                self.log.lock().push("later_start_fail");
                anyhow::bail!("injected later component start failure");
            }
            Ok(())
        }

        async fn close(&self) -> anyhow::Result<()> {
            self.log.lock().push("later_close");
            Ok(())
        }
    }

    #[tokio::test]
    async fn ebpf_component_drains_prepared_plane_and_closes_idempotently_on_later_start_failure() {
        let mut config = honk_config::Config::default();
        config.ensure_builtin_nodes();
        config.ebpf_inbound_mut().nfqueue_enable = false;
        let dns_router = Arc::new(
            honk_dns::routing::DnsRouter::new(&honk_config::dns::DnsRouting::default()).unwrap(),
        );
        let forwarder = Arc::new(
            honk_dns::forwarder::DnsForwarder::new(
                Arc::new(
                    honk_dns::upstream_pool::UpstreamPool::new(&[], dns_router.clone()).unwrap(),
                ),
                Arc::new(tokio::sync::Mutex::new(honk_dns::cache::DnsCache::new(1))),
                dns_router,
            )
            .with_cache_enabled(false),
        );
        let plane = ControlPlane::new(
            config,
            Box::new(honk_ebpf_runtime::ebpf::mock::MockEbpfBackend::new()),
            honk_router::Router::new(&[], "direct").unwrap(),
            Arc::new(honk_outbound::proxy::ProxyRegistry::default_resolver().unwrap()),
            honk_dns::DnsResolver::new(&honk_config::dns::DnsConfig::default()).unwrap(),
            forwarder,
        )
        .unwrap();
        plane.startup_downgrades().record_userspace_only();

        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let comp = Arc::new(EbpfInboundComponent(Arc::new(EbpfDatapathHandle::new(
            "ebpf-in".into(),
            plane,
            fatal_tx,
        ))));
        let log = Arc::new(parking_lot::Mutex::new(Vec::new()));

        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::clone(&comp) as Arc<dyn Lifecycle>);
        rt.register_component(Arc::new(FailingLaterComponent {
            log: Arc::clone(&log),
        }));
        {
            let comp = Arc::clone(&comp);
            let log = Arc::clone(&log);
            rt.set_pre_close_drain(move || {
                Box::pin(async move {
                    assert!(matches!(
                        *comp.0.slot.lock().await,
                        EbpfSlot::Prepared { .. }
                    ));
                    comp.drain_and_retire(true)
                        .await
                        .expect("prepared plane drains cleanly");
                    assert!(matches!(*comp.0.slot.lock().await, EbpfSlot::Drained(_)));
                    log.lock().push("drain_and_retire");
                })
            });
        }

        let err = rt.start().await.expect_err("later component fails Start");
        assert!(
            err.to_string()
                .contains("injected later component start failure"),
            "{err:#}"
        );
        assert_eq!(
            *log.lock(),
            vec!["later_start_fail", "drain_and_retire", "later_close"]
        );
        assert!(comp.0.drained.load(Ordering::Acquire));
        assert!(matches!(*comp.0.slot.lock().await, EbpfSlot::Closed));

        comp.drain_and_retire(true)
            .await
            .expect("repeated drain_and_retire is idempotent");
        comp.close().await.expect("repeated close is idempotent");
        assert!(matches!(*comp.0.slot.lock().await, EbpfSlot::Closed));
    }
}
