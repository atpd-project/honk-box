//! Pure types, direct HTTP/TLS download transport, and the routed-download
//! seam (`DownloadRouter` / `DownloadSession`).
//!
//! The concrete outbound/Score dialing implementation lives in
//! `honk_core::download_route`, which implements [`DownloadRouter`] for
//! `SharedOutbounds`.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use honk_adapter::AsyncReadWrite;
use honk_transport::http_client::{self, Deadline, Reply};
use tokio::time::{Instant, timeout_at};

/// The chosen outbound has no node that can carry the download, for example
/// a group whose members a subscription has not delivered yet.
#[derive(Debug, thiserror::Error)]
#[error("outbound '{outbound}' has no available node")]
pub struct NoUsableNode {
    pub outbound: String,
}

/// A download's `download_detour` setting.
pub enum Detour<'a> {
    /// Straight to the host, outside the routing rules.
    Direct,
    /// The routing rules decide.
    Routing,
    /// Always through the named node or group.
    Group(&'a str),
}

impl<'a> Detour<'a> {
    /// `direct`, `routing` or empty for the rules, and any other name forces that outbound.
    pub fn parse(setting: &'a str) -> Self {
        match setting {
            "direct" => Self::Direct,
            "" | "routing" => Self::Routing,
            group => Self::Group(group),
        }
    }
}

pub fn parse_host_ip(host: &str) -> Option<IpAddr> {
    host.parse()
        .ok()
        .or_else(|| host.strip_prefix('[')?.strip_suffix(']')?.parse().ok())
}

/// One GET a download makes.
pub struct Request<'a> {
    pub url: &'a url::Url,
    pub headers: &'a http::HeaderMap,
    /// Which answers' bodies are read, as in [`http_client::read`].
    pub wants_body: fn(http::StatusCode, &http::HeaderMap) -> bool,
    pub deadline: Deadline,
    pub max_bytes: usize,
    /// The only resolver a direct host name is resolved with; `None` uses the
    /// process bootstrap resolver and its system fallback.
    pub bootstrap: Option<&'a str>,
}

/// The stage of a download the server answered with `status`: a 404 is told
/// apart because it is what a removed file or an expired link gives.
pub fn status_stage(status: http::StatusCode) -> &'static str {
    match status {
        http::StatusCode::NOT_FOUND => "http_not_found",
        _ => "http_status_rejected",
    }
}

/// The outbound a download went through: the node that carried it, and the
/// group that chose the node when one did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Via {
    pub node: String,
    pub group: Option<String>,
}

impl std::fmt::Display for Via {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "node '{}'", self.node)?;
        match &self.group {
            Some(group) => write!(f, " of group '{group}'"),
            None => Ok(()),
        }
    }
}

/// Why a routed download failed.
pub enum Failed {
    /// The detour names no outbound, or the chosen one has no usable node.
    Route(anyhow::Error),
    /// The stage that failed, and the outbound it went through; `None` before
    /// a node was chosen and for direct downloads.
    Stage(&'static str, Option<Via>),
}

impl From<&'static str> for Failed {
    fn from(stage: &'static str) -> Self {
        Self::Stage(stage, None)
    }
}

/// Stateful per-redirect-chain routed download session.
///
/// Later hops of a redirect chain reuse the same session so implementations
/// can continue Score business admission across redirects instead of charging
/// each hop as a new start.
#[async_trait::async_trait]
pub trait DownloadSession: Send {
    async fn fetch(
        &mut self,
        detour: Detour<'_>,
        setting: &str,
        purpose: &str,
        request: &Request<'_>,
    ) -> Result<(Reply, Option<String>, Option<Via>), Failed>;
}

/// Factory for routed control-plane download sessions, implemented in
/// `honk-core` over live routing/group/runtime handles.
pub trait DownloadRouter: Send + Sync {
    fn begin_session(&self) -> Box<dyn DownloadSession>;
}

/// Shared handle to a [`DownloadRouter`].
pub type SharedDownloadRouter = Arc<dyn DownloadRouter>;

/// Makes `request` straight to its host over the bypass mark, on the first
/// resolved address that accepts the connection.
pub async fn fetch_direct(request: &Request<'_>) -> Result<Reply, &'static str> {
    let by = request.deadline.headers;
    let host = request
        .url
        .host_str()
        .ok_or("invalid_source")?
        .trim_matches(['[', ']']);
    let port = request
        .url
        .port_or_known_default()
        .ok_or("invalid_source")?;
    let addresses = match host.parse::<IpAddr>() {
        Ok(ip) => vec![ip],
        Err(_) => {
            let resolved = match request.bootstrap {
                Some(bootstrap) => {
                    let resolver = honk_transport::bootstrap::BootstrapResolver::parse(bootstrap)
                        .ok_or("bootstrap_unavailable")?;
                    timeout_at(by, resolver.query(host)).await
                }
                None => timeout_at(by, honk_transport::bootstrap::resolve(host)).await,
            };
            resolved
                .map_err(|_| "download_timeout")?
                .map_err(|_| "resolution_failed")?
        }
    };
    let addresses: Vec<_> = addresses
        .into_iter()
        .map(|ip| SocketAddr::new(ip, port))
        .collect();
    let stream = connect_direct(&addresses, by).await?;
    get(Box::new(stream), request)
        .await
        .map_err(|error| error.stage)
}

/// A connection to the first of `addresses` that accepts, racing them like a
/// proxy server's, so a blackholed address does not use up the deadline.
async fn connect_direct(
    addresses: &[SocketAddr],
    by: Instant,
) -> Result<tokio::net::TcpStream, &'static str> {
    timeout_at(
        by,
        honk_transport::util::connect_marked_resolved(
            addresses,
            Some(honk_transport::util::bypass_mark()),
            by.saturating_duration_since(Instant::now()),
        ),
    )
    .await
    .map_err(|_| "download_timeout")?
    .map_err(|error| match error.kind() {
        std::io::ErrorKind::TimedOut => "download_timeout",
        _ => "connection_failed",
    })
}

pub async fn get(
    stream: Box<dyn AsyncReadWrite>,
    request: &Request<'_>,
) -> Result<Reply, http_client::Error> {
    // Built once, and only for https: plain http must not load the CA store.
    static TLS: std::sync::OnceLock<http_client::Client> = std::sync::OnceLock::new();
    let plain;
    let client = if request.url.scheme() == "https" {
        match TLS.get() {
            Some(client) => client,
            None => {
                let client = http_client::Client::new()
                    .map_err(|error| http_client::Error::caused("tls_failed", error))?;
                TLS.get_or_init(|| client)
            }
        }
    } else {
        plain = http_client::Client::plain();
        &plain
    };
    let prepared = client
        .prepare_over(
            stream,
            request.url,
            request.headers,
            request.deadline.headers,
        )
        .await?;
    let response = timeout_at(request.deadline.headers, http_client::send(prepared))
        .await
        .map_err(|_| "download_timeout")??;
    http_client::read(
        response,
        request.wants_body,
        request.deadline,
        request.max_bytes,
    )
    .await
}

#[cfg(test)]
mod tests {
    use std::net::{Ipv4Addr, SocketAddr};
    use std::time::Duration;

    use tokio::net::TcpListener;
    use tokio::time::Instant;

    /// A listener whose accept queue is full, so further connects hang.
    fn blackhole() -> (socket2::Socket, Vec<std::net::TcpStream>) {
        let listener =
            socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None).unwrap();
        listener
            .bind(&SocketAddr::from((Ipv4Addr::LOCALHOST, 0)).into())
            .unwrap();
        listener.listen(0).unwrap();
        let address = listener.local_addr().unwrap().as_socket().unwrap();
        let fillers = (0..4)
            .map(|_| {
                let socket =
                    socket2::Socket::new(socket2::Domain::IPV4, socket2::Type::STREAM, None)
                        .unwrap();
                socket.set_nonblocking(true).unwrap();
                let _ = socket.connect(&address.into());
                socket.into()
            })
            .collect();
        (listener, fillers)
    }

    #[tokio::test]
    async fn a_blackholed_first_address_does_not_use_up_the_deadline() {
        let (blackhole, _fillers) = blackhole();
        let first = blackhole.local_addr().unwrap().as_socket().unwrap();
        let healthy = TcpListener::bind((Ipv4Addr::new(127, 0, 0, 2), first.port()))
            .await
            .unwrap();
        let second = healthy.local_addr().unwrap();

        let stream =
            super::connect_direct(&[first, second], Instant::now() + Duration::from_secs(5))
                .await
                .unwrap();
        assert_eq!(stream.peer_addr().unwrap(), second);
    }
}
