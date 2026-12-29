//! Shared BoringSSL 5.2 inbound TLS & REALITY acceptor for TCP and QUIC listeners.

use std::io;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::{Duration, Instant, SystemTime};

use anyhow::Context as _;
use boring::ssl::{SslAcceptor, SslMethod, SslVerifyMode, SslVersion};
use honk_config::inbound::{ClientAuthType, InboundTlsConfig};
use honk_transport::quic::boring::{
    BoringQuicServerConfig, ServerClientAuth, configure_server_pem_and_client_auth,
};
use honk_transport::tls::FastTlsStream;
use parking_lot::{Mutex, RwLock};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tracing::{info, warn};

const TLS_RELOAD_CHECK_INTERVAL: Duration = Duration::from_secs(30);

use crate::reality::{self, RealityAcceptResult, RealityServerConfig};

pub(crate) enum AcceptedTlsStream {
    Standard(FastTlsStream<TcpStream>),
    Reality(FastTlsStream<TcpStream>),
}

impl AsyncRead for AcceptedTlsStream {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Standard(s) => Pin::new(s).poll_read(cx, buf),
            Self::Reality(s) => Pin::new(s).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for AcceptedTlsStream {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match self.get_mut() {
            Self::Standard(s) => Pin::new(s).poll_write(cx, buf),
            Self::Reality(s) => Pin::new(s).poll_write(cx, buf),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Standard(s) => Pin::new(s).poll_flush(cx),
            Self::Reality(s) => Pin::new(s).poll_flush(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.get_mut() {
            Self::Standard(s) => Pin::new(s).poll_shutdown(cx),
            Self::Reality(s) => Pin::new(s).poll_shutdown(cx),
        }
    }
}

struct ReloadState {
    last_mtime: Option<SystemTime>,
    last_checked: Instant,
}

struct TlsReloadSettings {
    label: String,
    alpn: Vec<Vec<u8>>,
    client_ca: Option<Vec<u8>>,
    verify_mode: SslVerifyMode,
    accept_any: bool,
    min_version: Option<SslVersion>,
    max_version: Option<SslVersion>,
}

pub(crate) struct ReloadableSslAcceptor {
    current: RwLock<Arc<SslAcceptor>>,
    paths: Option<(PathBuf, PathBuf)>,
    state: Mutex<ReloadState>,
    settings: TlsReloadSettings,
}

impl ReloadableSslAcceptor {
    fn load(&self) -> Arc<SslAcceptor> {
        self.maybe_reload();
        Arc::clone(&self.current.read())
    }

    fn maybe_reload(&self) {
        let Some((cert_path, key_path)) = &self.paths else {
            return;
        };
        let mtime = {
            let mut st = self.state.lock();
            if st.last_checked.elapsed() < TLS_RELOAD_CHECK_INTERVAL {
                return;
            }
            st.last_checked = Instant::now();
            let Ok(meta) = std::fs::metadata(cert_path) else {
                return;
            };
            let Ok(mtime) = meta.modified() else {
                return;
            };
            if st.last_mtime == Some(mtime) {
                return;
            }
            mtime
        };
        let (Ok(cert_pem), Ok(key_pem)) = (std::fs::read(cert_path), std::fs::read(key_path))
        else {
            warn!(
                inbound = %self.settings.label,
                cert = %cert_path.display(),
                "TLS cert reload failed to read PEM files; keeping previous certificate"
            );
            return;
        };
        match build_ssl_acceptor(&cert_pem, &key_pem, &self.settings) {
            Ok(acceptor) => {
                *self.current.write() = Arc::new(acceptor);
                self.state.lock().last_mtime = Some(mtime);
                info!(
                    inbound = %self.settings.label,
                    cert = %cert_path.display(),
                    "reloaded inbound TLS certificate"
                );
            }
            Err(err) => {
                warn!(
                    inbound = %self.settings.label,
                    error = %err,
                    "TLS cert reload failed validation; keeping previous certificate"
                );
            }
        }
    }
}

fn build_ssl_acceptor(
    cert_pem: &[u8],
    key_pem: &[u8],
    settings: &TlsReloadSettings,
) -> anyhow::Result<SslAcceptor> {
    let alpn_refs: Vec<&[u8]> = settings.alpn.iter().map(Vec::as_slice).collect();
    let mut builder = SslAcceptor::mozilla_intermediate_v5(SslMethod::tls())?;
    builder.set_read_ahead(true);
    builder.set_keylog_callback(honk_transport::tls::capture_tls13_keylog);
    configure_server_pem_and_client_auth(
        &mut builder,
        cert_pem,
        key_pem,
        &alpn_refs,
        ServerClientAuth {
            ca_pem: settings.client_ca.as_deref(),
            verify_mode: settings.verify_mode,
            accept_any: settings.accept_any,
        },
        &settings.label,
    )?;
    if let Some(min_v) = settings.min_version {
        builder.set_min_proto_version(Some(min_v))?;
    }
    if let Some(max_v) = settings.max_version {
        builder.set_max_proto_version(Some(max_v))?;
    }
    Ok(builder.build())
}

#[cfg_attr(not(feature = "quic"), allow(dead_code))]
pub(crate) struct QuicTlsReloader {
    label: String,
    cert_path: PathBuf,
    key_path: PathBuf,
    alpn: Vec<Vec<u8>>,
    client_ca: Option<Vec<u8>>,
    verify_mode: SslVerifyMode,
    accept_any: bool,
    last_mtime: Option<SystemTime>,
    last_checked: Instant,
}

#[cfg_attr(not(feature = "quic"), allow(dead_code))]
impl QuicTlsReloader {
    pub(crate) fn maybe_reload(
        &mut self,
        endpoint: &quinn::Endpoint,
        transport: &Arc<quinn::TransportConfig>,
    ) {
        if self.last_checked.elapsed() < TLS_RELOAD_CHECK_INTERVAL {
            return;
        }
        self.last_checked = Instant::now();
        let Ok(meta) = std::fs::metadata(&self.cert_path) else {
            return;
        };
        let Ok(mtime) = meta.modified() else {
            return;
        };
        if self.last_mtime == Some(mtime) {
            return;
        }
        let (Ok(cert_pem), Ok(key_pem)) = (
            std::fs::read(&self.cert_path),
            std::fs::read(&self.key_path),
        ) else {
            warn!(
                inbound = %self.label,
                cert = %self.cert_path.display(),
                "QUIC TLS cert reload failed to read PEM files; keeping previous certificate"
            );
            return;
        };
        let alpn_refs: Vec<&[u8]> = self.alpn.iter().map(Vec::as_slice).collect();
        match BoringQuicServerConfig::from_pem_bytes_with_client_auth(
            &cert_pem,
            &key_pem,
            &alpn_refs,
            ServerClientAuth {
                ca_pem: self.client_ca.as_deref(),
                verify_mode: self.verify_mode,
                accept_any: self.accept_any,
            },
        ) {
            Ok(crypto) => {
                let mut server_cfg = quinn::ServerConfig::with_crypto(Arc::new(crypto));
                server_cfg.transport_config(Arc::clone(transport));
                endpoint.set_server_config(Some(server_cfg));
                self.last_mtime = Some(mtime);
                info!(
                    inbound = %self.label,
                    cert = %self.cert_path.display(),
                    "reloaded inbound QUIC TLS certificate"
                );
            }
            Err(err) => {
                warn!(
                    inbound = %self.label,
                    error = %err,
                    "QUIC TLS cert reload failed validation; keeping previous certificate"
                );
            }
        }
    }
}

#[derive(Clone)]
pub(crate) enum ServerTlsAcceptor {
    Standard(Arc<ReloadableSslAcceptor>),
    Reality(Arc<RealityServerConfig>),
}

impl ServerTlsAcceptor {
    pub(crate) fn from_tls_config(
        tls: Option<&InboundTlsConfig>,
        label: &str,
    ) -> anyhow::Result<Option<Self>> {
        let Some(tls) = tls else {
            return Ok(None);
        };
        if !tls.is_active() {
            return Ok(None);
        }
        if tls.ech.as_ref().is_some_and(|e| e.enabled) {
            anyhow::bail!("{label} inbound: tls.ech server keys are not yet supported");
        }
        if let Some(reality) = &tls.reality
            && reality.is_active()
        {
            let dest = reality
                .dest()
                .ok_or_else(|| anyhow::anyhow!("{label} REALITY requires handshake.server"))?;
            let priv_key = reality
                .private_key
                .as_deref()
                .ok_or_else(|| anyhow::anyhow!("{label} REALITY requires private_key"))?;
            let mut rcfg = RealityServerConfig::new(
                dest,
                priv_key,
                &reality.short_id,
                tls.server_name.clone(),
            )?;
            if let Some(raw) = reality.max_time_difference.as_deref() {
                let ms = honk_config::types::parse_duration_ms(raw)
                    .filter(|&v| v > 0)
                    .ok_or_else(|| {
                        anyhow::anyhow!("{label} REALITY max_time_difference must be positive")
                    })?;
                rcfg = rcfg.with_max_time_diff_secs(ms.div_ceil(1000) as i64);
            }
            return Ok(Some(Self::Reality(Arc::new(rcfg))));
        }

        let (cert_pem, key_pem) = resolve_pem_pair(tls, label)?;
        let client_ca = resolve_client_ca_pem(tls, label)?;
        let (verify_mode, accept_any) = client_auth_mode(tls.effective_client_authentication());
        let min_version = tls
            .min_version
            .as_deref()
            .map(|v| parse_ssl_version(v, label, "min_version"))
            .transpose()?;
        let max_version = tls
            .max_version
            .as_deref()
            .map(|v| parse_ssl_version(v, label, "max_version"))
            .transpose()?;
        let settings = TlsReloadSettings {
            label: label.to_owned(),
            alpn: tls.alpn.iter().map(|s| s.as_bytes().to_vec()).collect(),
            client_ca,
            verify_mode,
            accept_any,
            min_version,
            max_version,
        };
        let acceptor = build_ssl_acceptor(&cert_pem, &key_pem, &settings)?;
        let paths = pem_file_paths(tls);
        let last_mtime = paths
            .as_ref()
            .and_then(|(c, _)| std::fs::metadata(c).ok())
            .and_then(|m| m.modified().ok());

        Ok(Some(Self::Standard(Arc::new(ReloadableSslAcceptor {
            current: RwLock::new(Arc::new(acceptor)),
            paths,
            state: Mutex::new(ReloadState {
                last_mtime,
                last_checked: Instant::now(),
            }),
            settings,
        }))))
    }

    pub(crate) async fn accept(&self, stream: TcpStream) -> io::Result<Option<AcceptedTlsStream>> {
        match self {
            Self::Standard(reloadable) => {
                let acceptor = reloadable.load();
                honk_transport::tls::accept_fast_tcp(&acceptor, stream)
                    .await
                    .map(|s| Some(AcceptedTlsStream::Standard(s)))
            }
            Self::Reality(rcfg) => match reality::accept(stream, rcfg).await? {
                RealityAcceptResult::Authenticated(s) => Ok(Some(AcceptedTlsStream::Reality(s))),
                RealityAcceptResult::FallbackHandled => Ok(None),
            },
        }
    }
}

#[cfg_attr(not(feature = "quic"), allow(dead_code))]
pub(crate) fn build_quic_server_config(
    tls: Option<&InboundTlsConfig>,
    label: &str,
    default_alpn: &[&[u8]],
) -> anyhow::Result<BoringQuicServerConfig> {
    build_quic_server_config_with_reloader(tls, label, default_alpn).map(|(cfg, _)| cfg)
}

#[cfg_attr(not(feature = "quic"), allow(dead_code))]
pub(crate) fn build_quic_server_config_with_reloader(
    tls: Option<&InboundTlsConfig>,
    label: &str,
    default_alpn: &[&[u8]],
) -> anyhow::Result<(BoringQuicServerConfig, Option<QuicTlsReloader>)> {
    let tls = tls.ok_or_else(|| anyhow::anyhow!("{label} inbound requires tls configuration"))?;
    if tls.ech.as_ref().is_some_and(|e| e.enabled) {
        anyhow::bail!("{label} inbound: tls.ech server keys are not yet supported");
    }
    let (cert_pem, key_pem) = resolve_pem_pair(tls, label)?;
    let custom_alpn: Vec<&[u8]> = tls.alpn.iter().map(String::as_bytes).collect();
    let alpn = if custom_alpn.is_empty() {
        default_alpn
    } else {
        custom_alpn.as_slice()
    };
    let client_ca = resolve_client_ca_pem(tls, label)?;
    let (verify_mode, accept_any) = client_auth_mode(tls.effective_client_authentication());
    let crypto = BoringQuicServerConfig::from_pem_bytes_with_client_auth(
        &cert_pem,
        &key_pem,
        alpn,
        ServerClientAuth {
            ca_pem: client_ca.as_deref(),
            verify_mode,
            accept_any,
        },
    )?;
    let reloader = pem_file_paths(tls).map(|(cert_path, key_path)| {
        let last_mtime = std::fs::metadata(&cert_path)
            .ok()
            .and_then(|m| m.modified().ok());
        QuicTlsReloader {
            label: label.to_owned(),
            cert_path,
            key_path,
            alpn: alpn.iter().map(|p| p.to_vec()).collect(),
            client_ca,
            verify_mode,
            accept_any,
            last_mtime,
            last_checked: Instant::now(),
        }
    });
    Ok((crypto, reloader))
}

fn pem_file_paths(tls: &InboundTlsConfig) -> Option<(PathBuf, PathBuf)> {
    if !tls.certificate.is_empty() || !tls.key.is_empty() {
        return None;
    }
    let cert_path = tls.certificate_path.as_deref()?;
    let key_path = tls.key_path.as_deref()?;
    Some((
        honk_config::paths::resolve_dependency_path(cert_path),
        honk_config::paths::resolve_dependency_path(key_path),
    ))
}

fn client_auth_mode(auth: ClientAuthType) -> (SslVerifyMode, bool) {
    match auth {
        ClientAuthType::No => (SslVerifyMode::NONE, false),
        ClientAuthType::Request => (SslVerifyMode::PEER, true),
        ClientAuthType::RequireAny => (
            SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT,
            true,
        ),
        ClientAuthType::VerifyIfGiven => (SslVerifyMode::PEER, false),
        ClientAuthType::RequireAndVerify => (
            SslVerifyMode::PEER | SslVerifyMode::FAIL_IF_NO_PEER_CERT,
            false,
        ),
    }
}

fn resolve_pem_pair(tls: &InboundTlsConfig, label: &str) -> anyhow::Result<(Vec<u8>, Vec<u8>)> {
    let cert_pem = if !tls.certificate.is_empty() {
        tls.certificate.join("\n").into_bytes()
    } else if let Some(path) = tls.certificate_path.as_deref() {
        let resolved = honk_config::paths::resolve_dependency_path(path);
        std::fs::read(&resolved).with_context(|| {
            format!(
                "failed to load {label} TLS certificate chain '{}'",
                resolved.display()
            )
        })?
    } else {
        anyhow::bail!("{label} inbound requires tls certificate or certificate_path");
    };

    let key_pem = if !tls.key.is_empty() {
        tls.key.join("\n").into_bytes()
    } else if let Some(path) = tls.key_path.as_deref() {
        let resolved = honk_config::paths::resolve_dependency_path(path);
        std::fs::read(&resolved).with_context(|| {
            format!(
                "failed to load {label} TLS private key '{}'",
                resolved.display()
            )
        })?
    } else {
        anyhow::bail!("{label} inbound requires tls key or key_path");
    };

    Ok((cert_pem, key_pem))
}

fn resolve_client_ca_pem(tls: &InboundTlsConfig, label: &str) -> anyhow::Result<Option<Vec<u8>>> {
    if !tls.client_certificate.is_empty() {
        return Ok(Some(tls.client_certificate.join("\n").into_bytes()));
    }
    if tls.client_certificate_path.is_empty() {
        return Ok(None);
    }
    let mut combined = Vec::new();
    for path in &tls.client_certificate_path {
        let resolved = honk_config::paths::resolve_dependency_path(path);
        let bytes = std::fs::read(&resolved).with_context(|| {
            format!(
                "failed to load {label} client CA certificate '{}'",
                resolved.display()
            )
        })?;
        combined.extend_from_slice(&bytes);
        if !combined.ends_with(b"\n") {
            combined.push(b'\n');
        }
    }
    Ok(Some(combined))
}

fn parse_ssl_version(raw: &str, label: &str, field: &str) -> anyhow::Result<SslVersion> {
    match raw.trim() {
        "1.0" => Ok(SslVersion::TLS1),
        "1.1" => Ok(SslVersion::TLS1_1),
        "1.2" => Ok(SslVersion::TLS1_2),
        "1.3" => Ok(SslVersion::TLS1_3),
        other => anyhow::bail!("{label} inbound: unsupported tls {field} '{other}'"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use boring::asn1::Asn1Time;
    use boring::ec::{EcGroup, EcKey};
    use boring::hash::MessageDigest;
    use boring::nid::Nid;
    use boring::pkey::PKey;
    use boring::x509::store::X509StoreBuilder;
    use boring::x509::{X509, X509Builder, X509NameBuilder};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn generate_self_signed_pem() -> (String, String) {
        let group = EcGroup::from_curve_name(Nid::X9_62_PRIME256V1).unwrap();
        let ec = EcKey::generate(&group).unwrap();
        let pkey = PKey::from_ec_key(ec).unwrap();

        let mut name = X509NameBuilder::new().unwrap();
        name.append_entry_by_text("CN", "localhost").unwrap();
        let name = name.build();

        let mut cert = X509Builder::new().unwrap();
        cert.set_version(2).unwrap();
        cert.set_subject_name(&name).unwrap();
        cert.set_issuer_name(&name).unwrap();
        cert.set_pubkey(&pkey).unwrap();
        let not_before = Asn1Time::days_from_now(0).unwrap();
        let not_after = Asn1Time::days_from_now(30).unwrap();
        cert.set_not_before(&not_before).unwrap();
        cert.set_not_after(&not_after).unwrap();
        cert.sign(&pkey, MessageDigest::sha256()).unwrap();

        let cert_pem = String::from_utf8(cert.build().to_pem().unwrap()).unwrap();
        let key_pem = String::from_utf8(pkey.private_key_to_pem_pkcs8().unwrap()).unwrap();
        (cert_pem, key_pem)
    }

    #[tokio::test]
    async fn inline_pem_alpn_and_mtls_acceptor_and_quic_build() {
        let (cert_pem, key_pem) = generate_self_signed_pem();
        let mut tls = InboundTlsConfig {
            enabled: Some(true),
            alpn: vec!["h2".into(), "http/1.1".into()],
            min_version: Some("1.2".into()),
            max_version: Some("1.3".into()),
            certificate: vec![cert_pem.clone()],
            key: vec![key_pem],
            ..Default::default()
        };

        let acceptor = ServerTlsAcceptor::from_tls_config(Some(&tls), "trojan")
            .unwrap()
            .expect("enabled tls");

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_task = tokio::spawn(async move {
            let (sock, _) = listener.accept().await.unwrap();
            let mut tls = acceptor.accept(sock).await.unwrap().expect("tls stream");
            let mut buf = [0u8; 4];
            tls.read_exact(&mut buf).await.unwrap();
            assert_eq!(&buf, b"ping");
            tls.write_all(b"pong").await.unwrap();
            tls.shutdown().await.unwrap();
        });

        let mut client_cfg = boring::ssl::SslConnector::builder(SslMethod::tls()).unwrap();
        let mut store = X509StoreBuilder::new().unwrap();
        store
            .add_cert(X509::from_pem(cert_pem.as_bytes()).unwrap())
            .unwrap();
        client_cfg.set_verify_cert_store(store.build()).unwrap();
        client_cfg.set_alpn_protos(b"\x02h2").unwrap();
        let connector = client_cfg.build();
        let tcp = TcpStream::connect(addr).await.unwrap();
        let ssl_cfg = connector.configure().unwrap();
        let mut client = tokio_boring::connect(ssl_cfg, "localhost", tcp)
            .await
            .unwrap();
        assert_eq!(client.ssl().selected_alpn_protocol(), Some(&b"h2"[..]));
        client.write_all(b"ping").await.unwrap();
        let mut reply = [0u8; 4];
        client.read_exact(&mut reply).await.unwrap();
        assert_eq!(&reply, b"pong");
        server_task.await.unwrap();

        tls.client_authentication = ClientAuthType::RequireAndVerify;
        tls.client_certificate = vec![cert_pem];
        assert!(ServerTlsAcceptor::from_tls_config(Some(&tls), "trojan").is_ok());

        tls.min_version = None;
        tls.max_version = None;
        tls.alpn = vec!["h3".into()];
        assert!(build_quic_server_config(Some(&tls), "hysteria2", &[b"h3"]).is_ok());
    }

    #[tokio::test]
    async fn inbound_mtls_client_certificate_only_rejects_missing_client_cert() {
        let (cert_pem, key_pem) = generate_self_signed_pem();
        let tls = InboundTlsConfig {
            enabled: Some(true),
            certificate: vec![cert_pem.clone()],
            key: vec![key_pem],
            // client_authentication intentionally omitted (defaults to No)
            client_certificate: vec![cert_pem.clone()],
            ..Default::default()
        };

        let acceptor = ServerTlsAcceptor::from_tls_config(Some(&tls), "trojan")
            .unwrap()
            .expect("enabled tls");

        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server_task = tokio::spawn(async move {
            let (sock, _) = listener.accept().await.unwrap();
            acceptor.accept(sock).await
        });

        let mut client_cfg = boring::ssl::SslConnector::builder(SslMethod::tls()).unwrap();
        let mut store = X509StoreBuilder::new().unwrap();
        store
            .add_cert(X509::from_pem(cert_pem.as_bytes()).unwrap())
            .unwrap();
        client_cfg.set_verify_cert_store(store.build()).unwrap();
        let connector = client_cfg.build();
        let tcp = TcpStream::connect(addr).await.unwrap();
        let ssl_cfg = connector.configure().unwrap();
        let client_res = tokio_boring::connect(ssl_cfg, "localhost", tcp).await;
        let server_res = server_task.await.unwrap();
        assert!(
            server_res.is_err() || client_res.is_err(),
            "mTLS with client_certificate only must reject client without certificate"
        );
    }
}
