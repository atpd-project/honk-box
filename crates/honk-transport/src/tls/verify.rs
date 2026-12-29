//! Certificate trust stores, pinning callbacks, PEM loaders, and mTLS builders.

use std::sync::LazyLock;

use anyhow::Context as _;
use boring::error::ErrorStack;
use boring::ssl::{
    SslAlert, SslConnector, SslContextBuilder, SslMethod, SslRef, SslVerifyError, SslVerifyMode,
    SslVersion,
};
use boring::x509::X509;
use boring::x509::store::{X509Store, X509StoreBuilder};
use honk_config::config::{CertificateConfig, CertificateStore};
use parking_lot::RwLock;

/// The store built from the `certificate` section; the Mozilla roots without one.
static CONFIGURED: RwLock<Option<X509Store>> = RwLock::new(None);

/// Trust the CA certificates of the `certificate` section. Connectors that exist
/// already keep the store they were built with, so this belongs before the first one.
pub fn install_roots(config: Option<&CertificateConfig>) -> anyhow::Result<()> {
    let store = config
        .map(|config| anyhow::Ok(store_of(configured_roots(config)?)?))
        .transpose()?;
    *CONFIGURED.write() = store;
    Ok(())
}

/// The CA certificates that the `certificate` section names.
pub fn configured_roots(config: &CertificateConfig) -> anyhow::Result<Vec<X509>> {
    let mut roots = match config.store {
        CertificateStore::System => system_roots()?,
        CertificateStore::Mozilla => mozilla_roots().collect(),
        CertificateStore::None => Vec::new(),
    };
    let mut add = |pem: &[u8], setting: &str| {
        let found = X509::stack_from_pem(pem)
            .with_context(|| format!("{setting} is not a valid PEM certificate"))?;
        anyhow::ensure!(!found.is_empty(), "{setting} holds no PEM certificate");
        roots.extend(found);
        anyhow::Ok(())
    };
    if !config.certificate.is_empty() {
        add(
            config.certificate.join("\n").as_bytes(),
            "certificate.certificate",
        )?;
    }
    for path in &config.certificate_path {
        let path = honk_config::paths::resolve_dependency_path(path);
        let setting = format!("certificate.certificate_path {}", path.display());
        let pem = std::fs::read(&path).with_context(|| setting.clone())?;
        add(&pem, &setting)?;
    }
    for path in &config.certificate_directory_path {
        let path = honk_config::paths::resolve_dependency_path(path);
        match directory_roots(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            found => roots.extend(found.with_context(|| {
                format!("certificate.certificate_directory_path {}", path.display())
            })?),
        }
    }
    Ok(roots)
}

/// As in sing-box, files without a certificate are not an error.
fn directory_roots(path: &std::path::Path) -> std::io::Result<Vec<X509>> {
    Ok(std::fs::read_dir(path)?
        .flatten()
        .filter_map(|entry| std::fs::read(entry.path()).ok())
        .filter_map(|pem| X509::stack_from_pem(&pem).ok())
        .flatten()
        .collect())
}

#[cfg(target_os = "android")]
fn system_roots() -> anyhow::Result<Vec<X509>> {
    // Since Android 14 the list comes with a module that is updated by itself.
    [
        "/apex/com.android.conscrypt/cacerts",
        "/system/etc/security/cacerts",
    ]
    .iter()
    .filter_map(|path| directory_roots(std::path::Path::new(path)).ok())
    .find(|roots| !roots.is_empty())
    .context("certificate.store 'system': this device has no CA certificates")
}

#[cfg(not(target_os = "android"))]
fn system_roots() -> anyhow::Result<Vec<X509>> {
    let found = rustls_native_certs::load_native_certs();
    let roots: Vec<_> = found
        .certs
        .iter()
        .filter_map(|der| X509::from_der(der).ok())
        .collect();
    anyhow::ensure!(
        !roots.is_empty(),
        "certificate.store 'system': this system has no CA certificates ({:?}); set 'mozilla' for the list built into honk",
        found.errors
    );
    Ok(roots)
}

fn mozilla_roots() -> impl Iterator<Item = X509> {
    webpki_root_certs::TLS_SERVER_ROOT_CERTS
        .iter()
        .filter_map(|der| X509::from_der(der.as_ref()).ok())
}

fn store_of(roots: impl IntoIterator<Item = X509>) -> Result<X509Store, ErrorStack> {
    let mut builder = X509StoreBuilder::new()?;
    for root in roots {
        builder.add_cert(root)?;
    }
    Ok(builder.build())
}

/// Whether the `certificate` section replaces the default trust.
pub fn has_configured_roots() -> bool {
    CONFIGURED.read().is_some()
}

/// The CA certificates to trust, loaded into a BoringSSL store.
///
/// The store is built once per process (~150 parsed certs, ~0.8 MiB) and
/// every caller gets a refcounted clone (`X509_STORE_up_ref`) — with a
/// per-node-per-probe-cycle call pattern, building it fresh each time would
/// pin hundreds of megabytes in connector caches.
pub fn root_store() -> Result<X509Store, ErrorStack> {
    static ROOT_STORE: LazyLock<Option<X509Store>> =
        LazyLock::new(|| store_of(mozilla_roots()).ok());
    if let Some(store) = &*CONFIGURED.read() {
        return Ok(store.clone());
    }
    match &*ROOT_STORE {
        Some(store) => Ok(store.clone()),
        None => store_of(mozilla_roots()),
    }
}

/// Parse a `pinSHA256` value (hex, optionally colon-separated) into 32 bytes.
pub fn parse_pin_sha256(s: &str) -> Option<[u8; 32]> {
    let hex: String = s
        .chars()
        .filter(|c| *c != ':' && !c.is_whitespace())
        .collect();
    if hex.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(hex.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

/// Custom verify callback matching the peer leaf certificate's SHA-256
/// against a configured pin (`pinSHA256` semantics: replaces PKI chain and
/// hostname verification entirely).
pub fn pin_sha256_custom_verify(
    pin: [u8; 32],
) -> impl Fn(&mut SslRef) -> Result<(), SslVerifyError> + Send + Sync + 'static {
    move |ssl| {
        let matches = ssl
            .peer_certificate()
            .and_then(|cert| cert.digest(boring::hash::MessageDigest::sha256()).ok())
            .is_some_and(|digest| digest.as_ref() == pin);
        if matches {
            Ok(())
        } else {
            Err(SslVerifyError::Invalid(SslAlert::BAD_CERTIFICATE))
        }
    }
}

/// Custom verify callback pinning the peer leaf certificate's SubjectPublicKeyInfo
/// (SPKI) SHA-256 hash — used by Cloudflare WARP MASQUE (`peer_public_key`).
pub fn pin_spki_sha256_custom_verify(
    pin: [u8; 32],
) -> impl Fn(&mut SslRef) -> Result<(), SslVerifyError> + Send + Sync + 'static {
    use sha2::Digest as _;
    move |ssl| {
        let matches = ssl
            .peer_certificate()
            .and_then(|cert| cert.public_key().ok())
            .and_then(|pkey| pkey.public_key_to_der().ok())
            .is_some_and(|spki_der| {
                let digest = sha2::Sha256::digest(&spki_der);
                digest.as_slice() == pin
            });
        if matches {
            Ok(())
        } else {
            Err(SslVerifyError::Invalid(SslAlert::BAD_CERTIFICATE))
        }
    }
}

/// Build a BoringSSL `SslConnector` configured for mTLS (client cert + key PEM)
/// and optional SPKI SHA-256 pinning (used by WARP MASQUE HTTP/2 fallback).
pub fn build_mtls_ssl_connector(
    alpn: &[&[u8]],
    client_cert_pem: &[u8],
    client_key_pem: &[u8],
    pin_spki_sha256: Option<[u8; 32]>,
    skip_cert_verify: bool,
) -> anyhow::Result<SslConnector> {
    let mut builder = SslConnector::builder(SslMethod::tls())?;
    builder.set_min_proto_version(Some(SslVersion::TLS1_2))?;
    let cert = X509::from_pem(client_cert_pem)?;
    let pkey = boring::pkey::PKey::private_key_from_pem(client_key_pem)?;
    builder.set_certificate(&cert)?;
    builder.set_private_key(&pkey)?;
    builder.check_private_key()?;
    if !alpn.is_empty() {
        let alpn_wire: Vec<u8> = alpn
            .iter()
            .flat_map(|p| std::iter::once(p.len() as u8).chain(p.iter().copied()))
            .collect();
        builder.set_alpn_protos(&alpn_wire)?;
    }
    if let Some(pin) = pin_spki_sha256 {
        builder.set_custom_verify_callback(SslVerifyMode::PEER, pin_spki_sha256_custom_verify(pin));
    } else if skip_cert_verify {
        builder.set_verify(SslVerifyMode::NONE);
    } else {
        builder.set_verify(SslVerifyMode::PEER);
        builder.set_verify_cert_store(root_store()?)?;
    }
    Ok(builder.build())
}

pub fn load_pem_bundle(
    name: &str,
    inline: &[String],
    path: Option<&str>,
    label: &str,
) -> anyhow::Result<Option<Vec<u8>>> {
    if inline.is_empty() && path.is_none() {
        return Ok(None);
    }
    let mut out = Vec::new();
    if !inline.is_empty() {
        out.extend_from_slice(inline.join("\n").as_bytes());
        out.push(b'\n');
    }
    if let Some(p) = path {
        let resolved = honk_config::paths::resolve_dependency_path(p);
        let bytes = std::fs::read(&resolved)
            .with_context(|| format!("node '{name}': read TLS {label} {}", resolved.display()))?;
        out.extend_from_slice(&bytes);
        out.push(b'\n');
    }
    Ok(Some(out))
}

pub fn build_custom_ca_store(pem: &[u8]) -> anyhow::Result<X509Store> {
    let certs = X509::stack_from_pem(pem).context("invalid custom TLS CA certificate PEM")?;
    anyhow::ensure!(
        !certs.is_empty(),
        "custom TLS CA certificate PEM contains no certificates"
    );
    let mut builder = X509StoreBuilder::new()?;
    for cert in certs {
        builder.add_cert(cert)?;
    }
    Ok(builder.build())
}

pub fn apply_client_identity(
    builder: &mut SslContextBuilder,
    cert_pem: &[u8],
    key_pem: &[u8],
) -> anyhow::Result<()> {
    let certs = X509::stack_from_pem(cert_pem).context("invalid mTLS client certificate PEM")?;
    anyhow::ensure!(
        !certs.is_empty(),
        "mTLS client certificate PEM contains no certificates"
    );
    let pkey = boring::pkey::PKey::private_key_from_pem(key_pem)
        .context("invalid mTLS client private key PEM")?;
    builder.set_certificate(&certs[0])?;
    for extra in &certs[1..] {
        builder.add_extra_chain_cert(extra.clone())?;
    }
    builder.set_private_key(&pkey)?;
    builder
        .check_private_key()
        .context("mTLS client certificate and private key do not match")?;
    Ok(())
}

pub(super) fn sha256_bytes(parts: &[&[u8]]) -> [u8; 32] {
    use sha2::Digest as _;
    let mut hasher = sha2::Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    hasher.finalize().into()
}
