//! Lets the packets of a TUN flow that the router sends to a `bridge` outbound leave by
//! themselves.

use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use honk_adapter::{BridgeGrant, BridgeVia, StreamClose};
use honk_transport::util::{bypass_mark, egress_mtu, egress_source, is_host_address};
use honk_tun::L4Kind;
use honk_tun::bridge::{
    Bridge, BridgeOptions, BridgedFlow, FlowMeter, PER_OUTBOUND, Router, SourceLookup,
};
use parking_lot::Mutex;
use tokio::sync::SetOnce;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tracing::{info, warn};

use crate::{InboundMeta, InboundRouter};

const RETRY_INTERVAL: Duration = Duration::from_secs(60);

type Open = fn(&BridgeOptions) -> io::Result<Bridge>;

/// The bridges of one TUN, each opened for its first flow.
pub(super) struct BridgeSlot {
    open: Open,
    bridges: tokio::sync::Mutex<HashMap<BridgeOptions, Arc<Bridge>>>,
    retry_at: Mutex<HashMap<BridgeOptions, Instant>>,
    /// What the router granted last.
    vias: Mutex<Option<Arc<[BridgeVia]>>>,
    /// The name of the TUN, which only a bridge of its own kind needs to know.
    device: SetOnce<Option<String>>,
}

impl BridgeSlot {
    /// `None` where the system has no way to pass packets on.
    pub fn for_system() -> Option<Self> {
        let slot = honk_tun::bridge::SUPPORTED.then(|| Self::new(Bridge::open))?;
        if !PER_OUTBOUND {
            slot.set_device("");
        }
        Some(slot)
    }

    pub fn new(open: Open) -> Self {
        BridgeSlot {
            open,
            bridges: Default::default(),
            retry_at: Default::default(),
            vias: Default::default(),
            device: SetOnce::new(),
        }
    }

    /// Flows wait for this. A name that is empty is not known.
    pub fn set_device(&self, name: &str) {
        let _ = self.device.set((!name.is_empty()).then(|| name.to_owned()));
    }

    /// Whether a flow may be asked about at all, now that the router has `vias`. Bridges that a
    /// reload has left without an outbound are closed.
    pub fn follow(self: &Arc<Self>, vias: Option<Arc<[BridgeVia]>>) -> bool {
        let usable = vias.is_some() && (PER_OUTBOUND || !self.rests(&BridgeOptions::default()));
        let mut known = self.vias.lock();
        if known.as_ref().map(Arc::as_ptr) != vias.as_ref().map(Arc::as_ptr) {
            *known = vias;
            let slot = Arc::clone(self);
            tokio::spawn(async move { slot.close_unused().await });
        }
        usable
    }

    async fn close_unused(&self) {
        let device = self.device.wait().await;
        let mut bridges = self.bridges.lock().await;
        self.close_unused_of(&mut bridges, device).await;
    }

    /// Comes before a bridge is opened, which may take over the name of an old one.
    async fn close_unused_of(
        &self,
        bridges: &mut HashMap<BridgeOptions, Arc<Bridge>>,
        device: &Option<String>,
    ) {
        let vias = self.vias.lock().clone();
        let vias = vias.as_deref().unwrap_or_default();
        let wanted: Vec<_> = vias.iter().map(|via| options(via, device)).collect();
        self.retry_at.lock().retain(|key, _| wanted.contains(key));
        let unused: Vec<_> = bridges
            .extract_if(|key, _| !wanted.contains(key))
            .map(|(_, bridge)| bridge)
            .collect();
        if !unused.is_empty() {
            let close = move || unused.iter().for_each(|bridge| bridge.close());
            let _ = tokio::task::spawn_blocking(close).await;
        }
    }

    /// `true` for a while after a bridge failed to open; its flows connect directly then.
    fn rests(&self, options: &BridgeOptions) -> bool {
        let retry_at = self.retry_at.lock();
        retry_at.get(options).is_some_and(|at| Instant::now() < *at)
    }

    async fn get(&self, options: &BridgeOptions) -> Option<Arc<Bridge>> {
        let mut bridges = self.bridges.lock().await;
        if let Some(bridge) = bridges.get(options) {
            let ended = |router: &dyn Router| router.source(false).is_none();
            if !bridge.router().is_some_and(ended) {
                return Some(Arc::clone(bridge));
            }
            bridges.remove(options);
        }
        if self.rests(options) {
            return None;
        }
        self.close_unused_of(&mut bridges, &options.client).await;
        let (open, wanted) = (self.open, options.clone());
        let opened = tokio::task::spawn_blocking(move || open(&wanted)).await;
        match opened.map_err(io::Error::other).flatten() {
            Ok(opened) => {
                info!("bridge outbounds pass the packets of TUN flows on");
                self.retry_at.lock().remove(options);
                let opened = Arc::new(opened);
                bridges.insert(options.clone(), Arc::clone(&opened));
                Some(opened)
            }
            Err(error) => {
                let retry_at = Instant::now() + RETRY_INTERVAL;
                let failed = self.retry_at.lock().insert(options.clone(), retry_at);
                if failed.is_none() {
                    let interface = options.interface.as_deref().unwrap_or("default");
                    warn!(%error, interface, "no packet bridge; bridge outbounds connect directly");
                }
                None
            }
        }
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
        // What the host sends to itself never reaches a network.
        if is_host_address(dst.ip()) || PER_OUTBOUND && !is_routable(dst.ip()) {
            return None;
        }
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
        let options = options(&grant.via, self.device.wait().await);
        let bridge = self.get(&options).await?;
        let interface = grant.via.interface.take();
        let (source, mtu, lookup): (IpAddr, _, SourceLookup) = match bridge.router() {
            Some(router) => {
                let v6 = dst.is_ipv6();
                let source = router.source(v6)?;
                (source, router.mtu(v6), Box::new(move || Some(source)))
            }
            None => {
                let lookup = move || egress_source(dst.ip(), interface.as_deref()).ok();
                let source = lookup()?;
                (source, egress_mtu(source), Box::new(lookup))
            }
        };
        Some(BridgedFlow {
            bridge,
            source,
            mtu,
            lookup,
            meter: Arc::new(GrantMeter::new(grant)),
            udp_timeout,
        })
    }
}

fn options(via: &BridgeVia, device: &Option<String>) -> BridgeOptions {
    if !PER_OUTBOUND {
        return BridgeOptions::default();
    }
    BridgeOptions {
        interface: via.interface.clone(),
        name: via.name.clone(),
        table: via.table,
        rule_priority: via.rule_priority,
        client: device.clone(),
        mark: bypass_mark(),
    }
}

/// Whether a router passes on what is sent to `ip`.
fn is_routable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => !ip.is_link_local() && !ip.is_multicast() && !ip.is_broadcast(),
        IpAddr::V6(ip) => !ip.is_unicast_link_local() && !ip.is_multicast(),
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
                via: BridgeVia::default(),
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

    fn opened(_: &BridgeOptions) -> io::Result<Bridge> {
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
        slot.set_device("tun0");
        assert!(flow(&slot, &router, "127.0.0.1:0").await.is_none());
    }

    #[tokio::test]
    async fn a_closed_flow_is_unlisted_at_once() {
        let router = Granting(Arc::default(), Arc::default());
        let grant = |router: &Granting| BridgeGrant {
            via: BridgeVia::default(),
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
        let slot = BridgeSlot::new(|_| Err(io::ErrorKind::PermissionDenied.into()));
        let options = BridgeOptions::default();
        assert!(!slot.rests(&options));
        assert!(slot.get(&options).await.is_none());
        assert!(slot.rests(&options));
        tokio::time::advance(RETRY_INTERVAL).await;
        assert!(!slot.rests(&options));
        let slot = BridgeSlot::new(opened);
        let bridge = slot.get(&options).await.unwrap();
        assert!(Arc::ptr_eq(&bridge, &slot.get(&options).await.unwrap()));
    }

    #[tokio::test]
    async fn a_reload_closes_the_bridges_it_leaves_without_an_outbound() {
        let slot = Arc::new(BridgeSlot::new(opened));
        slot.set_device("tun0");
        let device = Some("tun0".to_owned());
        let lan = BridgeVia {
            interface: Some("eth7".into()),
            ..BridgeVia::default()
        };
        let options = options(&lan, &device);
        let first = slot.get(&options).await.unwrap();
        let open = async || slot.bridges.lock().await.len();
        assert!(slot.follow(Some([lan].into())));
        slot.close_unused().await;
        assert_eq!(open().await, 1);

        assert!(!slot.follow(None));
        slot.close_unused().await;
        assert_eq!(open().await, 0);
        assert!(!Arc::ptr_eq(&first, &slot.get(&options).await.unwrap()));
    }
}
