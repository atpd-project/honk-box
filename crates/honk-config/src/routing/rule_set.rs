//! `route.rule_set[]`. sing-box lets one entry carry several tags, an inline
//! `http_client` and no `type` or `format`; all of that is settled at load.

use serde::{Deserialize, Deserializer, Serialize};

use crate::subscription::HttpClientRef;

const MULTIPLE_TAGS: &str = "a rule set with several tags needs the {tag} placeholder in its url and in every path it sets, and cannot be inline";

pub(crate) fn rule_set_reason(reason: &str) -> Option<&'static str> {
    (reason == MULTIPLE_TAGS).then_some(MULTIPLE_TAGS)
}

/// `sing-box`-compatible rule-set entry under `route.rule_set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct RuleSetConfig {
    pub tag: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub format: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub path: String,
    /// Optional local seed file used when `type == "remote"` and no cached copy exists yet.
    /// Mutually exclusive with `path` (matches `sing-box` `RemoteRuleSet.InitialPath`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub initial_path: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub download_detour: String,
    /// Named `http_clients[].tag` used for remote rule-set fetches (`sing-box` `rule_set.http_client`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub http_client: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub update_interval: String,
    /// Inline headless rules when `type == "inline"`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<serde_json::Value>,
}

#[derive(Deserialize)]
struct WireRuleSet {
    #[serde(deserialize_with = "super::deser_string_or_list")]
    tag: Vec<String>,
    #[serde(rename = "type", default)]
    kind: String,
    #[serde(default)]
    format: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    initial_path: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    download_detour: String,
    http_client: Option<HttpClientRef>,
    #[serde(default)]
    update_interval: String,
    #[serde(default)]
    rules: Vec<serde_json::Value>,
}

impl WireRuleSet {
    fn into_configs(mut self) -> Result<Vec<RuleSetConfig>, &'static str> {
        if self.tag.is_empty() {
            // Validation refuses an empty tag.
            self.tag.push(String::new());
        }
        let kind = match self.kind.trim() {
            "" if self.path.trim().is_empty() && self.url.trim().is_empty() => "inline",
            "" => "local",
            kind => kind,
        };
        let remote = kind.eq_ignore_ascii_case("remote");
        let format = match self.format.trim() {
            "" => {
                let origin = if remote { &self.url } else { &self.path };
                let path = origin.split(['?', '#']).next().unwrap_or_default();
                if path.trim().ends_with(".json") {
                    "source"
                } else {
                    "binary"
                }
            }
            format => format,
        };
        if self.tag.len() > 1 {
            let origin = if remote { &self.url } else { &self.path };
            let varies = |value: &str| value.contains("{tag}");
            if kind.eq_ignore_ascii_case("inline")
                || !varies(origin)
                || [&self.path, &self.initial_path]
                    .into_iter()
                    .any(|path| !path.trim().is_empty() && !varies(path))
            {
                return Err(MULTIPLE_TAGS);
            }
        }
        let (http_client, client_detour) = match self.http_client {
            Some(HttpClientRef::Tag(tag)) => (tag, String::new()),
            Some(HttpClientRef::Inline { detour }) => (String::new(), detour),
            None => Default::default(),
        };
        let shared = RuleSetConfig {
            kind: kind.to_owned(),
            format: format.to_owned(),
            path: self.path,
            initial_path: self.initial_path,
            url: self.url,
            download_detour: if self.download_detour.trim().is_empty() {
                client_detour
            } else {
                self.download_detour
            },
            http_client,
            update_interval: self.update_interval,
            rules: self.rules,
            ..RuleSetConfig::default()
        };
        Ok(self
            .tag
            .into_iter()
            .map(|tag| RuleSetConfig {
                tag,
                ..shared.clone()
            })
            .collect())
    }
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<RuleSetConfig>, D::Error> {
    let mut configs = Vec::new();
    for wire in Vec::<WireRuleSet>::deserialize(deserializer)? {
        configs.extend(wire.into_configs().map_err(serde::de::Error::custom)?);
    }
    Ok(configs)
}
