//! Routed and marked transport adapter for `honk-core`'s Tailscale supervisor.

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use honk_config::Config;
use honk_group::group::ScoreOutcome;
use honk_provider::download_route::{Route, SharedOutbounds};
use honk_tailscale::transport::{AsyncReadWrite, TailscaleTransport};
use parking_lot::Mutex;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

struct DetourStream {
    inner: Mutex<Box<dyn honk_outbound::proxy::AsyncReadWrite>>,
    _guard: Option<honk_outbound::runtime::EphemeralRuntimeGuard>,
}

impl AsyncRead for DetourStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut **self.get_mut().inner.get_mut()).poll_read(cx, buf)
    }
}

impl AsyncWrite for DetourStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut **self.get_mut().inner.get_mut()).poll_write(cx, buf)
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut **self.get_mut().inner.get_mut()).poll_flush(cx)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut **self.get_mut().inner.get_mut()).poll_shutdown(cx)
    }
}

/// `honk-core` transport for TS2021, DERP, STUN, and WireGuard sockets applying `bypass_mark()`
/// or chaining TCP control/DERP dials through a configured `detour`.
#[derive(Clone)]
pub struct CoreTailscaleTransport {
    detour: Option<String>,
    outbounds: Option<SharedOutbounds>,
}

impl std::fmt::Debug for CoreTailscaleTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CoreTailscaleTransport")
            .field("detour", &self.detour)
            .field("has_outbounds", &self.outbounds.is_some())
            .finish()
    }
}

impl CoreTailscaleTransport {
    /// Create a direct transport wired to `honk_transport::util` bypass marking.
    pub fn new(detour: Option<String>) -> Self {
        Self {
            detour,
            outbounds: None,
        }
    }

    /// Create a transport capable of dialing control/DERP TCP connections over `detour`.
    pub(crate) fn with_outbounds(detour: Option<String>, outbounds: SharedOutbounds) -> Self {
        Self {
            detour,
            outbounds: Some(outbounds),
        }
    }

    /// Configured optional detour target.
    pub fn detour(&self) -> Option<&str> {
        self.detour.as_deref()
    }

    fn active_detour(&self) -> Option<&str> {
        self.detour
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != Config::BUILTIN_DIRECT_NODE)
    }
}

#[async_trait::async_trait]
impl TailscaleTransport for CoreTailscaleTransport {
    async fn connect_tcp(
        &self,
        addr: SocketAddr,
        timeout: Duration,
    ) -> io::Result<Box<dyn AsyncReadWrite>> {
        if let Some(detour) = self.active_detour() {
            let outbounds = self.outbounds.as_ref().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotConnected,
                    format!("tailscale detour '{detour}' configured without outbound registry"),
                )
            })?;
            return dial_routed(
                outbounds,
                Some(detour),
                &|_| true,
                "tailscale.detour",
                "tailscale transport",
                addr,
                timeout,
            )
            .await;
        }

        let mark = honk_transport::util::bypass_mark();
        let stream = honk_transport::util::connect_marked_addr(addr, Some(mark), timeout).await?;
        let _ = stream.set_nodelay(true);
        Ok(Box::new(stream))
    }

    async fn resolve(&self, host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
        let ips = honk_transport::bootstrap::resolve(host).await?;
        Ok(ips
            .into_iter()
            .map(|ip| SocketAddr::new(ip, port))
            .collect())
    }

    async fn bind_udp(&self, ipv6: bool) -> io::Result<Arc<tokio::net::UdpSocket>> {
        if let Some(detour) = self.active_detour() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("direct UDP disabled while tailscale detour '{detour}' is configured"),
            ));
        }
        let ip = match honk_transport::util::off_tun_source(!ipv6)? {
            Some(source) => source,
            None if ipv6 => Ipv6Addr::UNSPECIFIED.into(),
            None => Ipv4Addr::UNSPECIFIED.into(),
        };
        let bind_addr = SocketAddr::new(ip, 0);
        Ok(Arc::new(
            honk_transport::util::udp_marked_bind(bind_addr).await?,
        ))
    }

    fn udp_source(&self, ipv6: bool) -> Option<IpAddr> {
        if self.active_detour().is_some() {
            return None;
        }
        honk_transport::util::off_tun_source(!ipv6).ok().flatten()
    }
}

/// Dial `addr` through `detour`, or through the routing rules when `detour` is `None`.
/// `refuse_tailscale` names Tailscale nodes this dial must not ride: a control/DERP detour cannot
/// depend on any tailnet, and inbound forwarding must not loop back into its own instance.
pub(super) async fn dial_routed(
    outbounds: &SharedOutbounds,
    detour: Option<&str>,
    refuse_tailscale: &(dyn Fn(&str) -> bool + Sync),
    setting: &str,
    purpose: &str,
    addr: SocketAddr,
    timeout: Duration,
) -> io::Result<Box<dyn AsyncReadWrite>> {
    let host = addr.ip().to_string();
    let port = addr.port();
    let decision = outbounds
        .outbounds()
        .decide(detour, setting, purpose, (&host, port), None, None)
        .await
        .map_err(|err| io::Error::other(err.to_string()))?;
    let (proxy, feedback) = match decision.route {
        Route::Block => {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{purpose} to {addr} resolved to block"),
            ));
        }
        Route::Direct { feedback } => (None, feedback),
        Route::Proxy { proxy, feedback } => (Some(proxy), feedback),
    };
    if let Some(node) = proxy.as_ref().map(|proxy| &proxy.target.node)
        && matches!(node.protocol(), honk_config::types::NodeProtocol::Tailscale)
        && refuse_tailscale(&node.name)
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "{purpose} to {addr} would loop through tailscale '{}'",
                node.name
            ),
        ));
    }
    let business = honk_provider::download_route::admit(
        feedback.as_ref(),
        &mut None,
        decision.group.as_deref(),
        purpose,
    )
    .map_err(|failed| match failed {
        honk_provider::download_route::Failed::Route(err) => io::Error::other(format!("{err:#}")),
        honk_provider::download_route::Failed::Stage(stage, _) => io::Error::other(stage),
    })?;
    let Some(proxy) = proxy else {
        let mark = honk_transport::util::bypass_mark();
        let stream = honk_transport::util::connect_marked_addr(addr, Some(mark), timeout).await;
        if let Some(business) = business {
            business.finish(match &stream {
                Ok(_) => ScoreOutcome::Success,
                Err(err) if err.kind() == io::ErrorKind::TimedOut => ScoreOutcome::Timeout,
                Err(_) => ScoreOutcome::Other,
            });
        }
        let stream = stream?;
        let _ = stream.set_nodelay(true);
        return Ok(Box::new(stream));
    };
    let tunnel = proxy
        .tunnel(&outbounds.proxy_registry, (&host, port))
        .map_err(|err| io::Error::other(err.to_string()));
    let tunnel = match tunnel {
        Ok(tunnel) => tunnel,
        Err(err) => {
            if let Some(business) = business {
                business.finish(ScoreOutcome::Other);
            }
            return Err(err);
        }
    };
    let stamp = proxy.admit_route_health();
    let dialed = match tokio::time::timeout(timeout, tunnel.dial_with_guard()).await {
        Err(_) => Err(None),
        Ok(result) => result.map_err(Some),
    };
    let report: Result<(), &(dyn std::error::Error + 'static)> = match &dialed {
        Ok(_) => Ok(()),
        Err(Some(err)) => Err(err.as_ref()),
        Err(None) => Err(&DialTimedOut),
    };
    if let Some(business) = business {
        let outcome = match &dialed {
            Ok(_) => ScoreOutcome::Success,
            Err(None) => ScoreOutcome::Timeout,
            Err(Some(err)) => ScoreOutcome::from_error(err),
        };
        business.finish(match report {
            Err(_) if stamp.is_none() && proxy.target.uses_route_evidence() => {
                ScoreOutcome::Rejected
            }
            Err(cause) if proxy.target.uses_route_evidence() => {
                proxy.target.score_failure(outcome, cause)
            }
            _ => outcome,
        });
    }
    proxy.report_route_outcome(stamp, report);
    match dialed {
        Ok((stream, guard)) => Ok(Box::new(DetourStream {
            inner: Mutex::new(stream),
            _guard: guard,
        })),
        Err(None) => Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("{purpose} dial timed out"),
        )),
        Err(Some(err)) => Err(io::Error::other(err.to_string())),
    }
}

#[derive(Debug, thiserror::Error)]
#[error("dial timed out")]
struct DialTimedOut;
