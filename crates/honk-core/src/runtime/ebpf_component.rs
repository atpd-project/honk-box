//! Unix eBPF datapath lifecycle boundary hosting `ControlPlane`.
#[cfg(test)]
use std::sync::atomic::AtomicUsize;
use std::sync::{
    Arc, Weak,
    atomic::{AtomicBool, Ordering},
};

use honk_adapter::{InboundRouter, InboundStatus};
use honk_config::inbound::InboundConfig;
use tokio::sync::{Mutex, mpsc, oneshot};

use crate::box_runtime::{InboundFactory, InboundHandle};
use crate::control::{ControlPlane, RuntimeEpoch};
use crate::engine::{ControlMutationCommand, EngineCore};

type EpochTask = tokio::task::JoinHandle<(Box<ControlPlane>, Option<anyhow::Error>)>;

const FACTORY_CONSUMED_MSG: &str = "ebpf inbound factory was already consumed; recovering or adding an ebpf inbound requires restarting honk-box";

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
    publish_status: bool,
    core: Arc<EngineCore>,
    slot: Mutex<EbpfSlot>,
    fatal_tx: parking_lot::Mutex<Option<oneshot::Sender<anyhow::Error>>>,
    router: parking_lot::Mutex<Option<Weak<dyn InboundRouter>>>,
    running: Arc<AtomicBool>,
    drained: AtomicBool,
    drain_timed_out: AtomicBool,
    #[cfg(test)]
    drain_attempts: AtomicUsize,
}

impl EbpfDatapathHandle {
    pub(crate) fn new(
        tag: String,
        publish_status: bool,
        plane: ControlPlane,
        fatal_tx: oneshot::Sender<anyhow::Error>,
    ) -> Self {
        let core = Arc::clone(plane.core());
        Self {
            tag,
            publish_status,
            core,
            slot: Mutex::new(EbpfSlot::Idle(Box::new(plane))),
            fatal_tx: parking_lot::Mutex::new(Some(fatal_tx)),
            router: parking_lot::Mutex::new(None),
            running: Arc::new(AtomicBool::new(false)),
            drained: AtomicBool::new(false),
            drain_timed_out: AtomicBool::new(false),
            #[cfg(test)]
            drain_attempts: AtomicUsize::new(0),
        }
    }

    pub(crate) fn mark_drain_timed_out(&self) {
        self.drain_timed_out.store(true, Ordering::Release);
        self.running.store(false, Ordering::Release);
    }

    pub(crate) fn tag(&self) -> &str {
        &self.tag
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
        let mut authorizations = self.core.subscriptions.authorizations.lock().clone();
        let (stop_tx, mut stop_rx) = oneshot::channel::<bool>();
        let core = Arc::clone(&self.core);
        let fatal_tx = self.fatal_tx.lock().take();
        self.running.store(true, Ordering::Release);
        let running = Arc::clone(&self.running);
        if self.publish_status
            && let Some(router) = router
        {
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
        if self.drain_timed_out.load(Ordering::Acquire) {
            return Ok(());
        }
        #[cfg(test)]
        self.drain_attempts.fetch_add(1, Ordering::AcqRel);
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
    /// Idempotent across repeated calls. After a drain timeout, skips re-drain and
    /// avoids blocking on a slot lock held by the background drain task.
    pub(crate) async fn finalize_shutdown(&self) -> anyhow::Result<()> {
        if self.drain_timed_out.load(Ordering::Acquire) {
            if let Some(router) = self.router.lock().take().and_then(|w| w.upgrade()) {
                router.inbound_stopped(&self.tag);
            }
            return match self.slot.try_lock() {
                Ok(mut slot) => match std::mem::replace(&mut *slot, EbpfSlot::Closed) {
                    EbpfSlot::Drained(mut plane) => plane.finalize_shutdown().await,
                    other => {
                        *slot = other;
                        Ok(())
                    }
                },
                Err(_) => {
                    tracing::warn!(
                        "skipping eBPF re-drain and slot finalization after drain timeout; background drain task still owns slot"
                    );
                    Ok(())
                }
            };
        }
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

/// [`InboundHandle`] adapter over the singleton [`EbpfDatapathHandle`].
pub(crate) struct EbpfInboundHandle(Arc<EbpfDatapathHandle>);

#[async_trait::async_trait]
impl InboundHandle for EbpfInboundHandle {
    fn tag(&self) -> &str {
        self.0.tag()
    }

    fn kind(&self) -> &'static str {
        "ebpf"
    }

    async fn open(&self, router: &Arc<dyn InboundRouter>) -> anyhow::Result<()> {
        self.0.open(Some(router)).await
    }

    async fn pre_close_drain(&self, fatal: bool) -> anyhow::Result<()> {
        self.0.drain_and_retire(fatal).await
    }

    async fn close(&self) -> anyhow::Result<()> {
        self.0.finalize_shutdown().await
    }
}

/// One-shot gateway factory owning the process's singleton `ControlPlane`.
/// Once taken, process restart is the only recovery.
pub(crate) struct GatewayEbpfFactory {
    slot: parking_lot::Mutex<Option<(ControlPlane, oneshot::Sender<anyhow::Error>)>>,
    active: parking_lot::Mutex<Option<Arc<EbpfDatapathHandle>>>,
    drain_timed_out: AtomicBool,
}

impl GatewayEbpfFactory {
    pub(crate) fn new(plane: ControlPlane, fatal_tx: oneshot::Sender<anyhow::Error>) -> Self {
        Self {
            slot: parking_lot::Mutex::new(Some((plane, fatal_tx))),
            active: parking_lot::Mutex::new(None),
            drain_timed_out: AtomicBool::new(false),
        }
    }

    pub(crate) fn mark_drain_timed_out(&self) {
        self.drain_timed_out.store(true, Ordering::Release);
        if let Some(handle) = self.active.lock().clone() {
            handle.mark_drain_timed_out();
        }
    }

    pub(crate) async fn drain_with_timeout(
        self: &Arc<Self>,
        fatal: bool,
        timeout: std::time::Duration,
    ) -> anyhow::Result<()> {
        let factory = Arc::clone(self);
        let drain_task = tokio::spawn(async move { factory.drain_and_retire(fatal).await });
        match tokio::time::timeout(timeout, drain_task).await {
            Ok(Ok(res)) => res,
            Ok(Err(join_err)) => Err(anyhow::anyhow!("eBPF drain task panicked: {join_err}")),
            Err(_) => {
                self.mark_drain_timed_out();
                tracing::error!(
                    timeout_secs = timeout.as_secs(),
                    "eBPF drain exceeded deadline; leaving drain task running and proceeding to close and finalize persistence"
                );
                Err(anyhow::anyhow!(
                    "eBPF drain exceeded {}s deadline",
                    timeout.as_secs()
                ))
            }
        }
    }

    async fn take_and_prepare(
        &self,
        tag: String,
        publish_status: bool,
    ) -> anyhow::Result<Arc<dyn InboundHandle>> {
        let (plane, fatal_tx) = self
            .slot
            .lock()
            .take()
            .ok_or_else(|| anyhow::anyhow!("{FACTORY_CONSUMED_MSG}"))?;
        let handle = Arc::new(EbpfDatapathHandle::new(
            tag,
            publish_status,
            plane,
            fatal_tx,
        ));
        *self.active.lock() = Some(Arc::clone(&handle));
        if let Err(err) = handle.prepare().await {
            let _ = handle.drain_and_retire(true).await;
            let _ = handle.finalize_shutdown().await;
            return Err(err);
        }
        Ok(Arc::new(EbpfInboundHandle(handle)))
    }

    /// Idempotent drain across pre-`Start` (unconsumed `slot`), active, or already-closed state.
    pub(crate) async fn drain_and_retire(&self, fatal: bool) -> anyhow::Result<()> {
        let active = self.active.lock().clone();
        if let Some(handle) = active {
            return handle.drain_and_retire(fatal).await;
        }
        if self.drain_timed_out.load(Ordering::Acquire) {
            return Ok(());
        }
        let unconsumed = self.slot.lock().take();
        if let Some((plane, fatal_tx)) = unconsumed {
            let handle = Arc::new(EbpfDatapathHandle::new(
                "ebpf-in".to_owned(),
                false,
                plane,
                fatal_tx,
            ));
            *self.active.lock() = Some(Arc::clone(&handle));
            return handle.drain_and_retire(fatal).await;
        }
        Ok(())
    }

    /// Idempotent finalization across pre-`Start`, active, or already-closed state.
    pub(crate) async fn finalize_shutdown(&self) -> anyhow::Result<()> {
        let active = self.active.lock().clone();
        if let Some(handle) = active {
            return handle.finalize_shutdown().await;
        }
        if self.drain_timed_out.load(Ordering::Acquire) {
            return Ok(());
        }
        let unconsumed = self.slot.lock().take();
        if let Some((plane, fatal_tx)) = unconsumed {
            let handle = Arc::new(EbpfDatapathHandle::new(
                "ebpf-in".to_owned(),
                false,
                plane,
                fatal_tx,
            ));
            *self.active.lock() = Some(Arc::clone(&handle));
            return handle.finalize_shutdown().await;
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl InboundFactory for GatewayEbpfFactory {
    async fn create_and_prepare(
        &self,
        cfg: &InboundConfig,
        _router: &Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Arc<dyn InboundHandle>> {
        let ebpf = cfg
            .as_ebpf()
            .ok_or_else(|| anyhow::anyhow!("GatewayEbpfFactory only handles ebpf inbounds"))?;
        self.take_and_prepare(ebpf.effective_tag().to_owned(), true)
            .await
    }

    async fn prepare_control_fallback(
        &self,
        _router: &Arc<dyn InboundRouter>,
    ) -> anyhow::Result<Option<Arc<dyn InboundHandle>>> {
        Ok(Some(
            self.take_and_prepare("ebpf-control".to_owned(), false)
                .await?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::box_runtime::{BoxRuntime, InboundComponent};

    fn test_plane() -> ControlPlane {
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
        plane
    }

    struct FailingLaterComponent {
        log: Arc<parking_lot::Mutex<Vec<&'static str>>>,
    }

    #[async_trait::async_trait]
    impl honk_adapter::Lifecycle for FailingLaterComponent {
        fn name(&self) -> &str {
            "failing_later"
        }

        async fn start(&self, stage: honk_adapter::StartStage) -> anyhow::Result<()> {
            if stage == honk_adapter::StartStage::Start {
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
        let plane = test_plane();
        let router: Arc<dyn InboundRouter> = plane.core().flow_router();
        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let factory = Arc::new(GatewayEbpfFactory::new(plane, fatal_tx));
        let cfg = honk_config::inbound::EbpfInboundConfig {
            nfqueue_enable: false,
            ..Default::default()
        };
        let inbounds = Arc::new(
            InboundComponent::new(
                vec![InboundConfig::from_ebpf("ebpf-in".into(), cfg)],
                router,
            )
            .with_ebpf_factory(Some(Arc::clone(&factory) as Arc<dyn InboundFactory>)),
        );
        let log = Arc::new(parking_lot::Mutex::new(Vec::new()));

        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::clone(&inbounds) as Arc<dyn honk_adapter::Lifecycle>);
        rt.register_component(Arc::new(FailingLaterComponent {
            log: Arc::clone(&log),
        }));
        {
            let factory = Arc::clone(&factory);
            let log = Arc::clone(&log);
            rt.set_pre_close_drain(move || {
                Box::pin(async move {
                    let active = factory.active.lock().clone().expect("active handle");
                    assert!(matches!(
                        *active.slot.lock().await,
                        EbpfSlot::Prepared { .. }
                    ));
                    factory
                        .drain_and_retire(true)
                        .await
                        .expect("prepared plane drains cleanly");
                    assert!(matches!(*active.slot.lock().await, EbpfSlot::Drained(_)));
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
        let active = factory.active.lock().clone().expect("active handle");
        assert!(active.drained.load(Ordering::Acquire));
        assert!(matches!(*active.slot.lock().await, EbpfSlot::Closed));

        factory
            .drain_and_retire(true)
            .await
            .expect("repeated drain_and_retire is idempotent");
        factory
            .finalize_shutdown()
            .await
            .expect("repeated finalize_shutdown is idempotent");
        assert!(matches!(*active.slot.lock().await, EbpfSlot::Closed));
    }

    #[tokio::test]
    async fn prepare_failure_drains_and_leaves_zero_residual_state() {
        let blocker = std::net::TcpListener::bind("0.0.0.0:0").unwrap();
        let occupied = blocker.local_addr().unwrap().port();
        let mut config = honk_config::Config::default();
        config.ensure_builtin_nodes();
        config.ebpf_inbound_mut().nfqueue_enable = false;
        config.ebpf_inbound_mut().tproxy_port = occupied;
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
        let router: Arc<dyn InboundRouter> = plane.core().flow_router();
        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let factory = GatewayEbpfFactory::new(plane, fatal_tx);
        let ib_cfg = InboundConfig::from_ebpf(
            "ebpf-in".into(),
            honk_config::inbound::EbpfInboundConfig {
                nfqueue_enable: false,
                tproxy_port: occupied,
                ..Default::default()
            },
        );
        let err = match factory.create_and_prepare(&ib_cfg, &router).await {
            Ok(_) => panic!("occupied tproxy_port must fail prepare"),
            Err(err) => err,
        };
        assert!(!err.to_string().is_empty());
        let active = factory.active.lock().clone().expect("active handle");
        assert!(active.drained.load(Ordering::Acquire));
        assert!(matches!(*active.slot.lock().await, EbpfSlot::Closed));

        let consumed_err = match factory.create_and_prepare(&ib_cfg, &router).await {
            Ok(_) => panic!("second create_and_prepare must fail closed"),
            Err(err) => err,
        };
        assert!(
            consumed_err.to_string().contains("restarting honk-box"),
            "{consumed_err:#}"
        );
        drop(blocker);
    }

    #[tokio::test]
    async fn missing_factory_and_consumed_factory_fail_closed() {
        let plane = test_plane();
        let router: Arc<dyn InboundRouter> = plane.core().flow_router();
        let ib_cfg = InboundConfig::from_ebpf(
            "ebpf-in".into(),
            honk_config::inbound::EbpfInboundConfig {
                nfqueue_enable: false,
                ..Default::default()
            },
        );
        let direct_err = match honk_inbound::InboundServer::start(
            std::slice::from_ref(&ib_cfg),
            Arc::clone(&router),
        )
        .await
        {
            Ok(_) => panic!("honk-inbound must refuse ebpf without factory"),
            Err(err) => err,
        };
        assert!(
            direct_err
                .to_string()
                .contains("requires a registered datapath factory"),
            "{direct_err:#}"
        );
        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let factory = GatewayEbpfFactory::new(plane, fatal_tx);
        let handle = factory.create_and_prepare(&ib_cfg, &router).await.unwrap();
        let second_err = match factory.create_and_prepare(&ib_cfg, &router).await {
            Ok(_) => panic!("factory must be one-shot"),
            Err(err) => err,
        };
        assert!(second_err.to_string().contains(FACTORY_CONSUMED_MSG));
        handle.close().await.unwrap();
    }

    fn runnable_test_plane() -> ControlPlane {
        let mut plane = test_plane();
        plane.set_mode_state(Arc::new(parking_lot::RwLock::new(
            crate::mode::ModeState::native(honk_router::builtin_clash_modes().into()),
        )));
        plane.start_datapath_flags_coordinator().unwrap();
        plane
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn real_handle_concurrent_double_finalize_and_drain_race_are_idempotent() {
        let plane = runnable_test_plane();
        let router: Arc<dyn InboundRouter> = plane.core().flow_router();
        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let factory = Arc::new(GatewayEbpfFactory::new(plane, fatal_tx));
        let ib_cfg = InboundConfig::from_ebpf(
            "ebpf-in".into(),
            honk_config::inbound::EbpfInboundConfig {
                nfqueue_enable: false,
                ..Default::default()
            },
        );
        let handle = factory.create_and_prepare(&ib_cfg, &router).await.unwrap();
        handle.open(&router).await.unwrap();
        let active = factory.active.lock().clone().expect("active handle");
        assert!(active.running.load(Ordering::Acquire));

        let barrier = Arc::new(tokio::sync::Barrier::new(4));
        let (r1, r2, r3, r4) = tokio::join!(
            {
                let (b, f) = (Arc::clone(&barrier), Arc::clone(&factory));
                async move {
                    b.wait().await;
                    f.drain_and_retire(false).await
                }
            },
            {
                let (b, f) = (Arc::clone(&barrier), Arc::clone(&factory));
                async move {
                    b.wait().await;
                    f.drain_and_retire(true).await
                }
            },
            {
                let (b, h) = (Arc::clone(&barrier), Arc::clone(&handle));
                async move {
                    b.wait().await;
                    h.close().await
                }
            },
            {
                let (b, f) = (Arc::clone(&barrier), Arc::clone(&factory));
                async move {
                    b.wait().await;
                    f.finalize_shutdown().await
                }
            },
        );
        r1.expect("graceful drain_and_retire never returns fatal error");
        let mut fatal_winners = 0usize;
        for (label, res) in [
            ("drain_and_retire(true)", r2),
            ("handle.close()", r3),
            ("factory.finalize_shutdown()", r4),
        ] {
            match res {
                Ok(()) => {}
                Err(err) => {
                    assert!(
                        err.to_string().contains("fatal shutdown requested"),
                        "unexpected error from {label}: {err:#}"
                    );
                    fatal_winners += 1;
                }
            }
        }
        assert!(
            fatal_winners <= 1,
            "at most one fatal caller may win the Running slot lock, got {fatal_winners}"
        );
        assert!(active.drained.load(Ordering::Acquire));
        assert!(!active.running.load(Ordering::Acquire));
        assert!(matches!(*active.slot.lock().await, EbpfSlot::Closed));

        let (f1, f2) = tokio::join!(handle.close(), factory.finalize_shutdown());
        f1.expect("post-race handle.close is idempotent");
        f2.expect("post-race factory.finalize_shutdown is idempotent");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn real_handle_prepared_abort_vs_close_race_is_idempotent() {
        let plane = test_plane();
        let router: Arc<dyn InboundRouter> = plane.core().flow_router();
        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let factory = Arc::new(GatewayEbpfFactory::new(plane, fatal_tx));
        let ib_cfg = InboundConfig::from_ebpf(
            "ebpf-in".into(),
            honk_config::inbound::EbpfInboundConfig {
                nfqueue_enable: false,
                ..Default::default()
            },
        );
        let handle = factory.create_and_prepare(&ib_cfg, &router).await.unwrap();
        let active = factory.active.lock().clone().expect("active handle");
        assert!(matches!(
            *active.slot.lock().await,
            EbpfSlot::Prepared { .. }
        ));

        let barrier = Arc::new(tokio::sync::Barrier::new(2));
        let (r1, r2) = tokio::join!(
            {
                let (b, f) = (Arc::clone(&barrier), Arc::clone(&factory));
                async move {
                    b.wait().await;
                    f.drain_and_retire(true).await
                }
            },
            {
                let (b, h) = (Arc::clone(&barrier), Arc::clone(&handle));
                async move {
                    b.wait().await;
                    h.close().await
                }
            },
        );
        r1.expect("prepared drain_and_retire succeeds");
        r2.expect("prepared handle.close succeeds");
        assert!(active.drained.load(Ordering::Acquire));
        assert!(!active.running.load(Ordering::Acquire));
        assert!(matches!(*active.slot.lock().await, EbpfSlot::Closed));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn drain_timeout_skips_re_drain_and_unblocks_box_runtime_close() {
        let plane = runnable_test_plane();
        let router: Arc<dyn InboundRouter> = plane.core().flow_router();
        let (fatal_tx, _fatal_rx) = oneshot::channel();
        let factory = Arc::new(GatewayEbpfFactory::new(plane, fatal_tx));
        let cfg = honk_config::inbound::EbpfInboundConfig {
            nfqueue_enable: false,
            ..Default::default()
        };
        let inbounds = Arc::new(
            InboundComponent::new(
                vec![InboundConfig::from_ebpf("ebpf-in".into(), cfg)],
                router,
            )
            .with_ebpf_factory(Some(Arc::clone(&factory) as Arc<dyn InboundFactory>)),
        );
        let mut rt = BoxRuntime::new();
        rt.register_component(Arc::clone(&inbounds) as Arc<dyn honk_adapter::Lifecycle>);
        rt.start().await.expect("BoxRuntime starts real handle");

        let active = factory.active.lock().clone().expect("active handle");
        assert!(active.running.load(Ordering::Acquire));

        let locked = Arc::new(tokio::sync::Notify::new());
        let release = Arc::new(tokio::sync::Notify::new());
        let holder = {
            let active = Arc::clone(&active);
            let locked = Arc::clone(&locked);
            let release = Arc::clone(&release);
            tokio::spawn(async move {
                let _guard = active.slot.lock().await;
                locked.notify_one();
                release.notified().await;
            })
        };
        locked.notified().await;

        let err = factory
            .drain_with_timeout(false, std::time::Duration::from_millis(100))
            .await
            .expect_err("drain_with_timeout must expire while slot lock is held");
        assert!(err.to_string().contains("deadline"), "{err:#}");
        assert!(active.drain_timed_out.load(Ordering::Acquire));
        assert!(!active.running.load(Ordering::Acquire));
        let attempts_after_timeout = active.drain_attempts.load(Ordering::Acquire);
        assert!(
            attempts_after_timeout <= 1,
            "expected at most 1 drain attempt, got {attempts_after_timeout}"
        );

        let close_outcome = tokio::time::timeout(std::time::Duration::from_millis(250), rt.close())
            .await
            .expect("rt.close() must not block after drain timeout");
        close_outcome.expect("rt.close() succeeds without re-drain");
        assert_eq!(
            active.drain_attempts.load(Ordering::Acquire),
            attempts_after_timeout,
            "finalize_shutdown must not attempt a second drain after timeout"
        );

        release.notify_one();
        holder.await.unwrap();
        // Allow the background drain task to complete (if it entered before timeout),
        // then finalize idempotently so no ControlPlane task leaks.
        if attempts_after_timeout == 1 {
            tokio::time::timeout(std::time::Duration::from_secs(5), async {
                while !active.drained.load(Ordering::Acquire) {
                    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                }
            })
            .await
            .expect("background drain task completes once slot lock releases");
        }
        factory
            .finalize_shutdown()
            .await
            .expect("post-release finalize_shutdown succeeds");
    }
}
