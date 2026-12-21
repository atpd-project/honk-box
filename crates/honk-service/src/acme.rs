//! Built-in RFC 8555 ACME client (`with_acme` feature) backed by `instant-acme`.
//!
//! Aligns with `sing-box 1.14+` `certificate_providers` (`type: "acme"`):
//! - Let's Encrypt (production & staging), ZeroSSL, or custom directory URL
//! - Persistent account credentials (`<data_directory>/acme-account.json`, `0600`)
//! - Optional External Account Binding (`external_account`)
//! - HTTP-01 challenge responder (default port `80` or `alternative_http_port`)
//! - DNS-01 Cloudflare TXT automation (auto-disables HTTP-01/TLS-ALPN-01 when set)
//! - Atomic PEM persistence (`write_pem_atomic`) triggering inbound hot-reload

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use base64::Engine as _;
use honk_config::experimental::{AcmeDns01ChallengeConfig, AcmeExternalAccountConfig};
use instant_acme::{
    Account, AccountCredentials, AuthorizationStatus, ChallengeType, ExternalAccountKey,
    Identifier, LetsEncrypt, NewAccount, NewOrder, OrderStatus, RetryPolicy,
};
use parking_lot::RwLock;
use tracing::{info, warn};

use crate::cert_provider::LocalCertificateProvider;

const ZEROSSL_DIRECTORY_URL: &str = "https://acme.zerossl.com/v2/DV90";
/// Renew certificates once they are older than 60 days (30 days before LE 90-day expiry).
const DEFAULT_RENEW_MAX_AGE: Duration = Duration::from_secs(60 * 24 * 60 * 60);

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

async fn load_or_create_account(req: &AcmeRequest) -> anyhow::Result<Account> {
    let account_path = req.data_directory.join("acme-account.json");
    if account_path.exists() {
        let raw = std::fs::read_to_string(&account_path)?;
        let creds: AccountCredentials = serde_json::from_str(&raw)?;
        return Ok(Account::builder()?.from_credentials(creds).await?);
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

    let (account, creds) = Account::builder()?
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
    let tmp = account_path.with_extension("tmp");
    std::fs::write(&tmp, &json)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, &account_path)?;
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
    let account = load_or_create_account(req).await?;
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
            let domain = match authz.identifier() {
                Identifier::Dns(d) => d.to_owned(),
            };
            if let Some(dns01) = &req.dns01_challenge {
                let mut challenge = authz
                    .challenge(ChallengeType::Dns01)
                    .ok_or_else(|| anyhow::anyhow!("ACME CA did not offer DNS-01 for {domain}"))?;
                let digest = challenge.key_authorization().dns_value();
                match dns01 {
                    AcmeDns01ChallengeConfig::Cloudflare { api_token } => {
                        let record_name = format!("_acme-challenge.{}", domain.trim_start_matches("*."));
                        let (zone_id, record_id) =
                            cloudflare_create_txt(api_token, &record_name, &digest).await?;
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
        if let Err(err) = cloudflare_delete_txt(&token, &zone_id, &record_id).await {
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

async fn cloudflare_find_zone_id(
    client: &reqwest::Client,
    api_token: &str,
    record_name: &str,
) -> anyhow::Result<String> {
    let trimmed = record_name.trim_start_matches("_acme-challenge.");
    let labels: Vec<&str> = trimmed.split('.').collect();
    for i in 0..labels.len().saturating_sub(1) {
        let candidate = labels[i..].join(".");
        let resp: serde_json::Value = client
            .get("https://api.cloudflare.com/client/v4/zones")
            .bearer_auth(api_token)
            .query(&[("name", candidate.as_str())])
            .send()
            .await?
            .json()
            .await?;
        if let Some(id) = resp["result"][0]["id"].as_str() {
            return Ok(id.to_owned());
        }
    }
    anyhow::bail!("Cloudflare zone not found for '{record_name}'");
}

async fn cloudflare_create_txt(
    api_token: &str,
    record_name: &str,
    value: &str,
) -> anyhow::Result<(String, String)> {
    let client = reqwest::Client::new();
    let zone_id = cloudflare_find_zone_id(&client, api_token, record_name).await?;
    let body = serde_json::json!({
        "type": "TXT",
        "name": record_name,
        "content": value,
        "ttl": 60
    });
    let resp: serde_json::Value = client
        .post(format!(
            "https://api.cloudflare.com/client/v4/zones/{zone_id}/dns_records"
        ))
        .bearer_auth(api_token)
        .json(&body)
        .send()
        .await?
        .json()
        .await?;
    let record_id = resp["result"]["id"]
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("Cloudflare TXT record create failed: {resp}"))?;
    Ok((zone_id, record_id.to_owned()))
}

async fn cloudflare_delete_txt(
    api_token: &str,
    zone_id: &str,
    record_id: &str,
) -> anyhow::Result<()> {
    let client = reqwest::Client::new();
    let _ = client
        .delete(format!(
            "https://api.cloudflare.com/client/v4/zones/{zone_id}/dns_records/{record_id}"
        ))
        .bearer_auth(api_token)
        .send()
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
