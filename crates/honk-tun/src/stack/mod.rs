mod driver;
mod own_wake;
mod pool;
mod queues;
mod replies;
mod reply_packet;
mod stats;
mod udp;

use std::future::Future;
use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use crate::compat::{BoxStream, FlowKey, IcmpAnswer, Network, Tasks, UdpReply};
use futures_util::future::BoxFuture;
use honk_netstack::wire::L4Kind;
use tokio_util::sync::CancellationToken;

use crate::bridge::BridgedFlow;
use crate::device::Device;
use crate::dns::{DnsHijack, DnsMatcher};

pub use honk_netstack::Congestion;
pub use stats::{StackStats, StatsSnapshot};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Accept,
    Reject,
    Drop,
}

pub trait FlowSink: Send + Sync + 'static {
    fn judge(&self, _flow: &FlowKey, _first: &[u8]) -> Verdict {
        Verdict::Accept
    }

    fn tcp(&self, flow: FlowKey, stream: BoxStream);

    /// Called only inside [`udp_round`](Self::udp_round).
    fn udp(&self, flow: FlowKey, payload: &[u8], reply: &Arc<dyn UdpReply>);

    /// An echo request, not called when ICMP forwarding is disabled. `true` means the sink
    /// calls `answer` once the destination has replied; otherwise the stack replies as if
    /// the destination had.
    fn icmp(&self, _dst: IpAddr, _message: &[u8], _answer: IcmpAnswer) -> bool {
        false
    }

    /// Whether [`bridge`](Self::bridge) may now take a flow.
    fn may_bridge(&self) -> bool {
        false
    }

    /// Decides whether the packets of a new flow leave the host by themselves. An echo flow has
    /// its identifier as the port of `src`, and `first` is a datagram's payload. `None`, now or
    /// later, leaves the flow to the stack.
    fn bridge(
        &self,
        _kind: L4Kind,
        _src: SocketAddr,
        _dst: SocketAddr,
        _first: &[u8],
    ) -> Option<BoxFuture<'static, Option<BridgedFlow>>> {
        None
    }

    /// One receive round, so the sink can send that round's datagrams together.
    fn udp_round(&self, round: &mut dyn FnMut()) {
        round();
    }
}

pub struct DnsConfig {
    pub matcher: DnsMatcher,
    pub handler: Arc<dyn DnsHijack>,
}

#[derive(Clone)]
pub struct StackOptions {
    pub mtu: usize,
    pub max_tcp_flows: usize,
    pub broadcast: Option<IpAddr>,
    pub udp_timeout: Duration,
    pub disable_icmp_forwarding: bool,
    /// Maximum concurrent in-flight ICMP echo forwards before falling back to local reply
    /// (prevents unbounded ICMP socket/task leaks, cf. reF1nd/sing-tun `87b44c01`).
    pub max_icmp_inflight: usize,
    pub congestion: Congestion,
    pub dns: Option<Arc<DnsConfig>>,
    pub stats: Arc<StackStats>,
    /// Where the stack and the DNS answers it starts run.
    pub tasks: Tasks,
}

impl StackOptions {
    pub fn new(tasks: Tasks) -> Self {
        let stack = honk_netstack::StackConfig::default();
        StackOptions {
            mtu: 1500,
            max_tcp_flows: stack.max_connections,
            broadcast: None,
            udp_timeout: crate::options::UDP_TIMEOUT,
            disable_icmp_forwarding: false,
            max_icmp_inflight: 64,
            congestion: Congestion::Cubic,
            dns: None,
            stats: Arc::default(),
            tasks,
        }
    }
}

pub trait IpStack: Send + 'static {
    fn run<D: Device>(
        self,
        dev: D,
        sink: Arc<dyn FlowSink>,
        stop: CancellationToken,
    ) -> impl Future<Output = io::Result<()>> + Send;
}

pub struct NetStack {
    options: StackOptions,
}

impl NetStack {
    pub fn new(options: StackOptions) -> Self {
        NetStack { options }
    }

    pub(crate) fn prepare<D: Device>(
        self,
        dev: D,
        sink: Arc<dyn FlowSink>,
        stop: CancellationToken,
    ) -> io::Result<(
        impl Future<Output = io::Result<()>> + Send,
        impl Future<Output = io::Result<()>> + Send,
    )> {
        let mut queues = driver::prepare(dev)?;
        let ready: Vec<_> = queues.iter_mut().map(driver::Prepared::ready).collect();
        Ok((
            driver::run_prepared(self.options, queues, sink, stop),
            async move {
                for queue in ready {
                    queue.await.map_err(io::Error::other)?;
                }
                Ok(())
            },
        ))
    }
}

impl IpStack for NetStack {
    fn run<D: Device>(
        self,
        dev: D,
        sink: Arc<dyn FlowSink>,
        stop: CancellationToken,
    ) -> impl Future<Output = io::Result<()>> + Send {
        driver::run(self.options, dev, sink, stop)
    }
}

pub(crate) fn flow_key(network: Network, src: SocketAddr, dst: SocketAddr) -> FlowKey {
    FlowKey { network, src, dst }
}
