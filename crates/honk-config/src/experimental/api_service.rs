//! sing-box's `services[type="api"]`.

use serde::{Deserialize, Serialize};

use super::{SystemServiceConfig, exposes_short_secret};
use crate::subscription::HttpClientRef;

/// The gRPC and gRPC-Web control API of sing-box, with its dashboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApiServiceConfig {
    #[serde(default = "default_tag")]
    pub tag: String,
    /// `ip:port`; loading merges `listen` and `listen_port` into it.
    pub listen: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub secret: String,
    /// Origins whose pages may use the API; `*` stands for any text. An empty
    /// list allows every origin once `secret` is set.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "crate::inbound::deser_listable_strings"
    )]
    pub access_control_allow_origin: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub access_control_allow_private_network: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dashboard: Option<ApiDashboardConfig>,
}

impl ApiServiceConfig {
    pub(crate) fn invalid_field(&self) -> Option<(&'static str, &'static str)> {
        let Some(listen) = self
            .listen
            .parse::<std::net::SocketAddr>()
            .ok()
            .filter(|listen| listen.port() != 0)
        else {
            return Some((
                "listen",
                "service listen must be a numeric IP with a nonzero listen_port",
            ));
        };
        if self.secret.is_empty() && !listen.ip().to_canonical().is_loopback() {
            return Some((
                "secret",
                "an api service on a non-loopback address requires a secret; set secret, or listen on 127.0.0.1",
            ));
        }
        if exposes_short_secret(listen, &self.secret) {
            return Some((
                "secret",
                "an api service secret must have at least 8 bytes on a non-loopback address; use a longer secret or listen on 127.0.0.1",
            ));
        }
        let dashboard = self.dashboard.as_ref()?;
        let valid = dashboard.download_url.is_empty()
            || url::Url::parse(&dashboard.download_url)
                .is_ok_and(|url| matches!(url.scheme(), "http" | "https"));
        (!valid).then_some((
            "dashboard",
            "dashboard.download_url must be a valid http/https URL",
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct ApiDashboardConfig {
    pub enabled: bool,
    /// Folder of the files; empty is `dashboard` in the data directory.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub download_url: String,
    /// Loading replaces a known tag by the client's own `detour`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub http_client: Option<HttpClientRef>,
    /// Seconds between updates; 0 is a day.
    #[serde(skip_serializing_if = "is_zero")]
    pub update_interval: u64,
}

/// The download clients the dashboards of `services` name.
pub(crate) fn dashboard_clients(
    services: &mut [SystemServiceConfig],
) -> impl Iterator<Item = &mut HttpClientRef> {
    services.iter_mut().filter_map(|service| match service {
        SystemServiceConfig::Api(api) => api.dashboard.as_mut()?.http_client.as_mut(),
        _ => None,
    })
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

fn default_tag() -> String {
    "api".to_owned()
}

/// `true`, a path, or an object.
impl<'de> Deserialize<'de> for ApiDashboardConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Interval {
            Seconds(u64),
            Text(String),
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Object {
            #[serde(default)]
            enabled: bool,
            #[serde(default)]
            path: String,
            #[serde(default)]
            download_url: String,
            http_client: Option<HttpClientRef>,
            update_interval: Option<Interval>,
        }
        use serde::de::Error;
        match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::Bool(enabled) => Ok(Self {
                enabled,
                ..Self::default()
            }),
            serde_json::Value::String(path) => Ok(Self {
                enabled: true,
                path,
                ..Self::default()
            }),
            value @ serde_json::Value::Object(_) => {
                let object: Object = serde_json::from_value(value).map_err(D::Error::custom)?;
                let update_interval = match object.update_interval {
                    None => 0,
                    Some(Interval::Seconds(seconds)) => seconds,
                    Some(Interval::Text(text)) => crate::types::parse_duration_secs(&text)
                        .ok_or_else(|| D::Error::custom("invalid dashboard.update_interval"))?,
                };
                Ok(Self {
                    enabled: object.enabled,
                    path: object.path,
                    download_url: object.download_url,
                    http_client: object.http_client,
                    update_interval,
                })
            }
            _ => Err(D::Error::custom(
                "dashboard must be a boolean, a path or an object",
            )),
        }
    }
}
