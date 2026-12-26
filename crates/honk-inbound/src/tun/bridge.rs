//! Lets the packets of a TUN flow that the router sends to a `bridge` outbound leave by
//! themselves.

use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use honk_adapter::{BridgeGrant, StreamClose};
use honk_transport::util::{egress_mtu, egress_source};
use honk_tun::L4Kind;
use honk_tun::bridge::{Bridge, BridgedFlow, FlowMeter};
use parking_lot::Mutex;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tracing::{info, warn};

use crate::{InboundMeta, InboundRouter};

const RETRY_INTERVAL: Duration = Duration::from_secs(60);

/// The bridge of one TUN, opened for its first flow.
pub(super) struct BridgeSlot {
    open: fn() -> io::Result<Bridge>,
    bridge: tokio::sync::Mutex<Option<Arc<Bridge>>>,
    retry_at: Mutex<Option<Instant>>,
}

impl BridgeSlot {
    /// `None` where the system has no way to pass packets on.
    pub fn for_system() -> Option<Self> {
        honk_tun::bridge::SUPPORTED.then(|| Self::new(Bridge::open))
    }

    pub fn new(open: fn() -> io::Result<Bridge>) -> Self {
        BridgeSlot {
            open,
            bridge: tokio::sync::Mutex::default(),
            retry_at: Mutex::default(),
        }
    }

    /// `false` for a while after the bridge failed to open; its flows connect directly then.
    pub fn usable(&self) -> bool {
        self.retry_at.lock().is_none_or(|at| Instant::now() >= at)
    }

    async fn get(&self) -> Option<Arc<Bridge>> {
        let mut bridge = self.bridge.lock().await;
        if bridge.is_none() && self.usable() {
            let opened = tokio::task::spawn_blocking(self.open).await;
            match opened.map_err(io::Error::other).flatten() {
                Ok(opened) => {
                    info!("bridge outbounds pass the packets of TUN flows on");
                    *bridge = Some(Arc::new(opened));
                }
                Err(error) => {
                    if self.retry_at.lock().is_none() {
                        warn!(%error, "no packet bridge; bridge outbounds connect directly");
                    }
                    *self.retry_at.lock() = Some(Instant::now() + RETRY_INTERVAL);
                }
            }
        }
        bridge.clone()
    }

    /// Asks the router about a new flow. An echo flow has its identifier as the port of `src`.
    pub async fn flow(
        &self,
        router: &dyn InboundRouter,
        inbound_name: String,
        (kind, src, dst): (L4Kind, SocketAddr, SocketAddr),
        first: &[u8],
        udp_timeout: Duration,
    ) -> Option<BridgedFlow> {
        let (network, port) = match kind {
            L4Kind::Tcp => ("tcp", src.port()),
            L4Kind::Udp => ("udp", src.port()),
            L4Kind::Icmp => ("icmp", 0),
        };
        let meta = InboundMeta {
            inbound_name,
            inbound_type: "tun",
            protocol: "tun",
            auth_user: None,
            src_addr: SocketAddr::new(src.ip(), port),
        };
        let mut grant = router.bridge_flow(&meta, network, dst, first).await?;
        let interface = grant.interface.take();
        let lookup = move || egress_source(dst.ip(), interface.as_deref()).ok();
        // What the host sends to itself never reaches a network.
        let source: IpAddr = lookup().filter(|source| *source != dst.ip())?;
        Some(BridgedFlow {
            bridge: self.get().await?,
            source,
            mtu: egress_mtu(source),
            lookup: Box::new(lookup),
            meter: Arc::new(GrantMeter::new(grant)),
            udp_timeout,
        })
    }
}

struct GrantMeter {
    upload: Arc<AtomicU64>,
    download: Arc<AtomicU64>,
    close: Arc<StreamClose>,
    /// Lists the flow until it is closed or this is dropped.
    listed: JoinHandle<()>,
}

impl GrantMeter {
    fn new(grant: BridgeGrant) -> Self {
        let BridgeGrant {
            upload,
            download,
            close,
            guard,
            ..
        } = grant;
        let closing = Arc::clone(&close);
        GrantMeter {
            upload,
            download,
            close,
            listed: tokio::spawn(async move {
                closing.closed().await;
                drop(guard);
            }),
        }
    }
}

impl Drop for GrantMeter {
    fn drop(&mut self) {
        self.listed.abort();
    }
}

impl FlowMeter for GrantMeter {
    fn sent(&self, bytes: usize) {
        self.upload.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    fn received(&self, bytes: usize) {
        self.download.fetch_add(bytes as u64, Ordering::Relaxed);
    }

    fn closed(&self) -> bool {
        self.close.check().is_err()
    }
}

#[cfg(test)]
mod tests {
    use std::ops::RangeInclusive;

    use honk_adapter::{AsyncReadWrite, PacketTransport, TargetAddr};
    use honk_tun::bridge::Wire;

    use super::*;

    struct Granting(Arc<StreamClose>, Arc<()>);

    #[async_trait::async_trait]
    impl InboundRouter for Granting {
        async fn open_tcp(
            &self,
            _: &InboundMeta,
            _: &TargetAddr,
        ) -> io::Result<Box<dyn AsyncReadWrite>> {
            Err(io::ErrorKind::Unsupported.into())
        }

        async fn open_udp(
            &self,
            _: &InboundMeta,
            _: &TargetAddr,
        ) -> io::Result<Arc<dyn PacketTransport>> {
            Err(io::ErrorKind::Unsupported.into())
        }

        async fn bridge_flow(
            &self,
            meta: &InboundMeta,
            network: &'static str,
            _: SocketAddr,
            _: &[u8],
        ) -> Option<BridgeGrant> {
            assert_eq!(meta.src_addr.port() == 0, network == "icmp");
            Some(BridgeGrant {
                interface: None,
                upload: Arc::default(),
                download: Arc::default(),
                close: Arc::clone(&self.0),
                guard: Box::new(Arc::clone(&self.1)),
            })
        }
    }

    struct Nowhere;

    impl Wire for Nowhere {
        fn send(&self, _: &[u8], _: usize) {}

        fn reserve(&self, _: L4Kind) -> io::Result<RangeInclusive<u16>> {
            Ok(40_000..=40_009)
        }
    }

    fn opened() -> io::Result<Bridge> {
        Bridge::over(|_| Ok(Box::new(Nowhere) as Box<dyn Wire>))
    }

    async fn flow(slot: &BridgeSlot, router: &Granting, dst: &str) -> Option<BridgedFlow> {
        let src = "10.0.0.2:77".parse().unwrap();
        let ends = (L4Kind::Icmp, src, dst.parse().unwrap());
        slot.flow(router, "tun".into(), ends, &[], Duration::from_secs(1))
            .await
    }

    #[tokio::test]
    async fn a_flow_to_the_host_itself_is_not_bridged() {
        let router = Granting(Arc::default(), Arc::default());
        let slot = BridgeSlot::new(opened);
        assert!(flow(&slot, &router, "127.0.0.1:0").await.is_none());
    }

    #[tokio::test]
    async fn a_closed_flow_is_unlisted_at_once() {
        let router = Granting(Arc::default(), Arc::default());
        let grant = |router: &Granting| BridgeGrant {
            interface: None,
            upload: Arc::default(),
            download: Arc::default(),
            close: Arc::clone(&router.0),
            guard: Box::new(Arc::clone(&router.1)),
        };
        let unlisted = async || {
            while Arc::strong_count(&router.1) > 1 {
                tokio::task::yield_now().await;
            }
        };
        let meter = GrantMeter::new(grant(&router));
        drop(meter);
        unlisted().await;

        let meter = GrantMeter::new(grant(&router));
        assert!(!meter.closed());
        router.0.close();
        assert!(meter.closed());
        unlisted().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_bridge_that_does_not_open_is_tried_again_later() {
        let slot = BridgeSlot::new(|| Err(io::ErrorKind::PermissionDenied.into()));
        assert!(slot.usable());
        assert!(slot.get().await.is_none());
        assert!(!slot.usable());
        tokio::time::advance(RETRY_INTERVAL).await;
        assert!(slot.usable());
        let slot = BridgeSlot::new(opened);
        let bridge = slot.get().await.unwrap();
        assert!(Arc::ptr_eq(&bridge, &slot.get().await.unwrap()));
    }
}
