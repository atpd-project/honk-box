//! Geodata as this engine has it: remote rule-sets are the downloadable
//! routing assets (`assets.geodata` was removed in favour of
//! `route.rule_set`), so the dashboard's geodata endpoints report and
//! refresh those.

use honk_config::Config;
use serde_json::{Value, json};

/// The downloadable assets the running configuration declares.
pub(crate) fn assets(config: &Config) -> Value {
    let assets: Vec<Value> = config
        .routing
        .rule_set
        .iter()
        .filter(|rule_set| rule_set.kind.eq_ignore_ascii_case("remote"))
        .map(|rule_set| {
            json!({
                "kind": "rule_set",
                "tag": rule_set.tag,
                "format": rule_set.format,
                "update_interval": rule_set.update_interval,
            })
        })
        .collect();
    json!({ "assets": assets })
}

/// Refresh every remote rule-set cache. The swapped cache is picked up by
/// the next reload; nothing here republishes routing on its own, and the
/// response says so instead of claiming activation.
pub(crate) async fn update(config: &Config) -> Value {
    let mut results = Vec::new();
    for rule_set in config
        .routing
        .rule_set
        .iter()
        .filter(|rule_set| rule_set.kind.eq_ignore_ascii_case("remote"))
    {
        // The error may quote the URL, which can carry a token.
        let result = match honk_provider::rule_set_remote::refresh_remote_rule_set(
            config,
            &rule_set.tag,
        )
        .await
        {
            Ok(refreshed) => json!({ "tag": rule_set.tag, "refreshed": refreshed }),
            Err(error) => {
                tracing::warn!(rule_set = %rule_set.tag, %error, "geodata rule-set refresh failed");
                json!({ "tag": rule_set.tag, "refreshed": false, "error": "refresh failed; the log has the cause" })
            }
        };
        results.push(result);
    }
    json!({
        "updated": results.iter().any(|result| result["refreshed"] == true),
        "activation": "next_reload",
        "results": results,
    })
}
