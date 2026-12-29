//! Concrete [`honk_adapter::CertificateProvider`] backed by `acme` / `origin_ca`
//! config entries in top-level `"certificate_providers": [...]`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use honk_adapter::{CertificateProvider, StartStage};
use honk_config::experimental::CertificateProviderConfig;
use parking_lot::{Mutex, RwLock};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::{JoinHandle, JoinSet};
use tracing::debug;
#[cfg(feature = "acme")]
use tracing::warn;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// Loaded PEM certificate chain and private key pair.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PemKeyPair {
    pub certificate_pem: Vec<u8>,
    pub key_pem: Vec<u8>,
}

/// Replaces `path` through a temporary file beside it. A `private` file is
/// readable by its owner alone from the moment it exists.
pub(crate) fn write_atomic(
    path: &std::path::Path,
    data: &[u8],
    private: bool,
) -> std::io::Result<()> {
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    // Left behind by an interrupted write; a link here must not be followed either.
    match std::fs::remove_file(&tmp) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let mut file = options.open(&tmp)?;
    std::io::Write::write_all(&mut file, data)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

/// Concrete [`CertificateProvider`] supporting both `origin_ca` (inline/file PEM)
/// and `acme` (file/cache-directory PEM + HTTP-01 challenge map + mtime hot-reload).
pub struct LocalCertificateProvider {
    config: CertificateProviderConfig,
    pair: Arc<RwLock<Option<PemKeyPair>>>,
    last_mtime: Arc<Mutex<Option<SystemTime>>>,
    http01_challenges: Arc<RwLock<HashMap<String, String>>>,
    watcher: Mutex<Option<JoinHandle<()>>>,
}

impl LocalCertificateProvider {
    pub fn new(config: CertificateProviderConfig) -> Self {
        Self {
            config,
            pair: Arc::new(RwLock::new(None)),
            last_mtime: Arc::new(Mutex::new(None)),
            http01_challenges: Arc::new(RwLock::new(HashMap::new())),
            watcher: Mutex::new(None),
        }
    }

    pub fn current_pem(&self) -> Option<PemKeyPair> {
        self.pair.read().clone()
    }

    pub fn set_http01_challenge(&self, token: impl Into<String>, key_auth: impl Into<String>) {
        self.http01_challenges
            .write()
            .insert(token.into(), key_auth.into());
    }

    pub fn get_http01_challenge(&self, token: &str) -> Option<String> {
        self.http01_challenges.read().get(token).cloned()
    }

    pub fn clear_http01_challenge(&self, token: &str) {
        self.http01_challenges.write().remove(token);
    }

    /// Atomically persist certificate and private key PEM files (`0600` for the key on Unix).
    pub fn write_pem_atomic(
        cert_path: &std::path::Path,
        key_path: &std::path::Path,
        cert_pem: &[u8],
        key_pem: &[u8],
    ) -> anyhow::Result<()> {
        for (path, data, is_key) in [(cert_path, cert_pem, false), (key_path, key_pem, true)] {
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
            write_atomic(path, data, is_key)?;
        }
        Ok(())
    }

    /// Spawn a minimal HTTP-01 challenge responder serving `/.well-known/acme-challenge/<token>`.
    pub async fn spawn_http01_server(
        port: u16,
        challenges: Arc<RwLock<HashMap<String, String>>>,
    ) -> anyhow::Result<JoinHandle<()>> {
        let listener = TcpListener::bind(("0.0.0.0", port)).await?;
        Ok(tokio::spawn(async move {
            // Dropped with this task, which ends the open requests.
            let mut requests = JoinSet::new();
            loop {
                let mut stream = tokio::select! {
                    accepted = listener.accept() => match accepted {
                        Ok((stream, _)) => stream,
                        Err(_) => {
                            tokio::time::sleep(crate::ACCEPT_RETRY).await;
                            continue;
                        }
                    },
                    Some(_) = requests.join_next(), if !requests.is_empty() => continue,
                };
                let challenges = Arc::clone(&challenges);
                requests.spawn(tokio::time::timeout(REQUEST_TIMEOUT, async move {
                    let mut buf = [0u8; 2048];
                    let Ok(n) = stream.read(&mut buf).await else {
                        return;
                    };
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let Some(first_line) = req.lines().next() else {
                        return;
                    };
                    let mut parts = first_line.split_whitespace();
                    let (Some(method), Some(path)) = (parts.next(), parts.next()) else {
                        return;
                    };
                    const PREFIX: &str = "/.well-known/acme-challenge/";
                    let key_auth = if method == "GET"
                        && let Some(token) = path.strip_prefix(PREFIX)
                        && !token.is_empty()
                        && token.len() <= 128
                        && token
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                    {
                        challenges.read().get(token).cloned()
                    } else {
                        None
                    };
                    if let Some(key_auth) = key_auth {
                        let resp = format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                            key_auth.len(),
                            key_auth
                        );
                        let _ = stream.write_all(resp.as_bytes()).await;
                        return;
                    }
                    let _ = stream
                        .write_all(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        )
                        .await;
                }));
            }
        }))
    }

    pub fn reload(&self) -> anyhow::Result<()> {
        let loaded = self.load_from_source()?;
        if let Some((cert_p, _)) = self.resolved_paths() {
            *self.last_mtime.lock() = std::fs::metadata(cert_p)
                .ok()
                .and_then(|m| m.modified().ok());
        }
        *self.pair.write() = loaded;
        Ok(())
    }

    fn resolved_paths(&self) -> Option<(PathBuf, PathBuf)> {
        match &self.config {
            CertificateProviderConfig::OriginCa {
                certificate_path,
                key_path,
                ..
            } => Some((
                honk_config::paths::resolve_dependency_path(certificate_path.as_deref()?),
                honk_config::paths::resolve_dependency_path(key_path.as_deref()?),
            )),
            CertificateProviderConfig::Acme {
                domain,
                data_directory,
                certificate_path,
                key_path,
                ..
            } => match (certificate_path.as_deref(), key_path.as_deref()) {
                (Some(c), Some(k)) => Some((
                    honk_config::paths::resolve_dependency_path(c),
                    honk_config::paths::resolve_dependency_path(k),
                )),
                _ => {
                    let dir = data_directory.as_deref()?;
                    let primary = domain.first()?;
                    let base = PathBuf::from(dir);
                    Some((
                        base.join(format!("{primary}.crt")),
                        base.join(format!("{primary}.key")),
                    ))
                }
            },
        }
    }

    fn load_from_source(&self) -> anyhow::Result<Option<PemKeyPair>> {
        match &self.config {
            CertificateProviderConfig::OriginCa {
                tag,
                certificate_path,
                key_path,
                certificate,
                key,
                ..
            } => {
                let cert_pem = if !certificate.is_empty() {
                    certificate.join("\n").into_bytes()
                } else if let Some(path) = certificate_path.as_deref() {
                    let resolved = honk_config::paths::resolve_dependency_path(path);
                    std::fs::read(&resolved).map_err(|e| {
                        anyhow::anyhow!(
                            "certificate_provider '{tag}': failed to read certificate '{}': {e}",
                            resolved.display()
                        )
                    })?
                } else {
                    return Ok(None);
                };
                let key_pem = if !key.is_empty() {
                    key.join("\n").into_bytes()
                } else if let Some(path) = key_path.as_deref() {
                    let resolved = honk_config::paths::resolve_dependency_path(path);
                    std::fs::read(&resolved).map_err(|e| {
                        anyhow::anyhow!(
                            "certificate_provider '{tag}': failed to read key '{}': {e}",
                            resolved.display()
                        )
                    })?
                } else {
                    anyhow::bail!("certificate_provider '{tag}': key or key_path is required");
                };
                Ok(Some(PemKeyPair {
                    certificate_pem: cert_pem,
                    key_pem,
                }))
            }
            CertificateProviderConfig::Acme {
                tag,
                domain,
                data_directory,
                certificate_path,
                key_path,
                ..
            } => {
                let (cert_p, key_p) = match (certificate_path.as_deref(), key_path.as_deref()) {
                    (Some(c), Some(k)) => (
                        honk_config::paths::resolve_dependency_path(c),
                        honk_config::paths::resolve_dependency_path(k),
                    ),
                    _ => {
                        let Some(dir) = data_directory.as_deref() else {
                            return Ok(None);
                        };
                        let Some(primary) = domain.first() else {
                            return Ok(None);
                        };
                        let base = PathBuf::from(dir);
                        (
                            base.join(format!("{primary}.crt")),
                            base.join(format!("{primary}.key")),
                        )
                    }
                };
                if !cert_p.exists() || !key_p.exists() {
                    return Ok(None);
                }
                let cert_pem = std::fs::read(&cert_p).map_err(|e| {
                    anyhow::anyhow!(
                        "certificate_provider '{tag}': failed to read ACME cert '{}': {e}",
                        cert_p.display()
                    )
                })?;
                let key_pem = std::fs::read(&key_p).map_err(|e| {
                    anyhow::anyhow!(
                        "certificate_provider '{tag}': failed to read ACME key '{}': {e}",
                        key_p.display()
                    )
                })?;
                Ok(Some(PemKeyPair {
                    certificate_pem: cert_pem,
                    key_pem,
                }))
            }
        }
    }
}

#[async_trait]
impl CertificateProvider for LocalCertificateProvider {
    fn tag(&self) -> &str {
        self.config.tag()
    }

    fn kind(&self) -> &'static str {
        match &self.config {
            CertificateProviderConfig::Acme { .. } => "acme",
            CertificateProviderConfig::OriginCa { .. } => "origin_ca",
        }
    }

    async fn start(&self, stage: StartStage) -> anyhow::Result<()> {
        match stage {
            StartStage::Initialize => {
                if self.tag().trim().is_empty() {
                    anyhow::bail!("certificate_provider tag must not be empty");
                }
                #[cfg(not(feature = "acme"))]
                if matches!(self.config, CertificateProviderConfig::Acme { .. }) {
                    anyhow::bail!(
                        "acme is not included in this build, rebuild with --features acme"
                    );
                }
                Ok(())
            }
            StartStage::Start => {
                #[cfg(not(feature = "acme"))]
                if matches!(self.config, CertificateProviderConfig::Acme { .. }) {
                    anyhow::bail!(
                        "acme is not included in this build, rebuild with --features acme"
                    );
                }
                #[cfg(feature = "acme")]
                if let CertificateProviderConfig::Acme {
                    tag,
                    domain,
                    email,
                    data_directory,
                    provider,
                    disable_http_challenge,
                    alternative_http_port,
                    external_account,
                    dns01_challenge,
                    ..
                } = &self.config
                    && let Some((cert_p, key_p)) = self.resolved_paths()
                    && !domain.is_empty()
                {
                    let data_dir = data_directory
                        .as_deref()
                        .map(PathBuf::from)
                        .or_else(|| cert_p.parent().map(PathBuf::from))
                        .unwrap_or_else(|| PathBuf::from("."));
                    let req = crate::acme::AcmeRequest {
                        tag: tag.clone(),
                        domains: domain.clone(),
                        email: email.clone(),
                        provider: provider.clone(),
                        data_directory: data_dir,
                        cert_path: cert_p.clone(),
                        key_path: key_p.clone(),
                        disable_http_challenge: *disable_http_challenge,
                        alternative_http_port: *alternative_http_port,
                        external_account: external_account.clone(),
                        dns01_challenge: dns01_challenge.clone(),
                    };
                    if crate::acme::needs_renewal(&req.cert_path, &req.key_path) {
                        crate::acme::issue_or_renew(&req, Arc::clone(&self.http01_challenges))
                            .await?;
                    }
                    let challenges = Arc::clone(&self.http01_challenges);
                    tokio::spawn(async move {
                        let mut renew_tick =
                            tokio::time::interval(Duration::from_secs(12 * 60 * 60));
                        renew_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                        renew_tick.tick().await;
                        loop {
                            renew_tick.tick().await;
                            if crate::acme::needs_renewal(&req.cert_path, &req.key_path)
                                && let Err(err) =
                                    crate::acme::issue_or_renew(&req, Arc::clone(&challenges)).await
                            {
                                warn!(provider = %req.tag, error = %err, "ACME renewal attempt failed");
                            }
                        }
                    });
                }
                self.reload()?;
                #[cfg(feature = "acme")]
                if self.pair.read().is_none()
                    && matches!(self.config, CertificateProviderConfig::Acme { .. })
                {
                    warn!(
                        provider = %self.tag(),
                        "ACME PEM files not found"
                    );
                }
                if let Some((cert_p, key_p)) = self.resolved_paths() {
                    let pair = Arc::clone(&self.pair);
                    let last_mtime = Arc::clone(&self.last_mtime);
                    let tag = self.tag().to_owned();
                    let handle = tokio::spawn(async move {
                        let mut ticker = tokio::time::interval(Duration::from_secs(60));
                        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                        ticker.tick().await;
                        loop {
                            ticker.tick().await;
                            let Ok(meta) = std::fs::metadata(&cert_p) else {
                                continue;
                            };
                            let Ok(mtime) = meta.modified() else {
                                continue;
                            };
                            if *last_mtime.lock() == Some(mtime) {
                                continue;
                            }
                            if let (Ok(cert_pem), Ok(key_pem)) =
                                (std::fs::read(&cert_p), std::fs::read(&key_p))
                            {
                                *pair.write() = Some(PemKeyPair {
                                    certificate_pem: cert_pem,
                                    key_pem,
                                });
                                *last_mtime.lock() = Some(mtime);
                                debug!(provider = %tag, "reloaded updated PEM certificate");
                            }
                        }
                    });
                    *self.watcher.lock() = Some(handle);
                }
                Ok(())
            }
            StartStage::PostStart | StartStage::Started => Ok(()),
        }
    }

    async fn close(&self) -> anyhow::Result<()> {
        let watcher = self.watcher.lock().take();
        honk_adapter::stop_task(watcher).await;
        *self.pair.write() = None;
        self.http01_challenges.write().clear();
        Ok(())
    }
}

pub fn build_provider(config: CertificateProviderConfig) -> Arc<dyn CertificateProvider> {
    Arc::new(LocalCertificateProvider::new(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    use honk_adapter::CertificateProviderManager;

    #[tokio::test]
    async fn certificate_provider_loads_inline_origin_ca_and_registers_in_manager() {
        let cfg = CertificateProviderConfig::OriginCa {
            tag: "cf-origin".into(),
            domain: vec!["example.com".into()],
            certificate_path: None,
            key_path: None,
            certificate: vec![
                "-----BEGIN CERTIFICATE-----\nTEST\n-----END CERTIFICATE-----".into(),
            ],
            key: vec!["-----BEGIN PRIVATE KEY-----\nTEST\n-----END PRIVATE KEY-----".into()],
        };
        let provider = Arc::new(LocalCertificateProvider::new(cfg));
        let mut mgr = CertificateProviderManager::new();
        mgr.register(Arc::clone(&provider) as Arc<dyn CertificateProvider>)
            .unwrap();
        for stage in StartStage::ALL {
            mgr.start_stage(stage).await.unwrap();
        }
        let pem = provider.current_pem().unwrap();
        assert!(
            pem.certificate_pem
                .starts_with(b"-----BEGIN CERTIFICATE-----")
        );
        mgr.close_all().await.unwrap();
        assert!(provider.current_pem().is_none());
    }

    #[cfg(unix)]
    #[test]
    fn a_private_file_is_never_readable_by_others() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = std::env::temp_dir().join(format!("honk-key-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (key, elsewhere) = (dir.join("site.key"), dir.join("elsewhere"));
        std::fs::write(&elsewhere, b"untouched").unwrap();
        std::os::unix::fs::symlink(&elsewhere, dir.join("site.key.tmp")).unwrap();

        write_atomic(&key, b"secret", true).unwrap();

        assert_eq!(std::fs::read(&key).unwrap(), b"secret");
        let mode = std::fs::symlink_metadata(&key)
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        assert_eq!(std::fs::read(&elsewhere).unwrap(), b"untouched");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(not(feature = "acme"))]
    #[tokio::test]
    async fn acme_fails_closed_without_acme_feature() {
        let cfg = CertificateProviderConfig::Acme {
            tag: "le".into(),
            domain: vec!["example.com".into()],
            email: None,
            data_directory: None,
            provider: None,
            certificate_path: None,
            key_path: None,
            disable_http_challenge: false,
            disable_tls_alpn_challenge: false,
            alternative_http_port: None,
            alternative_tls_port: None,
            external_account: None,
            dns01_challenge: None,
        };
        let provider = LocalCertificateProvider::new(cfg);
        for stage in [StartStage::Initialize, StartStage::Start] {
            let err = provider.start(stage).await.unwrap_err();
            assert!(
                err.to_string()
                    .contains("acme is not included in this build"),
                "{stage:?}: {err}"
            );
        }
    }
}
