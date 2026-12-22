use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::{Client, Method, RequestBuilder};
use serde_json::Value;

use crate::config::DeviceProfile;
pub use honk_adapter::encode_path_segment;
use honk_adapter::{parse_sse_frame, redact_sensitive_lines};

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

    pub async fn get_json(&self, path: &str) -> Result<Value> {
        self.send_json(self.request(Method::GET, path)).await
    }

    pub async fn post_json(&self, path: &str, body: Option<&Value>) -> Result<Value> {
        let mut req = self.request(Method::POST, path);
        if let Some(body) = body {
            req = req.json(body);
        }
        self.send_json(req).await
    }

    pub async fn put_json(&self, path: &str, body: &Value) -> Result<Value> {
        self.put_json_with_headers(path, body, &[]).await
    }

    pub async fn put_json_with_headers(
        &self,
        path: &str,
        body: &Value,
        extra_headers: &[(&str, &str)],
    ) -> Result<Value> {
        let mut req = self.request(Method::PUT, path).json(body);
        for &(name, value) in extra_headers {
            req = req.header(name, value);
        }
        self.send_json(req).await
    }

    pub async fn patch_json(
        &self,
        path: &str,
        body: &Value,
        extra_headers: &[(&str, &str)],
    ) -> Result<Value> {
        let mut req = self.request(Method::PATCH, path);
        for &(name, value) in extra_headers {
            req = req.header(name, value);
        }
        // `json` keeps a content type that is already set.
        self.send_json(req.json(body)).await
    }

    pub async fn delete_json(&self, path: &str) -> Result<Value> {
        self.send_json(self.request(Method::DELETE, path)).await
    }

    /// Bounded long-poll over an SSE endpoint (e.g. `/api/v1/events`).
    /// Never loops indefinitely: stops on `timeout` or when `max_events` are collected.
    pub async fn get_sse_events(
        &self,
        path: &str,
        timeout: Duration,
        max_events: usize,
    ) -> Result<Value> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = self
            .http
            .request(Method::GET, url)
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .timeout(timeout + Duration::from_secs(2));
        if let Some(secret) = &self.secret {
            req = req.bearer_auth(secret);
        }
        let mut resp = req.send().await.context("honk SSE request failed")?;
        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            let snippet = redact_sensitive_lines(&text);
            let truncated: String = snippet.chars().take(600).collect();
            bail!("honk API returned HTTP {}: {}", status.as_u16(), truncated);
        }

        let deadline = tokio::time::Instant::now() + timeout;
        let mut buf = String::new();
        let mut events = Vec::new();
        let mut timed_out = false;

        while events.len() < max_events {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                timed_out = true;
                break;
            }
            match tokio::time::timeout(remaining, resp.chunk()).await {
                Ok(Ok(Some(chunk))) => {
                    buf.push_str(&String::from_utf8_lossy(&chunk));
                    while let Some(pos) = buf.find("\n\n") {
                        let block = buf[..pos].to_owned();
                        buf.drain(..pos + 2);
                        if let Some(frame) = parse_sse_frame(&block) {
                            let data: Value = serde_json::from_str(&frame.data)
                                .unwrap_or(Value::String(frame.data));
                            events.push(serde_json::json!({
                                "id": frame.id,
                                "event": frame.event,
                                "data": data,
                            }));
                            if events.len() >= max_events {
                                break;
                            }
                        }
                    }
                }
                Ok(Ok(None)) => break,
                Ok(Err(err)) => {
                    if events.is_empty() {
                        return Err(err).context("failed to read honk SSE chunk");
                    }
                    break;
                }
                Err(_) => {
                    timed_out = true;
                    break;
                }
            }
        }

        Ok(serde_json::json!({
            "count": events.len(),
            "timed_out": timed_out,
            "timeout_secs": timeout.as_secs(),
            "events": events,
        }))
    }

    async fn send_json(&self, req: RequestBuilder) -> Result<Value> {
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
    }
}
