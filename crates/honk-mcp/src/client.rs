use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::{Client, Method, RequestBuilder};
use serde_json::Value;

use crate::config::DeviceProfile;
pub use honk_adapter::encode_path_segment;
use honk_adapter::mcp_dispatch::{ApiRequest, EventWatch, McpApi, with_query};
use honk_adapter::redact_sensitive_lines;

pub struct HonkApiClient {
    http: Client,
    base_url: String,
    secret: Option<String>,
}

impl HonkApiClient {
    pub fn from_profile(profile: &DeviceProfile) -> Result<Self> {
        let base_url = profile.normalized_url()?;
        let timeout = Duration::from_secs(profile.timeout_secs.clamp(2, 120));
        // Bypass system HTTP_PROXY so LAN and Tailscale targets are always reached directly.
        let http = Client::builder()
            .no_proxy()
            .timeout(timeout)
            .build()
            .context("failed to build HTTP client")?;
        Ok(Self {
            http,
            base_url,
            secret: profile.bearer_secret().map(str::to_owned),
        })
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self.http.request(method, url);
        if let Some(secret) = &self.secret {
            req = req.bearer_auth(secret);
        }
        req
    }

    /// Bounded long-poll over the event stream.
    /// Never loops indefinitely: stops on the timeout or when enough events are collected.
    async fn read_events(&self, mut watch: EventWatch) -> Result<Value> {
        let mut params = Vec::new();
        let kinds: Vec<&str> = watch
            .kinds
            .iter()
            .flatten()
            .map(|kind| kind.trim())
            .filter(|kind| !kind.is_empty())
            .collect();
        if !kinds.is_empty() {
            params.push(format!("kinds={}", kinds.join(",")));
        }
        if let Some(flow_id) = &watch.flow_id {
            params.push(format!("flow_id={}", encode_path_segment(flow_id)));
        }
        let timeout = Duration::from_secs(watch.timeout_secs);
        let mut resp = self
            .request(Method::GET, &with_query("/api/v1/events", &params))
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .timeout(timeout + Duration::from_secs(2))
            .send()
            .await
            .context("honk SSE request failed")?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            let snippet = redact_sensitive_lines(&text);
            let truncated: String = snippet.chars().take(600).collect();
            bail!("honk API returned HTTP {}: {}", status.as_u16(), truncated);
        }

        let deadline = tokio::time::Instant::now() + timeout;
        let mut timed_out = false;
        while !watch.is_full() {
            // `timeout_at` polls the stream first, so a busy one would never time out.
            if tokio::time::Instant::now() >= deadline {
                timed_out = true;
                break;
            }
            match tokio::time::timeout_at(deadline, resp.chunk()).await {
                Ok(Ok(Some(chunk))) => watch.push(&chunk),
                Ok(Err(err)) if watch.is_empty() => {
                    return Err(err).context("failed to read honk SSE chunk");
                }
                Ok(Ok(None) | Err(_)) => break,
                Err(_) => {
                    timed_out = true;
                    break;
                }
            }
        }
        Ok(watch.finish(timed_out))
    }

    async fn send(&self, request: ApiRequest) -> Result<Value> {
        let method = Method::from_bytes(request.method.as_bytes())?;
        let mut req = self.request(method, &request.path);
        for (name, value) in request.headers {
            req = req.header(name, value);
        }
        if let Some(body) = &request.body {
            // `json` keeps a content type that is already set.
            req = req.json(body);
        }
        let resp = req.send().await.context("honk Native API request failed")?;
        let status = resp.status();
        let text = resp
            .text()
            .await
            .context("failed to read honk Native API response body")?;
        if !status.is_success() {
            let snippet = redact_sensitive_lines(&text);
            let truncated: String = snippet.chars().take(600).collect();
            bail!("honk API returned HTTP {}: {}", status.as_u16(), truncated);
        }
        if text.trim().is_empty() {
            return Ok(serde_json::json!({ "ok": true, "status": status.as_u16() }));
        }
        serde_json::from_str::<Value>(&text)
            .or_else(|_| Ok(serde_json::json!({ "raw": redact_sensitive_lines(&text) })))
    }
}

impl McpApi for HonkApiClient {
    async fn call(&self, request: ApiRequest) -> Result<Value, String> {
        self.send(request).await.map_err(|error| error.to_string())
    }

    async fn watch_events(&self, watch: EventWatch) -> Result<Value, String> {
        self.read_events(watch)
            .await
            .map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_auth_keys_secrets_and_subscription_urls() {
        let sample = "\
tailscale {
    auth_key: 'tskey-auth-k123456-abcdef'
    hostname: 'y700'
}
subscription {
    airport: 'https://sub.example.com/api/v1/client/subscribe?token=abc123'
}
experimental {
    native_api {
        secret: 'my-token'
    }
}";
        let redacted = redact_sensitive_lines(sample);
        assert!(!redacted.contains("tskey-auth"));
        assert!(!redacted.contains("abc123"));
        assert!(!redacted.contains("my-token"));
        assert!(redacted.contains("hostname: 'y700'"));
    }

    #[test]
    fn encodes_non_ascii_group_names() {
        let encoded = encode_path_segment("香港 节点/01");
        assert!(!encoded.contains(' '));
        assert!(!encoded.contains('/'));
        assert_eq!(encode_path_segment("1&a=b+c"), "1%26a%3Db%2Bc");
    }
}
