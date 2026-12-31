//! sing-box's `services[type="api"]`: its gRPC and gRPC-Web control API with the
//! dashboard.
//!
//! Without a secret the same rules apply as for the Clash API: loopback only,
//! and no page of another site unless it is listed.

mod dashboard;
mod grpc;
mod proto;
mod service;
mod websocket;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use anyhow::Context as _;
use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::map_request;
use axum::response::{IntoResponse, Response};
use axum::routing::{any_service, get};
use futures::{FutureExt as _, StreamExt as _};
use honk_adapter::constant_time_eq;
use honk_config::Config;
use honk_config::experimental::ApiServiceConfig;
use tokio::sync::watch;

use crate::access::AccessControl;
use dashboard::Dashboard;
use grpc::{Code, MAX_REQUEST, Status, Wire};
pub use service::Engine;
use service::Service;

/// Managed [`honk_adapter::Lifecycle`] component for `services: [{ type: "api" }]`
/// running directly on [`honk_core::engine::EngineCore`].
pub fn component(
    cfg: &Config,
    engine: Arc<honk_core::engine::EngineCore>,
) -> anyhow::Result<Option<Arc<dyn honk_adapter::Lifecycle>>> {
    if cfg.api_services().next().is_none() {
        return Ok(None);
    }
    Ok(Some(Arc::new(V2RayApiComponent {
        engine: Engine::from_core(engine),
        listeners: tokio::sync::Mutex::new(None),
    })))
}

struct V2RayApiComponent {
    engine: Engine,
    listeners: tokio::sync::Mutex<Option<Listeners>>,
}

#[async_trait::async_trait]
impl honk_adapter::Lifecycle for V2RayApiComponent {
    fn name(&self) -> &str {
        "v2ray-api"
    }

    async fn start(&self, stage: honk_adapter::StartStage) -> anyhow::Result<()> {
        if stage != honk_adapter::StartStage::Start {
            return Ok(());
        }
        let config = Arc::clone(&*self.engine.core.config_handle().read().await);
        let listeners = Listeners::start(&config, &self.engine).await?;
        *self.listeners.lock().await = Some(listeners);
        Ok(())
    }

    async fn close(&self) -> anyhow::Result<()> {
        let listeners = self.listeners.lock().await.take();
        drop(listeners);
        Ok(())
    }
}

/// The running listeners; dropping them ends their streams too.
#[derive(Default)]
pub struct Listeners {
    tasks: tokio::task::JoinSet<()>,
    stops: Vec<watch::Sender<()>>,
}

pub type BoundListener = (ApiServiceConfig, tokio::net::TcpListener, SocketAddr);

async fn bind_one(api: &ApiServiceConfig) -> anyhow::Result<(tokio::net::TcpListener, SocketAddr)> {
    let listen: SocketAddr = api.listen.parse().context("listen address")?;
    // This start path does not run configuration validation.
    anyhow::ensure!(
        !api.secret.is_empty() || listen.ip().to_canonical().is_loopback(),
        "an api service on a non-loopback address requires a secret"
    );
    let listener = tokio::net::TcpListener::bind(listen).await?;
    let listen = listener.local_addr()?;
    Ok((listener, listen))
}

impl Listeners {
    /// Binds every `type: "api"` service listener without spawning tasks.
    pub async fn bind(config: &Config) -> anyhow::Result<Vec<BoundListener>> {
        let mut bound = Vec::new();
        for api in config.api_services() {
            let (listener, listen) = bind_one(api)
                .await
                .with_context(|| format!("api service '{}'", api.tag))?;
            bound.push((api.clone(), listener, listen));
        }
        Ok(bound)
    }

    /// Starts serving already-bound `type: "api"` listeners.
    pub fn serve(bound: Vec<BoundListener>, config: &Config, engine: &Engine) -> Self {
        let mut listeners = Self::default();
        let data_dir = honk_config::paths::state_dir_for(&config.runtime().data_dir);
        let log_level = config.log.effective_level();
        for (api, listener, listen) in bound {
            listeners.serve_one(&api, listener, listen, engine, log_level, &data_dir);
        }
        listeners
    }

    /// Starts every `type: "api"` service of `config`.
    pub async fn start(config: &Config, engine: &Engine) -> anyhow::Result<Self> {
        let bound = Self::bind(config).await?;
        Ok(Self::serve(bound, config, engine))
    }

    fn serve_one(
        &mut self,
        config: &ApiServiceConfig,
        listener: tokio::net::TcpListener,
        listen: SocketAddr,
        engine: &Engine,
        log_level: &str,
        data_dir: &Path,
    ) {
        engine.core.connection_tracker().enable();

        let service = Arc::new(Service::new(engine.clone(), log_level));
        #[cfg(feature = "clash_api")]
        if let Some(log_handle) = &engine.log_handle {
            self.tasks.spawn(service.record_logs(log_handle, log_level));
        }
        let dashboard = config
            .dashboard
            .as_ref()
            .and_then(|dashboard| Dashboard::new(dashboard, data_dir));
        let (stop, stopped) = watch::channel(());
        self.stops.push(stop);
        let app = router(
            Arc::new(Api {
                service,
                secret: config.secret.clone(),
                access: AccessControl::from_parts(
                    &config.access_control_allow_origin,
                    config.access_control_allow_private_network,
                ),
                has_dashboard: dashboard.is_some(),
                stopped,
            }),
            dashboard
                .as_ref()
                .map(|dashboard| dashboard.folder.as_path()),
        );
        if let Some(dashboard) = dashboard {
            let outbounds = Arc::clone(&engine.outbounds);
            self.tasks.spawn(dashboard.keep_updated(outbounds));
        }
        self.tasks.spawn(async move {
            if let Err(error) = axum::serve(listener, app).await {
                tracing::error!(%error, "api service stopped");
            }
        });
        tracing::info!(tag = config.tag, %listen, "sing-box API listening");
    }
}

struct Api {
    service: Arc<Service>,
    secret: String,
    access: AccessControl,
    has_dashboard: bool,
    stopped: watch::Receiver<()>,
}

fn router(api: Arc<Api>, dashboard: Option<&Path>) -> Router {
    let name = HeaderName::from_static;
    let cors = api
        .access
        .cors(!api.secret.is_empty())
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([
            header::CONTENT_TYPE,
            header::AUTHORIZATION,
            name("x-grpc-web"),
            name("x-user-agent"),
            name("grpc-timeout"),
        ])
        .expose_headers([
            name("grpc-status"),
            name("grpc-message"),
            name("grpc-status-details-bin"),
        ])
        .max_age(std::time::Duration::from_secs(300));
    let mut app = Router::new().fallback(handle);
    if let Some(folder) = dashboard {
        app = app.route("/dashboard", get(to_dashboard)).nest_service(
            "/dashboard/",
            any_service(tower_http::services::ServeDir::new(folder)).layer(map_request(index_page)),
        );
    }
    app.layer(cors).with_state(api)
}

/// `ServeDir` first looks whether the path is a folder, then opens it. A download
/// that puts the folder there in between would be read as a file.
async fn index_page(mut request: Request) -> Request {
    if request.uri().path() == "/" {
        *request.uri_mut() = Uri::from_static("/index.html");
    }
    request
}

async fn to_dashboard() -> Response {
    (StatusCode::FOUND, [(header::LOCATION, "/dashboard/")]).into_response()
}

async fn handle(State(api): State<Arc<Api>>, request: Request) -> Response {
    let (mut parts, body) = request.into_parts();
    if let Some(response) = websocket::open(&api, &mut parts).await {
        return response;
    }
    let request = Request::from_parts(parts, body);
    let wire = Wire::of(request.headers()).filter(|_| request.method() == Method::POST);
    match wire {
        Some(wire) => wire.respond(api.answer(wire, request).await),
        None if api.has_dashboard => to_dashboard().await,
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

impl Api {
    async fn answer(&self, wire: Wire, request: Request) -> Result<grpc::Messages, Status> {
        let (mut parts, body) = request.into_parts();
        // HTTP/2 names the host in the URI.
        if let Some(authority) = parts.uri.authority()
            && let Ok(host) = HeaderValue::from_str(authority.as_str())
        {
            parts.headers.entry(header::HOST).or_insert(host);
        }
        self.admit(&parts.headers)?;
        let body = axum::body::to_bytes(body, MAX_REQUEST)
            .await
            .map_err(|_| Status::new(Code::InvalidArgument, "invalid request body"))?;
        self.call(parts.uri.path(), &wire.message(body)?).await
    }

    async fn call(&self, path: &str, message: &[u8]) -> Result<grpc::Messages, Status> {
        // Open connections outlive the listener.
        if self.stopped.has_changed().is_err() {
            return Err(Status::new(Code::Unavailable, "the api service stopped"));
        }
        let messages = self.service.answer(path, message).await?;
        Ok(messages.take_until(self.stopped().boxed()).boxed())
    }

    fn stopped(&self) -> impl Future<Output = ()> + Send + use<> {
        let mut stopped = self.stopped.clone();
        async move { while stopped.changed().await.is_ok() {} }
    }

    fn admit(&self, headers: &HeaderMap) -> Result<(), Status> {
        if self
            .access
            .refusal(headers, !self.secret.is_empty())
            .is_some()
        {
            return Err(Status::new(
                Code::PermissionDenied,
                "an api service without a secret answers only this machine; to use it from another site, set its secret or list the site in access_control_allow_origin",
            ));
        }
        self.check_secret(
            headers
                .get(header::AUTHORIZATION)
                .map(HeaderValue::as_bytes),
        )
    }

    fn check_secret(&self, authorization: Option<&[u8]>) -> Result<(), Status> {
        if self.secret.is_empty() {
            return Ok(());
        }
        let refused = |message| Status::new(Code::Unauthenticated, message);
        authorization
            .ok_or_else(|| refused("missing authorization"))?
            .strip_prefix(b"Bearer ")
            .filter(|token| constant_time_eq(token, self.secret.as_bytes()))
            .map(|_| ())
            .ok_or_else(|| refused("invalid authorization"))
    }
}

#[cfg(test)]
mod tests;
