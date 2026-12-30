//! Built-in RFC 8555 ACME client (`acme` feature) backed by `instant-acme`
//! over `honk_transport::http_client` (BoringSSL).
//!
//! Aligns with `sing-box 1.14+` `certificate_providers` (`type: "acme"`):
//! - Let's Encrypt (production & staging), ZeroSSL, or custom directory URL
//! - Persistent account credentials (`<data_directory>/acme-account.json`, `0600`)
//! - Optional External Account Binding (`external_account`)
//! - HTTP-01 challenge responder (default port `80` or `alternative_http_port`)
//! - DNS-01 Cloudflare TXT automation (auto-disables HTTP-01/TLS-ALPN-01 when set)
//! - Atomic PEM persistence (`write_pem_atomic`) triggering inbound hot-reload

use std::collections::HashMap;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use base64::Engine as _;
use bytes::Bytes;
use honk_config::experimental::{AcmeDns01ChallengeConfig, AcmeExternalAccountConfig};
use honk_transport::http_client::{
    self, Client as HttpClient, Deadline, DialPolicy, HttpTransport, RequestOptions, boxed_body,
    empty_body, full_body,
};
use http::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use instant_acme::{
    Account, AccountCredentials, AuthorizationStatus, BodyWrapper, BytesResponse, ChallengeType,
    ExternalAccountKey, HttpClient as AcmeHttpClient, Identifier, LetsEncrypt, NewAccount,
    NewOrder, OrderStatus, RetryPolicy,
};
use parking_lot::RwLock;
use tokio::time::Instant;
use tracing::{info, warn};

use crate::cert_provider::LocalCertificateProvider;

const ZEROSSL_DIRECTORY_URL: &str = "https://acme.zerossl.com/v2/DV90";
const CLOUDFLARE_API_BASE: &str = "https://api.cloudflare.com/client/v4";
/// Renew certificates once they are older than 60 days (30 days before LE 90-day expiry).
const DEFAULT_RENEW_MAX_AGE: Duration = Duration::from_secs(60 * 24 * 60 * 60);
const ACME_HTTP_TIMEOUT: Duration = Duration::from_secs(30);
const CLOUDFLARE_HTTP_TIMEOUT: Duration = Duration::from_secs(30);
const MAX_CLOUDFLARE_RESPONSE_BYTES: usize = 1024 * 1024;

/// `instant_acme::HttpClient` adapter backed by `honk_transport::http_client`.
struct HonkAcmeHttpClient {
    transport: Arc<dyn HttpTransport>,
    timeout: Duration,
    dial_policy: DialPolicy,
}

impl HonkAcmeHttpClient {
    fn new(transport: Arc<dyn HttpTransport>, timeout: Duration, dial_policy: DialPolicy) -> Self {
        Self {
            transport,
            timeout,
            dial_policy,
        }
    }
}

impl AcmeHttpClient for HonkAcmeHttpClient {
    fn request(
        &self,
        req: http::Request<BodyWrapper<Bytes>>,
    ) -> Pin<Box<dyn Future<Output = Result<BytesResponse, instant_acme::Error>> + Send>> {
        let transport = Arc::clone(&self.transport);
        let options = RequestOptions {
            timeout: self.timeout,
            dial_policy: self.dial_policy.clone(),
        };
        Box::pin(async move {
            let (parts, body) = req.into_parts();
            let request = http::Request::from_parts(parts, boxed_body(body));
            let response = transport
                .send(request, options)
                .await
                .map_err(|err| instant_acme::Error::Other(err.into()))?;
            Ok(BytesResponse::from(response))
        })
    }
}

/// Parameters for one ACME issuance/renewal cycle.
#[derive(Debug, Clone)]
pub struct AcmeRequest {
    pub tag: String,
    pub domains: Vec<String>,
    pub email: Option<String>,
    pub provider: Option<String>,
    pub data_directory: PathBuf,
    pub cert_path: PathBuf,
    pub key_path: PathBuf,
    pub disable_http_challenge: bool,
    pub alternative_http_port: Option<u16>,
    pub external_account: Option<AcmeExternalAccountConfig>,
    pub dns01_challenge: Option<AcmeDns01ChallengeConfig>,
}

/// Resolve `provider` name or custom URL to an RFC 8555 directory URL.
pub fn directory_url(provider: Option<&str>) -> anyhow::Result<String> {
    let raw = provider.map(str::trim).filter(|s| !s.is_empty());
    match raw {
        None | Some("letsencrypt") => Ok(LetsEncrypt::Production.url().to_owned()),
        Some("letsencrypt-staging" | "staging") => Ok(LetsEncrypt::Staging.url().to_owned()),
        Some("zerossl") => Ok(ZEROSSL_DIRECTORY_URL.to_owned()),
        Some(url) if url.starts_with("https://") => Ok(url.to_owned()),
        Some(other) => anyhow::bail!("unsupported ACME provider '{other}'"),
    }
}

/// Return `true` when existing PEM files are missing or older than `DEFAULT_RENEW_MAX_AGE`.
pub fn needs_renewal(cert_path: &Path, key_path: &Path) -> bool {
    let (Ok(cm), Ok(km)) = (std::fs::metadata(cert_path), std::fs::metadata(key_path)) else {
        return true;
    };
    if cm.len() == 0 || km.len() == 0 {
        return true;
    }
    let Ok(modified) = cm.modified() else {
        return true;
    };
    SystemTime::now()
        .duration_since(modified)
        .map(|age| age >= DEFAULT_RENEW_MAX_AGE)
        .unwrap_or(false)
}

async fn load_or_create_account(
    req: &AcmeRequest,
    transport: Arc<dyn HttpTransport>,
) -> anyhow::Result<Account> {
    let acme_http = Box::new(HonkAcmeHttpClient::new(
        transport,
        ACME_HTTP_TIMEOUT,
        DialPolicy::MarkedDirect,
    ));
    let account_path = req.data_directory.join("acme-account.json");
    if account_path.exists() {
        let raw = std::fs::read_to_string(&account_path)?;
        let creds: AccountCredentials = serde_json::from_str(&raw)?;
        return Ok(Account::builder_with_http(acme_http)
            .from_credentials(creds)
            .await?);
    }

    let url = directory_url(req.provider.as_deref())?;
    let mailto = req
        .email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|e| {
            if e.starts_with("mailto:") {
                e.to_owned()
            } else {
                format!("mailto:{e}")
            }
        });
    let contact: Vec<&str> = mailto.as_deref().into_iter().collect();
    let eab = match &req.external_account {
        Some(cfg) => {
            let mac = base64::engine::general_purpose::URL_SAFE_NO_PAD
                .decode(cfg.mac_key.trim().trim_end_matches('='))
                .map_err(|err| anyhow::anyhow!("invalid ACME external_account.mac_key: {err}"))?;
            Some(ExternalAccountKey::new(cfg.key_id.trim().to_owned(), &mac))
        }
        None => None,
    };

    let (account, creds) = Account::builder_with_http(acme_http)
        .create(
            &NewAccount {
                contact: &contact,
                terms_of_service_agreed: true,
                only_return_existing: false,
            },
            url,
            eab.as_ref(),
        )
        .await?;

    std::fs::create_dir_all(&req.data_directory)?;
    let json = serde_json::to_vec_pretty(&creds)?;
    crate::cert_provider::write_atomic(&account_path, &json, true)?;
    info!(provider = %req.tag, path = %account_path.display(), "created ACME account");
    Ok(account)
}

/// Issue (or renew) a certificate and atomically persist PEM files to `req.cert_path` / `req.key_path`.
pub async fn issue_or_renew(
    req: &AcmeRequest,
    http01_challenges: Arc<RwLock<HashMap<String, String>>>,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        !req.domains.is_empty(),
        "ACME provider '{}' requires at least one domain",
        req.tag
    );
    let transport: Arc<dyn HttpTransport> = Arc::new(HttpClient::new()?);
    let cf_client = CloudflareDnsClient::new(
        Arc::clone(&transport),
        CLOUDFLARE_API_BASE.to_owned(),
        DialPolicy::MarkedDirect,
        CLOUDFLARE_HTTP_TIMEOUT,
    );
    let account = load_or_create_account(req, transport).await?;
    let identifiers: Vec<Identifier> = req
        .domains
        .iter()
        .map(|d| Identifier::Dns(d.clone()))
        .collect();
    let mut order = account.new_order(&NewOrder::new(&identifiers)).await?;

    let use_dns01 = req.dns01_challenge.is_some();
    let http_server = if !use_dns01 && !req.disable_http_challenge {
        let port = req.alternative_http_port.unwrap_or(80);
        Some(
            LocalCertificateProvider::spawn_http01_server(port, Arc::clone(&http01_challenges))
                .await?,
        )
    } else {
        None
    };

    let mut cf_cleanup: Vec<(String, String, String)> = Vec::new();
    let mut http_tokens: Vec<String> = Vec::new();

    let auth_res: anyhow::Result<()> = async {
        let mut authorizations = order.authorizations();
        while let Some(authz) = authorizations.next().await {
            let mut authz = authz?;
            if authz.status == AuthorizationStatus::Valid {
                continue;
            }
            let domain = authz.identifier().to_string();
            if let Some(dns01) = &req.dns01_challenge {
                let mut challenge = authz
                    .challenge(ChallengeType::Dns01)
                    .ok_or_else(|| anyhow::anyhow!("ACME CA did not offer DNS-01 for {domain}"))?;
                let digest = challenge.key_authorization().dns_value();
                match dns01 {
                    AcmeDns01ChallengeConfig::Cloudflare { api_token } => {
                        let record_name =
                            format!("_acme-challenge.{}", domain.trim_start_matches("*."));
                        let (zone_id, record_id) = cf_client
                            .create_txt(api_token, &record_name, &digest)
                            .await?;
                        cf_cleanup.push((api_token.clone(), zone_id, record_id));
                    }
                    AcmeDns01ChallengeConfig::Alidns { .. } => {
                        anyhow::bail!("ACME DNS-01 provider 'alidns' is not yet implemented");
                    }
                    AcmeDns01ChallengeConfig::Acmedns { .. } => {
                        anyhow::bail!("ACME DNS-01 provider 'acmedns' is not yet implemented");
                    }
                }
                challenge.set_ready().await?;
            } else if !req.disable_http_challenge {
                let mut challenge = authz
                    .challenge(ChallengeType::Http01)
                    .ok_or_else(|| anyhow::anyhow!("ACME CA did not offer HTTP-01 for {domain}"))?;
                let token = challenge.token.clone();
                let key_auth = challenge.key_authorization().as_str().to_owned();
                http01_challenges.write().insert(token.clone(), key_auth);
                http_tokens.push(token);
                challenge.set_ready().await?;
            } else {
                anyhow::bail!(
                    "ACME provider '{}' has all supported challenges disabled (configure DNS-01 or enable HTTP-01)",
                    req.tag
                );
            }
        }

        let status = order.poll_ready(&RetryPolicy::default()).await?;
        anyhow::ensure!(
            status == OrderStatus::Ready,
            "ACME order for '{}' did not reach Ready state (got {status:?})",
            req.tag
        );
        Ok(())
    }
    .await;

    // Always clean up HTTP-01 listener, tokens, and Cloudflare TXT records.
    if let Some(handle) = http_server {
        handle.abort();
    }
    if !http_tokens.is_empty() {
        let mut map = http01_challenges.write();
        for tok in http_tokens {
            map.remove(&tok);
        }
    }
    for (token, zone_id, record_id) in cf_cleanup {
        if let Err(err) = cf_client.delete_txt(&token, &zone_id, &record_id).await {
            warn!(provider = %req.tag, error = %err, "failed to clean up Cloudflare DNS-01 TXT record");
        }
    }
    auth_res?;

    let private_key_pem = order.finalize().await?;
    let cert_chain_pem = order.poll_certificate(&RetryPolicy::default()).await?;
    LocalCertificateProvider::write_pem_atomic(
        &req.cert_path,
        &req.key_path,
        cert_chain_pem.as_bytes(),
        private_key_pem.as_bytes(),
    )?;
    info!(
        provider = %req.tag,
        cert = %req.cert_path.display(),
        "issued and persisted ACME certificate"
    );
    Ok(())
}

/// Cloudflare DNS-01 HTTPS client backed by `honk_transport::http_client`.
struct CloudflareDnsClient {
    transport: Arc<dyn HttpTransport>,
    api_base: String,
    dial_policy: DialPolicy,
    timeout: Duration,
}

impl CloudflareDnsClient {
    fn new(
        transport: Arc<dyn HttpTransport>,
        api_base: String,
        dial_policy: DialPolicy,
        timeout: Duration,
    ) -> Self {
        Self {
            transport,
            api_base: api_base.trim_end_matches('/').to_owned(),
            dial_policy,
            timeout,
        }
    }

    async fn send_json(
        &self,
        method: http::Method,
        path_and_query: &str,
        api_token: &str,
        body: Option<&serde_json::Value>,
    ) -> anyhow::Result<serde_json::Value> {
        let url_str = format!("{}{path_and_query}", self.api_base);
        let mut auth = http::HeaderValue::from_str(&format!("Bearer {api_token}"))
            .map_err(|_| anyhow::anyhow!("invalid Cloudflare API token header value"))?;
        auth.set_sensitive(true);

        let mut builder = http::Request::builder()
            .method(method)
            .uri(&url_str)
            .header(AUTHORIZATION, auth)
            .header(ACCEPT, "application/json");
        let req_body = match body {
            Some(payload) => {
                builder = builder.header(CONTENT_TYPE, "application/json");
                full_body(serde_json::to_vec(payload)?)
            }
            None => empty_body(),
        };
        let request = builder
            .body(req_body)
            .map_err(|_| anyhow::anyhow!("failed to construct Cloudflare API request"))?;

        let deadline = Instant::now() + self.timeout;
        let response = self
            .transport
            .send(
                request,
                RequestOptions {
                    timeout: self.timeout,
                    dial_policy: self.dial_policy.clone(),
                },
            )
            .await
            .map_err(|err| redact_error(err, api_token))?;
        let reply = http_client::read(
            response,
            |_, _| true,
            Deadline::from(deadline),
            MAX_CLOUDFLARE_RESPONSE_BYTES,
        )
        .await
        .map_err(|err| redact_error(anyhow::Error::new(err), api_token))?;

        let parsed: Option<serde_json::Value> = serde_json::from_slice(&reply.body).ok();
        if !reply.status.is_success() {
            let codes = parsed
                .as_ref()
                .and_then(|v| v["errors"].as_array())
                .map(|errs| {
                    errs.iter()
                        .filter_map(|e| e["code"].as_i64().map(|c| c.to_string()))
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .filter(|s| !s.is_empty());
            match codes {
                Some(codes) => anyhow::bail!(
                    "Cloudflare API returned HTTP {} (error codes: {codes})",
                    reply.status.as_u16()
                ),
                None => anyhow::bail!("Cloudflare API returned HTTP {}", reply.status.as_u16()),
            }
        }
        parsed.ok_or_else(|| anyhow::anyhow!("Cloudflare API returned invalid JSON"))
    }

    async fn find_zone_id(&self, api_token: &str, record_name: &str) -> anyhow::Result<String> {
        let trimmed = record_name
            .strip_prefix("_acme-challenge.")
            .unwrap_or(record_name);
        let labels: Vec<&str> = trimmed.split('.').collect();
        for i in 0..labels.len().saturating_sub(1) {
            let candidate = labels[i..].join(".");
            let resp = self
                .send_json(
                    http::Method::GET,
                    &format!("/zones?name={candidate}"),
                    api_token,
                    None,
                )
                .await?;
            if let Some(id) = resp["result"][0]["id"].as_str() {
                return Ok(id.to_owned());
            }
        }
        anyhow::bail!("Cloudflare zone not found for '{record_name}'");
    }

    async fn create_txt(
        &self,
        api_token: &str,
        record_name: &str,
        value: &str,
    ) -> anyhow::Result<(String, String)> {
        let zone_id = self.find_zone_id(api_token, record_name).await?;
        let body = serde_json::json!({
            "type": "TXT",
            "name": record_name,
            "content": value,
            "ttl": 60
        });
        let resp = self
            .send_json(
                http::Method::POST,
                &format!("/zones/{zone_id}/dns_records"),
                api_token,
                Some(&body),
            )
            .await?;
        let record_id = resp["result"]["id"]
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("Cloudflare TXT record create response missing id"))?;
        Ok((zone_id, record_id.to_owned()))
    }

    async fn delete_txt(
        &self,
        api_token: &str,
        zone_id: &str,
        record_id: &str,
    ) -> anyhow::Result<()> {
        let _ = self
            .send_json(
                http::Method::DELETE,
                &format!("/zones/{zone_id}/dns_records/{record_id}"),
                api_token,
                None,
            )
            .await?;
        Ok(())
    }
}

fn redact_error(err: anyhow::Error, secret: &str) -> anyhow::Error {
    if secret.is_empty() {
        return err;
    }
    let rendered = format!("{err:#}");
    if rendered.contains(secret) {
        anyhow::anyhow!("{}", rendered.replace(secret, "[REDACTED]"))
    } else {
        err
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use boring::pkey::PKey;
    use boring::ssl::{SslAcceptor, SslConnector, SslMethod};
    use boring::x509::X509;
    use boring::x509::store::X509StoreBuilder;
    use honk_transport::http_client::{RequestBody, Response, ResponseBody, RoutedDialer, Stream};
    use http_body_util::BodyExt as _;
    use parking_lot::Mutex;
    use std::net::SocketAddr;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn build_tls_pair(sans: Vec<String>) -> (HttpClient, Arc<SslAcceptor>) {
        let params = rcgen::CertificateParams::new(sans).unwrap();
        let key = rcgen::KeyPair::generate().unwrap();
        let cert = params.self_signed(&key).unwrap();
        let x509 = X509::from_pem(cert.pem().as_bytes()).unwrap();
        let pkey = PKey::private_key_from_pem(key.serialize_pem().as_bytes()).unwrap();

        let mut store = X509StoreBuilder::new().unwrap();
        store.add_cert(x509.clone()).unwrap();
        let mut connector = SslConnector::builder(SslMethod::tls()).unwrap();
        connector.set_cert_store(store.build());
        connector.set_alpn_protos(b"\x08http/1.1").unwrap();

        let mut acceptor = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
        acceptor.set_certificate(&x509).unwrap();
        acceptor.set_private_key(&pkey).unwrap();

        (
            HttpClient::with_tls(connector.build()),
            Arc::new(acceptor.build()),
        )
    }

    struct LoopbackDialer(SocketAddr);

    #[async_trait::async_trait]
    impl RoutedDialer for LoopbackDialer {
        async fn dial(
            &self,
            _host: &str,
            _port: u16,
            _timeout: Duration,
        ) -> anyhow::Result<Stream> {
            Ok(Box::new(tokio::net::TcpStream::connect(self.0).await?))
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    struct RecordedAcmeCall {
        method: http::Method,
        uri: String,
        content_type: Option<String>,
    }

    struct MockAcmeTransport {
        seen: Arc<Mutex<Vec<RecordedAcmeCall>>>,
    }

    #[async_trait::async_trait]
    impl HttpTransport for MockAcmeTransport {
        async fn send(
            &self,
            request: http::Request<RequestBody>,
            _options: RequestOptions,
        ) -> anyhow::Result<Response> {
            let (parts, body) = request.into_parts();
            let uri = parts.uri.to_string();
            let ct = parts
                .headers
                .get(CONTENT_TYPE)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let payload = body
                .collect()
                .await
                .map_err(anyhow::Error::from_boxed)?
                .to_bytes();
            self.seen.lock().push(RecordedAcmeCall {
                method: parts.method.clone(),
                uri: uri.clone(),
                content_type: ct,
            });

            match (parts.method, uri.as_str()) {
                (http::Method::GET, "https://acme.mock.test/directory") => {
                    let dir = serde_json::json!({
                        "newNonce": "https://acme.mock.test/new-nonce",
                        "newAccount": "https://acme.mock.test/new-account",
                        "newOrder": "https://acme.mock.test/new-order",
                    });
                    Ok(http::Response::builder()
                        .status(http::StatusCode::OK)
                        .header(CONTENT_TYPE, "application/json")
                        .body(ResponseBody::from_bytes(serde_json::to_vec(&dir).unwrap()))
                        .unwrap())
                }
                (http::Method::HEAD, "https://acme.mock.test/new-nonce") => {
                    Ok(http::Response::builder()
                        .status(http::StatusCode::OK)
                        .header("Replay-Nonce", "mock-nonce-1")
                        .body(ResponseBody::from_bytes(Bytes::new()))
                        .unwrap())
                }
                (http::Method::POST, "https://acme.mock.test/new-account") => {
                    let jws: serde_json::Value = serde_json::from_slice(&payload).unwrap();
                    assert!(jws["protected"].is_string());
                    assert!(jws["signature"].is_string());
                    Ok(http::Response::builder()
                        .status(http::StatusCode::CREATED)
                        .header("Replay-Nonce", "mock-nonce-2")
                        .header("Location", "https://acme.mock.test/acct/42")
                        .header(CONTENT_TYPE, "application/json")
                        .body(ResponseBody::from_bytes(
                            br#"{"status":"valid"}"#.as_slice(),
                        ))
                        .unwrap())
                }
                other => anyhow::bail!("unexpected ACME mock request: {other:?}"),
            }
        }
    }

    async fn read_http_request<S: tokio::io::AsyncRead + Unpin>(
        stream: &mut S,
    ) -> (String, Vec<u8>) {
        let mut raw = Vec::new();
        while !raw.ends_with(b"\r\n\r\n") {
            raw.push(stream.read_u8().await.unwrap());
        }
        let head = String::from_utf8(raw).unwrap();
        let content_len = head
            .lines()
            .find_map(|line| {
                let (k, v) = line.split_once(':')?;
                k.eq_ignore_ascii_case("content-length")
                    .then(|| v.trim().parse::<usize>().ok())
                    .flatten()
            })
            .unwrap_or(0);
        let mut body = vec![0u8; content_len];
        if content_len > 0 {
            stream.read_exact(&mut body).await.unwrap();
        }
        (head, body)
    }

    #[test]
    fn directory_url_maps_known_providers_and_rejects_http() {
        assert_eq!(directory_url(None).unwrap(), LetsEncrypt::Production.url());
        assert_eq!(
            directory_url(Some("letsencrypt-staging")).unwrap(),
            LetsEncrypt::Staging.url()
        );
        assert_eq!(
            directory_url(Some("zerossl")).unwrap(),
            ZEROSSL_DIRECTORY_URL
        );
        assert_eq!(
            directory_url(Some("https://acme.example.com/dir")).unwrap(),
            "https://acme.example.com/dir"
        );
        assert!(directory_url(Some("http://insecure.example.com/dir")).is_err());
        assert!(directory_url(Some("unknown")).is_err());
    }

    #[tokio::test]
    async fn acme_http_client_adapter_creates_and_restores_account_against_mock_server() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let transport: Arc<dyn HttpTransport> = Arc::new(MockAcmeTransport {
            seen: Arc::clone(&seen),
        });
        let http = Box::new(HonkAcmeHttpClient::new(
            Arc::clone(&transport),
            Duration::from_secs(5),
            DialPolicy::MarkedDirect,
        ));

        let (_account, creds) = Account::builder_with_http(http)
            .create(
                &NewAccount {
                    contact: &["mailto:ops@example.test"],
                    terms_of_service_agreed: true,
                    only_return_existing: false,
                },
                "https://acme.mock.test/directory".to_owned(),
                None,
            )
            .await
            .unwrap();

        let restore_http = Box::new(HonkAcmeHttpClient::new(
            transport,
            Duration::from_secs(5),
            DialPolicy::MarkedDirect,
        ));
        let _restored = Account::builder_with_http(restore_http)
            .from_credentials(creds)
            .await
            .unwrap();

        let calls = seen.lock();
        assert_eq!(calls.len(), 4);
        assert_eq!(
            calls[0],
            RecordedAcmeCall {
                method: http::Method::GET,
                uri: "https://acme.mock.test/directory".to_owned(),
                content_type: None,
            }
        );
        assert_eq!(
            calls[1],
            RecordedAcmeCall {
                method: http::Method::HEAD,
                uri: "https://acme.mock.test/new-nonce".to_owned(),
                content_type: None,
            }
        );
        assert_eq!(
            calls[2],
            RecordedAcmeCall {
                method: http::Method::POST,
                uri: "https://acme.mock.test/new-account".to_owned(),
                content_type: Some("application/jose+json".to_owned()),
            }
        );
        assert_eq!(
            calls[3],
            RecordedAcmeCall {
                method: http::Method::GET,
                uri: "https://acme.mock.test/directory".to_owned(),
                content_type: None,
            }
        );
    }

    #[tokio::test]
    async fn cloudflare_dns01_https_request_shape_and_token_redaction() {
        const SECRET_TOKEN: &str = "cf_secret_token_9876543210";

        let (client, acceptor) = build_tls_pair(vec!["api.cloudflare.com".to_owned()]);
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server_acceptor = Arc::clone(&acceptor);
        let server = tokio::spawn(async move {
            // 1) GET /client/v4/zones?name=sub.example.com -> empty result (falls back to parent)
            let (tcp, _) = listener.accept().await.unwrap();
            let mut tls = tokio_boring::accept(&server_acceptor, tcp).await.unwrap();
            let (head1, body1) = read_http_request(&mut tls).await;
            assert!(
                head1.starts_with("GET /client/v4/zones?name=sub.example.com HTTP/1.1\r\n"),
                "{head1}"
            );
            assert!(
                head1
                    .to_ascii_lowercase()
                    .contains(&format!("authorization: bearer {SECRET_TOKEN}")),
                "{head1}"
            );
            assert!(body1.is_empty());
            let resp1 = r#"{"success":true,"result":[]}"#;
            tls.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp1}",
                    resp1.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
            let _ = tls.shutdown().await;

            // 2) GET /client/v4/zones?name=example.com -> returns zone id
            let (tcp, _) = listener.accept().await.unwrap();
            let mut tls = tokio_boring::accept(&server_acceptor, tcp).await.unwrap();
            let (head2, _) = read_http_request(&mut tls).await;
            assert!(
                head2.starts_with("GET /client/v4/zones?name=example.com HTTP/1.1\r\n"),
                "{head2}"
            );
            let resp2 = r#"{"success":true,"result":[{"id":"zone-abc"}]}"#;
            tls.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp2}",
                    resp2.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
            let _ = tls.shutdown().await;

            // 3) POST /client/v4/zones/zone-abc/dns_records -> validates TXT JSON payload
            let (tcp, _) = listener.accept().await.unwrap();
            let mut tls = tokio_boring::accept(&server_acceptor, tcp).await.unwrap();
            let (head3, body3) = read_http_request(&mut tls).await;
            assert!(
                head3.starts_with("POST /client/v4/zones/zone-abc/dns_records HTTP/1.1\r\n"),
                "{head3}"
            );
            assert!(
                head3
                    .to_ascii_lowercase()
                    .contains("content-type: application/json"),
                "{head3}"
            );
            assert!(
                head3
                    .to_ascii_lowercase()
                    .contains(&format!("authorization: bearer {SECRET_TOKEN}")),
                "{head3}"
            );
            let json3: serde_json::Value = serde_json::from_slice(&body3).unwrap();
            assert_eq!(
                json3,
                serde_json::json!({
                    "type": "TXT",
                    "name": "_acme-challenge.sub.example.com",
                    "content": "challenge-digest-xyz",
                    "ttl": 60
                })
            );
            let resp3 = r#"{"success":true,"result":{"id":"rec-999"}}"#;
            tls.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp3}",
                    resp3.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
            let _ = tls.shutdown().await;

            // 4) DELETE /client/v4/zones/zone-abc/dns_records/rec-999
            let (tcp, _) = listener.accept().await.unwrap();
            let mut tls = tokio_boring::accept(&server_acceptor, tcp).await.unwrap();
            let (head4, body4) = read_http_request(&mut tls).await;
            assert!(
                head4.starts_with(
                    "DELETE /client/v4/zones/zone-abc/dns_records/rec-999 HTTP/1.1\r\n"
                ),
                "{head4}"
            );
            assert!(body4.is_empty());
            let resp4 = r#"{"success":true,"result":{"id":"rec-999"}}"#;
            tls.write_all(
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp4}",
                    resp4.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
            let _ = tls.shutdown().await;

            // 5) Error path: 401 response that deliberately echoes the secret token
            let (tcp, _) = listener.accept().await.unwrap();
            let mut tls = tokio_boring::accept(&server_acceptor, tcp).await.unwrap();
            let _ = read_http_request(&mut tls).await;
            let resp5 = format!(
                r#"{{"success":false,"errors":[{{"code":10000,"message":"bad token {SECRET_TOKEN}"}}]}}"#
            );
            tls.write_all(
                format!(
                    "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp5}",
                    resp5.len()
                )
                .as_bytes(),
            )
            .await
            .unwrap();
            let _ = tls.shutdown().await;

            // 6) Untrusted TLS cert (default client) -> fail closed without leaking token
            let (tcp, _) = listener.accept().await.unwrap();
            if let Ok(mut tls) = tokio_boring::accept(&server_acceptor, tcp).await {
                let mut byte = [0u8; 1];
                assert!(matches!(tls.read(&mut byte).await, Ok(0) | Err(_)));
            }
        });

        let dialer: Arc<dyn RoutedDialer> = Arc::new(LoopbackDialer(addr));
        let cf = CloudflareDnsClient::new(
            Arc::new(client),
            CLOUDFLARE_API_BASE.to_owned(),
            DialPolicy::ViaOutbound(Arc::clone(&dialer)),
            Duration::from_secs(5),
        );

        let (zone_id, record_id) = cf
            .create_txt(
                SECRET_TOKEN,
                "_acme-challenge.sub.example.com",
                "challenge-digest-xyz",
            )
            .await
            .unwrap();
        assert_eq!(zone_id, "zone-abc");
        assert_eq!(record_id, "rec-999");

        cf.delete_txt(SECRET_TOKEN, &zone_id, &record_id)
            .await
            .unwrap();

        // Error path 1: HTTP 401 echoing secret token must NOT leak token in returned error.
        let err = cf
            .delete_txt(SECRET_TOKEN, &zone_id, &record_id)
            .await
            .unwrap_err();
        let err_text = format!("{err:#}");
        assert!(err_text.contains("HTTP 401"), "{err_text}");
        assert!(err_text.contains("10000"), "{err_text}");
        assert!(!err_text.contains(SECRET_TOKEN), "{err_text}");

        // Error path 2: Default BoringSSL client must reject self-signed cert (fail closed)
        // and must NOT leak token.
        let untrusted_cf = CloudflareDnsClient::new(
            Arc::new(HttpClient::new().unwrap()),
            CLOUDFLARE_API_BASE.to_owned(),
            DialPolicy::ViaOutbound(dialer),
            Duration::from_secs(5),
        );
        let tls_err = untrusted_cf
            .delete_txt(SECRET_TOKEN, &zone_id, &record_id)
            .await
            .unwrap_err();
        let tls_text = format!("{tls_err:#}");
        assert!(tls_text.contains("TLS handshake failed"), "{tls_text}");
        assert!(!tls_text.contains(SECRET_TOKEN), "{tls_text}");

        server.await.unwrap();
    }
}
