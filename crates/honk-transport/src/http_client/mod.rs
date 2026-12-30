//! Unified HTTP/1.1 + BoringSSL client for honk's own control-plane and
//! background requests (subscriptions, remote rule-sets, geodata, external UI,
//! ACME, DNS-01, and CLI tools).
//!
//! Every request dials either over a process bypass-marked socket
//! ([`DialPolicy::MarkedDirect`]) or over an explicit caller-supplied routed
//! dialer ([`DialPolicy::ViaOutbound`]). TLS verification is always enabled
//! (fail-closed, hostname/SAN validated) using BoringSSL and the process root
//! store.

use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use boring::ssl::{SslConnector, SslMethod};
use bytes::Bytes;
use honk_adapter::AsyncReadWrite;
use http::header::{
    ACCEPT_ENCODING, AUTHORIZATION, CONNECTION, CONTENT_ENCODING, HOST, LOCATION,
    PROXY_AUTHORIZATION,
};
use http_body_util::BodyExt as _;
use http_body_util::combinators::UnsyncBoxBody;
use hyper::body::{Body as _, Frame, Incoming, SizeHint};
use hyper_util::rt::TokioIo;
use tokio::time::{Instant, timeout_at};

/// Type-erased error used by streaming HTTP request and response bodies.
pub type BoxError = Box<dyn std::error::Error + Send + Sync + 'static>;

/// Type-erased async byte stream (direct TCP, TLS, or proxied tunnel).
pub type Stream = Box<dyn AsyncReadWrite>;

/// Streaming HTTP request body that avoids requiring whole-body buffering.
pub type RequestBody = UnsyncBoxBody<Bytes, BoxError>;

/// An answer whose body owns the connection it arrives on.
pub type Response = http::Response<ResponseBody>;

/// Construct an empty [`RequestBody`].
pub fn empty_body() -> RequestBody {
    UnsyncBoxBody::default()
}

/// Construct a single-chunk [`RequestBody`] from owned bytes.
pub fn full_body(bytes: impl Into<Bytes>) -> RequestBody {
    http_body_util::Full::new(bytes.into())
        .map_err(|err| match err {})
        .boxed_unsync()
}

/// Wrap any streaming [`hyper::body::Body`] (e.g. `StreamBody` or
/// `instant_acme::BodyWrapper<Bytes>`) into a [`RequestBody`].
pub fn boxed_body<B>(body: B) -> RequestBody
where
    B: hyper::body::Body<Data = Bytes> + Send + 'static,
    B::Error: Into<BoxError>,
{
    body.map_err(Into::into).boxed_unsync()
}

/// Dialer hook for [`DialPolicy::ViaOutbound`], allowing higher-level crates
/// (`honk-provider`, `honk-service`, etc.) to plug in proxy/tunnel dialers
/// without reversing crate dependencies onto `honk-transport`.
#[async_trait::async_trait]
pub trait RoutedDialer: Send + Sync {
    async fn dial(&self, host: &str, port: u16, timeout: Duration) -> anyhow::Result<Stream>;
}

/// Explicit dialing policy required on every outbound HTTP request.
#[derive(Clone, Default)]
pub enum DialPolicy {
    /// Dial directly over a process bypass-marked socket
    /// ([`crate::util::connect_outbound`]), honoring environment HTTP(S) proxy
    /// variables when configured.
    #[default]
    MarkedDirect,
    /// Dial through an explicit caller-supplied routed/proxy dialer.
    ViaOutbound(Arc<dyn RoutedDialer>),
}

impl fmt::Debug for DialPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MarkedDirect => f.write_str("DialPolicy::MarkedDirect"),
            Self::ViaOutbound(_) => f.write_str("DialPolicy::ViaOutbound(..)"),
        }
    }
}

/// Per-request timeout and dialing policy for [`HttpTransport::send`].
#[derive(Clone, Debug)]
pub struct RequestOptions {
    pub timeout: Duration,
    pub dial_policy: DialPolicy,
}

/// Internal HTTP transport abstraction shaped around `http::Request` /
/// `http::Response` with streaming request and response bodies, custom
/// headers, explicit timeouts, and explicit [`DialPolicy`].
#[async_trait::async_trait]
pub trait HttpTransport: Send + Sync {
    async fn send(
        &self,
        request: http::Request<RequestBody>,
        options: RequestOptions,
    ) -> anyhow::Result<Response>;
}

/// A download failure, with its stable output stage and original cause.
#[derive(Debug, thiserror::Error)]
#[error("{stage}")]
pub struct Error {
    pub stage: &'static str,
    #[source]
    pub source: Option<anyhow::Error>,
}

impl Error {
    pub fn caused(stage: &'static str, source: impl Into<anyhow::Error>) -> Self {
        Self {
            stage,
            source: Some(source.into()),
        }
    }

    fn timeout() -> Self {
        Self::caused(
            "download_timeout",
            std::io::Error::new(std::io::ErrorKind::TimedOut, "HTTP download timed out"),
        )
    }
}

impl From<&'static str> for Error {
    fn from(stage: &'static str) -> Self {
        Self {
            stage,
            source: None,
        }
    }
}

/// The prepared request inputs after its connection and any TLS are ready.
pub struct Prepared<'a> {
    stream: Stream,
    method: http::Method,
    url: std::borrow::Cow<'a, url::Url>,
    target: http::Uri,
    headers: http::HeaderMap,
}

struct Driver(tokio::task::JoinHandle<()>);

impl Driver {
    /// Ends the connection and waits until its stream is dropped.
    async fn close(mut self) {
        self.0.abort();
        let _ = (&mut self.0).await;
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.0.abort();
    }
}

enum ResponseBodyInner {
    Hyper { body: Incoming, driver: Driver },
    Boxed(UnsyncBoxBody<Bytes, BoxError>),
}

/// Streaming HTTP response body that owns its underlying connection driver.
pub struct ResponseBody {
    inner: ResponseBodyInner,
}

impl ResponseBody {
    /// Construct a [`ResponseBody`] from owned bytes (useful for mock transports).
    pub fn from_bytes(bytes: impl Into<Bytes>) -> Self {
        Self {
            inner: ResponseBodyInner::Boxed(
                http_body_util::Full::new(bytes.into())
                    .map_err(|err| match err {})
                    .boxed_unsync(),
            ),
        }
    }

    /// Construct a [`ResponseBody`] from an arbitrary streaming body.
    pub fn from_body<B>(body: B) -> Self
    where
        B: hyper::body::Body<Data = Bytes> + Send + 'static,
        B::Error: Into<BoxError>,
    {
        Self {
            inner: ResponseBodyInner::Boxed(body.map_err(Into::into).boxed_unsync()),
        }
    }

    /// The next data chunk of the body; `None` at its end.
    pub async fn chunk(&mut self) -> anyhow::Result<Option<Bytes>> {
        match &mut self.inner {
            ResponseBodyInner::Hyper { body, .. } => {
                while let Some(frame) =
                    std::future::poll_fn(|cx| Pin::new(&mut *body).poll_frame(cx)).await
                {
                    if let Ok(data) = frame?.into_data() {
                        return Ok(Some(data));
                    }
                }
                Ok(None)
            }
            ResponseBodyInner::Boxed(body) => {
                while let Some(frame) =
                    std::future::poll_fn(|cx| Pin::new(&mut *body).poll_frame(cx)).await
                {
                    let frame = frame.map_err(anyhow::Error::from_boxed)?;
                    if let Ok(data) = frame.into_data() {
                        return Ok(Some(data));
                    }
                }
                Ok(None)
            }
        }
    }

    /// Close the underlying connection driver and wait until its stream drops.
    pub async fn close(self) {
        if let ResponseBodyInner::Hyper { driver, .. } = self.inner {
            driver.close().await;
        }
    }
}

impl hyper::body::Body for ResponseBody {
    type Data = Bytes;
    type Error = BoxError;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Self::Data>, Self::Error>>> {
        match &mut self.inner {
            ResponseBodyInner::Hyper { body, .. } => Pin::new(body)
                .poll_frame(cx)
                .map(|opt| opt.map(|res| res.map_err(|err| Box::new(err) as BoxError))),
            ResponseBodyInner::Boxed(body) => Pin::new(body).poll_frame(cx),
        }
    }

    fn is_end_stream(&self) -> bool {
        match &self.inner {
            ResponseBodyInner::Hyper { body, .. } => body.is_end_stream(),
            ResponseBodyInner::Boxed(body) => body.is_end_stream(),
        }
    }

    fn size_hint(&self) -> SizeHint {
        match &self.inner {
            ResponseBodyInner::Hyper { body, .. } => body.size_hint(),
            ResponseBodyInner::Boxed(body) => body.size_hint(),
        }
    }
}

/// Unified HTTP/1.1 + BoringSSL client on honk's marked/routed dialer stack.
pub struct Client {
    /// `None` only for [`Client::plain`], which never dials `https`.
    tls: Option<SslConnector>,
}

impl Client {
    /// Build a verifying BoringSSL HTTPS/HTTP client using the process root
    /// store. Fallible so a TLS setup failure fails the request rather than
    /// panicking the task.
    pub fn new() -> anyhow::Result<Self> {
        let mut builder = SslConnector::builder(SslMethod::tls())?;
        builder.set_alpn_protos(b"\x08http/1.1")?;
        // Android and Windows have no CA bundle at BoringSSL's default paths.
        // Replacing the store also honors custom `certificate` roots.
        if cfg!(any(target_os = "android", windows)) || crate::tls::has_configured_roots() {
            builder.set_cert_store(crate::tls::root_store()?);
        }
        Ok(Self {
            tls: Some(builder.build()),
        })
    }

    /// A client for `http` only: no TLS config, so no system CA store.
    pub fn plain() -> Self {
        Self { tls: None }
    }

    /// Build a client with an explicit BoringSSL [`SslConnector`] (for custom
    /// root CAs in tests). Hostname/SAN verification remains enforced on every
    /// handshake.
    pub fn with_tls(connector: SslConnector) -> Self {
        Self {
            tls: Some(connector),
        }
    }

    async fn connect(&self, uri: &http::Uri, timeout: Duration) -> anyhow::Result<Stream> {
        let host = uri
            .host()
            .ok_or_else(|| anyhow::anyhow!("HTTP URL has no host"))?;
        let port = uri
            .port_u16()
            .unwrap_or(if uri.scheme_str() == Some("https") {
                443
            } else {
                80
            });
        let stream = crate::util::connect_outbound(&format!("{host}:{port}"), timeout).await?;
        self.tls(Box::new(stream), uri).await
    }

    async fn tls(&self, stream: Stream, uri: &http::Uri) -> anyhow::Result<Stream> {
        match uri.scheme_str() {
            Some("https") => {
                let host = uri
                    .host()
                    .ok_or_else(|| anyhow::anyhow!("HTTPS URL has no host"))?
                    .trim_matches(['[', ']']);
                let tls = self
                    .tls
                    .as_ref()
                    .ok_or_else(|| anyhow::anyhow!("HTTPS needs a TLS client"))?;
                let mut config = tls.configure()?;
                if let Some(time) = honk_adapter::clock::verify_time() {
                    config.verify_param_mut().set_time(time);
                }
                config.set_use_server_name_indication(host.parse::<std::net::IpAddr>().is_err());
                config.set_verify_hostname(true);
                let connected = tokio_boring::connect(config, host, stream)
                    .await
                    .map_err(|error| anyhow::anyhow!("TLS handshake failed: {error}"))?;
                Ok(Box::new(connected))
            }
            Some("http") => Ok(stream),
            _ => anyhow::bail!("unsupported HTTP URL scheme"),
        }
    }

    /// Execute one direct GET whose headers arrive within `timeout`; the caller
    /// owns redirects and the body's deadline.
    pub async fn get(
        &self,
        url: &url::Url,
        headers: &http::HeaderMap,
        timeout: Duration,
    ) -> anyhow::Result<Response> {
        tokio::time::timeout(timeout, async {
            anyhow::Ok(send(self.prepare(url, headers, timeout).await?).await?)
        })
        .await
        .map_err(|_| Error::timeout())?
    }

    /// Execute one JSON request (`POST`/`PATCH`/`PUT`/`GET`/`DELETE`) over
    /// [`DialPolicy::MarkedDirect`], returning `(status, body)`.
    pub async fn request_json(
        &self,
        method: &str,
        url_str: &str,
        extra_headers: &[(&str, &str)],
        body: &[u8],
        timeout: Duration,
    ) -> anyhow::Result<(u16, Vec<u8>)> {
        let url =
            url::Url::parse(url_str).map_err(|_| anyhow::anyhow!("invalid HTTP request URL"))?;
        let mut req = http::Request::builder()
            .method(http::Method::from_bytes(method.as_bytes())?)
            .uri(url.as_str());
        for &(k, v) in extra_headers {
            req = req.header(
                http::header::HeaderName::from_bytes(k.as_bytes())?,
                http::header::HeaderValue::from_str(v)?,
            );
        }
        let request = req.body(full_body(body.to_vec()))?;
        let deadline = Instant::now() + timeout;
        let response = HttpTransport::send(
            self,
            request,
            RequestOptions {
                timeout,
                dial_policy: DialPolicy::MarkedDirect,
            },
        )
        .await?;
        let reply = read(response, |_, _| true, Deadline::from(deadline), 1024 * 1024).await?;
        Ok((reply.status.as_u16(), reply.body.to_vec()))
    }

    /// Prepare a direct GET, including environment proxy CONNECT and TLS.
    pub async fn prepare(
        &self,
        url: &url::Url,
        headers: &http::HeaderMap,
        timeout: Duration,
    ) -> anyhow::Result<Prepared<'static>> {
        self.prepare_with_method(http::Method::GET, url, headers, timeout)
            .await
    }

    async fn prepare_with_method(
        &self,
        method: http::Method,
        url: &url::Url,
        headers: &http::HeaderMap,
        timeout: Duration,
    ) -> anyhow::Result<Prepared<'static>> {
        let mut url = url.clone();
        let mut headers = headers.clone();
        normalize_url(&mut url, &mut headers)?;
        let uri: http::Uri = url
            .as_str()
            .parse()
            .map_err(|_| anyhow::anyhow!("invalid HTTP request URI"))?;
        anyhow::ensure!(
            matches!(uri.scheme_str(), Some("http" | "https")),
            "unsupported HTTP URL scheme"
        );
        let proxy = hyper_util::client::proxy::matcher::Matcher::from_env().intercept(&uri);
        let mut stream = self
            .connect(proxy.as_ref().map_or(&uri, |proxy| proxy.uri()), timeout)
            .await?;
        let target: http::Uri = if let Some(proxy) = &proxy {
            if uri.scheme_str() == Some("https") {
                let authority =
                    format!("{}:{}", uri.host().unwrap(), uri.port_u16().unwrap_or(443));
                let mut tunnel = http::Request::builder()
                    .method(http::Method::CONNECT)
                    .uri(&authority)
                    .header(HOST, &authority);
                if let Some(auth) = proxy.basic_auth() {
                    tunnel = tunnel.header(PROXY_AUTHORIZATION, auth);
                }
                let (mut sender, connection) =
                    hyper::client::conn::http1::handshake::<_, RequestBody>(TokioIo::new(stream))
                        .await?;
                let driver = Driver(tokio::spawn(async move {
                    let _ = connection.with_upgrades().await;
                }));
                let response = sender.send_request(tunnel.body(empty_body())?).await;
                let upgraded = match response {
                    Ok(response) if response.status().is_success() => hyper::upgrade::on(response)
                        .await
                        .map_err(anyhow::Error::from),
                    Ok(_) => Err(anyhow::anyhow!("HTTP proxy refused CONNECT")),
                    Err(error) => Err(error.into()),
                };
                drop(driver);
                stream = self.tls(Box::new(TokioIo::new(upgraded?)), &uri).await?;
                uri.path_and_query()
                    .map_or("/", |path| path.as_str())
                    .parse()?
            } else {
                if !headers.contains_key(PROXY_AUTHORIZATION)
                    && let Some(auth) = proxy.basic_auth()
                {
                    headers.insert(PROXY_AUTHORIZATION, auth.clone());
                }
                uri.clone()
            }
        } else {
            uri.path_and_query()
                .map_or("/", |path| path.as_str())
                .parse()?
        };
        Ok(Prepared {
            stream,
            method,
            url: std::borrow::Cow::Owned(url),
            target,
            headers,
        })
    }

    /// Prepare a GET over the caller's stream, with TLS complete by `by`.
    pub async fn prepare_over<'a>(
        &self,
        stream: Stream,
        url: &'a url::Url,
        headers: &http::HeaderMap,
        by: Instant,
    ) -> Result<Prepared<'a>, Error> {
        if !matches!(url.scheme(), "http" | "https") {
            return Err("invalid_source".into());
        }
        let uri: http::Uri = url
            .as_str()
            .parse()
            .map_err(|error| Error::caused("invalid_source", error))?;
        let target = http::Uri::from(uri.path_and_query().ok_or("invalid_source")?.clone());
        let stream = timeout_at(by, self.tls(stream, &uri))
            .await
            .map_err(|_| Error::timeout())?
            .map_err(|error| Error::caused("tls_failed", error))?;
        Ok(Prepared {
            stream,
            method: http::Method::GET,
            url: std::borrow::Cow::Borrowed(url),
            target,
            headers: headers.clone(),
        })
    }
}

#[async_trait::async_trait]
impl HttpTransport for Client {
    async fn send(
        &self,
        request: http::Request<RequestBody>,
        options: RequestOptions,
    ) -> anyhow::Result<Response> {
        let deadline = Instant::now() + options.timeout;
        timeout_at(deadline, async {
            let (parts, body) = request.into_parts();
            let mut url = url::Url::parse(&parts.uri.to_string())
                .map_err(|_| anyhow::anyhow!("invalid HTTP request URL"))?;
            let mut headers = parts.headers;
            normalize_url(&mut url, &mut headers)?;
            let remaining = deadline.saturating_duration_since(Instant::now());
            let prepared = match options.dial_policy {
                DialPolicy::MarkedDirect => {
                    self.prepare_with_method(parts.method, &url, &headers, remaining)
                        .await?
                }
                DialPolicy::ViaOutbound(dialer) => {
                    let uri: http::Uri = url
                        .as_str()
                        .parse()
                        .map_err(|_| anyhow::anyhow!("invalid HTTP request URI"))?;
                    anyhow::ensure!(
                        matches!(uri.scheme_str(), Some("http" | "https")),
                        "unsupported HTTP URL scheme"
                    );
                    let host = uri
                        .host()
                        .ok_or_else(|| anyhow::anyhow!("HTTP URL has no host"))?
                        .trim_matches(['[', ']']);
                    let port = uri
                        .port_u16()
                        .unwrap_or(if uri.scheme_str() == Some("https") {
                            443
                        } else {
                            80
                        });
                    let target: http::Uri = uri
                        .path_and_query()
                        .map_or("/", |path| path.as_str())
                        .parse()?;
                    let stream = dialer.dial(host, port, remaining).await?;
                    let stream = self.tls(stream, &uri).await?;
                    Prepared {
                        stream,
                        method: parts.method,
                        url: std::borrow::Cow::Owned(url),
                        target,
                        headers,
                    }
                }
            };
            send_with_body_inner(prepared, body).await
        })
        .await
        .map_err(|_| Error::timeout())?
    }
}

/// Send the prepared GET; only the actual response completes this future.
pub async fn send(prepared: Prepared<'_>) -> Result<Response, Error> {
    send_with_body_inner(prepared, empty_body())
        .await
        .map_err(|error| Error::caused("http_failed", error))
}

async fn send_with_body_inner(
    prepared: Prepared<'_>,
    body: RequestBody,
) -> anyhow::Result<Response> {
    let Prepared {
        stream,
        method,
        url,
        target,
        mut headers,
    } = prepared;
    let host = url
        .host_str()
        .ok_or_else(|| anyhow::anyhow!("HTTP URL has no host"))?;
    let host = match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    };
    for (name, value) in [
        (HOST, host.as_str()),
        (CONNECTION, "close"),
        (ACCEPT_ENCODING, "identity"),
    ] {
        if !headers.contains_key(&name) {
            headers.insert(name, value.parse()?);
        }
    }
    let mut request = http::Request::new(body);
    *request.method_mut() = method;
    *request.uri_mut() = target;
    *request.headers_mut() = headers;
    let (mut sender, connection) = hyper::client::conn::http1::Builder::new()
        .max_headers(64)
        .max_buf_size(32768)
        .handshake::<_, RequestBody>(TokioIo::new(stream))
        .await?;
    let driver = Driver(tokio::spawn(async move {
        let _ = connection.await;
    }));
    let response = sender.send_request(request).await?;
    Ok(response.map(|body| ResponseBody {
        inner: ResponseBodyInner::Hyper { body, driver },
    }))
}

/// The answer to one GET. `body` is empty unless the caller wanted it.
pub struct Reply {
    pub status: http::StatusCode,
    /// Unchecked, so a caller that follows it can reject one that is not text.
    pub location: Option<http::HeaderValue>,
    pub etag: Option<http::HeaderValue>,
    pub subscription_userinfo: Option<http::HeaderValue>,
    pub body: Arc<[u8]>,
}

/// When a request gives up. The answer's headers have to arrive by `headers`.
/// Without `idle` the body has to be complete by then as well; with
/// `idle: Some((pause, end))` it may run until `end`, as long as no wait for
/// more of it lasts `pause`.
#[derive(Clone, Copy)]
pub struct Deadline {
    pub headers: Instant,
    pub idle: Option<(Duration, Instant)>,
}

impl From<Instant> for Deadline {
    fn from(at: Instant) -> Self {
        Self {
            headers: at,
            idle: None,
        }
    }
}

/// Reads the body of `response` when `wants_body` accepts its status and
/// headers, so an unwanted answer is neither waited for nor size checked.
/// The connection is closed before this returns. Errors name the stage that
/// failed.
pub async fn read(
    response: Response,
    wants_body: fn(http::StatusCode, &http::HeaderMap) -> bool,
    deadline: Deadline,
    max_bytes: usize,
) -> Result<Reply, Error> {
    let (parts, mut body) = response.into_parts();
    let result = async {
        let status = parts.status;
        let location = parts.headers.get(LOCATION).cloned();
        let etag = parts.headers.get(http::header::ETAG).cloned();
        let subscription_userinfo = parts.headers.get("subscription-userinfo").cloned();
        if !wants_body(status, &parts.headers) {
            return Ok(Reply {
                status,
                location,
                etag,
                subscription_userinfo,
                body: Arc::from([]),
            });
        }
        // The request asks for identity, so only identity may come back.
        if parts.headers.get_all(CONTENT_ENCODING).iter().any(|value| {
            !value
                .to_str()
                .is_ok_and(|value| value.trim().eq_ignore_ascii_case("identity"))
        }) {
            return Err("content_encoding_rejected".into());
        }
        let size = body.size_hint();
        if size.upper().is_some_and(|size| size > max_bytes as u64) {
            return Err("asset_too_large".into());
        }
        // A declared length fills one buffer of that size, so a large body is
        // neither grown in steps nor copied once more into an `Arc`.
        let mut sized: Option<Arc<[u8]>> = size
            .exact()
            .map(|length| std::iter::repeat_n(0, length as usize).collect());
        let mut grown = Vec::new();
        let mut received = 0;
        let next_bytes = || {
            deadline.idle.map_or(deadline.headers, |(pause, end)| {
                end.min(Instant::now() + pause)
            })
        };
        while let Some(data) = timeout_at(next_bytes(), body.chunk())
            .await
            .map_err(|_| Error::timeout())?
            .map_err(|error| Error::caused("http_failed", error))?
        {
            if data.len() > max_bytes.saturating_sub(received) {
                return Err("asset_too_large".into());
            }
            match sized.as_mut() {
                Some(buffer) => Arc::get_mut(buffer)
                    .expect("a new buffer is unshared")
                    .get_mut(received..received + data.len())
                    .ok_or("http_failed")?
                    .copy_from_slice(&data),
                None => grown.extend_from_slice(&data),
            }
            received += data.len();
        }
        match sized {
            Some(buffer) if buffer.len() == received => Ok(Reply {
                status,
                location,
                etag,
                subscription_userinfo,
                body: buffer,
            }),
            Some(_) => Err("http_failed".into()),
            None => Ok(Reply {
                status,
                location,
                etag,
                subscription_userinfo,
                body: grown.into(),
            }),
        }
    }
    .await;
    body.close().await;
    result
}

/// The redirect statuses a caller follows when they carry a Location. Every
/// request here is a bodiless GET, so 303 and 301/302 need no method change.
pub fn followed_redirect(status: http::StatusCode) -> bool {
    matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308)
}

/// A hostname that resolves to a private address is not detected here; this
/// only refuses a destination the redirect states outright (`localhost`,
/// `*.localhost`, or private/loopback/link-local/CGNAT literal IPs).
pub fn has_private_literal_host(url: &url::Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    let host_no_dot = host.strip_suffix('.').unwrap_or(host);
    if host_no_dot.eq_ignore_ascii_case("localhost")
        || host_no_dot
            .rsplit_once('.')
            .is_some_and(|(_, suffix)| suffix.eq_ignore_ascii_case("localhost"))
    {
        return true;
    }
    // Canonicalized first: an IPv4-mapped literal such as `::ffff:127.0.0.1`
    // otherwise takes the IPv6 branch, where it is neither loopback nor local.
    match host.parse::<std::net::IpAddr>().map(|ip| ip.to_canonical()) {
        Ok(std::net::IpAddr::V4(address)) => {
            let octets = address.octets();
            let is_cgnat = octets[0] == 100 && (octets[1] & 0xc0) == 64;
            address.is_loopback()
                || address.is_private()
                || address.is_link_local()
                || address.is_unspecified()
                || is_cgnat
        }
        Ok(std::net::IpAddr::V6(address)) => {
            address.is_loopback()
                || address.is_unique_local()
                || address.is_unicast_link_local()
                || address.is_unspecified()
        }
        Err(_) => false,
    }
}

/// Why a download configured as `original` must not follow a redirect to `next`.
pub fn redirect_refusal(original: &url::Url, next: &url::Url) -> Option<&'static str> {
    if original.scheme() == "https" && next.scheme() != "https" {
        Some("redirected from https to plaintext")
    } else if has_private_literal_host(next) && !has_private_literal_host(original) {
        Some("redirected to a private address")
    } else {
        None
    }
}

/// Format only `scheme://host[:port]` for diagnostics so userinfo, path tokens,
/// query strings, and fragments never enter logs or error messages.
pub fn redact_url_for_log(url: &url::Url) -> String {
    let scheme = url.scheme();
    let host = url.host_str().unwrap_or("<no-host>");
    match url.port() {
        Some(port) => format!("{scheme}://{host}:{port}"),
        None => format!("{scheme}://{host}"),
    }
}

/// Move initial URL credentials into headers before a caller follows redirects.
pub fn normalize_url(url: &mut url::Url, headers: &mut http::HeaderMap) -> anyhow::Result<()> {
    if (!url.username().is_empty() || url.password().is_some())
        && !headers.contains_key(AUTHORIZATION)
    {
        headers.insert(AUTHORIZATION, basic_auth(url.username(), url.password())?);
    }
    url.set_fragment(None);
    let _ = url.set_username("");
    let _ = url.set_password(None);
    Ok(())
}

fn basic_auth(username: &str, password: Option<&str>) -> anyhow::Result<http::HeaderValue> {
    use base64::Engine;
    let decode = |text: &str| {
        percent_encoding::percent_decode_str(text)
            .decode_utf8_lossy()
            .into_owned()
    };
    let credentials = format!(
        "{}:{}",
        decode(username),
        decode(password.unwrap_or_default())
    );
    let mut value: http::HeaderValue = format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode(credentials)
    )
    .parse()?;
    value.set_sensitive(true);
    Ok(value)
}

#[cfg(test)]
mod tests;
