//! sing-box's `services[type="api"]` keys, read into `native_api` ones.

use serde_json::{Map, Value};

use crate::diagnostic::{DetailedDiagnostic, SafeValue, SettingPath, SourceRef};

/// `index` is the one-based position in `services`.
pub(super) fn normalize(
    api: &mut Map<String, Value>,
    index: usize,
    diagnostics: &mut Vec<DetailedDiagnostic>,
    source: &SourceRef,
) -> Result<(), &'static str> {
    let mut warn = |field, message| {
        diagnostics.push(DetailedDiagnostic::warning(
            "ignored-api-service-field",
            source.clone(),
            SettingPath::new("services").index(index).field(field),
            SafeValue::Redacted,
            message,
        ));
    };
    if let Some(origins) = api.remove("access_control_allow_origin")
        && !api.contains_key("allow_origins")
    {
        let mut origins = match origins {
            Value::Array(origins) => origins,
            origin => vec![origin],
        };
        let listed = origins.len();
        origins.retain(|origin| !origin.as_str().is_some_and(|origin| origin.contains('*')));
        if origins.len() != listed {
            warn(
                "access_control_allow_origin",
                "the native API accepts no wildcard origins, so these entries allow nothing; list each origin in full",
            );
        }
        api.insert("allow_origins".to_owned(), origins.into());
    }
    if let Some(allow) = api.remove("access_control_allow_private_network")
        && allow != Value::Bool(false)
    {
        warn(
            "access_control_allow_private_network",
            "the native API does not answer private-network requests of browsers; this key has no effect",
        );
    }
    let Some(dashboard) = api.remove("dashboard") else {
        return Ok(());
    };
    if api.contains_key("ui") {
        return Ok(());
    }
    let wanted = match dashboard {
        Value::String(path) => {
            api.insert("ui".to_owned(), path.into());
            return Ok(());
        }
        Value::Bool(enabled) => enabled,
        // `path` is where sing-box keeps its download, so it may not exist yet,
        // and the native API does not start with a missing `ui` directory.
        Value::Object(options) => {
            if options.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "enabled" | "path" | "download_url" | "http_client" | "update_interval"
                )
            }) {
                return Err("unsupported dashboard key");
            }
            match options.get("enabled") {
                None => false,
                Some(enabled) => enabled
                    .as_bool()
                    .ok_or("dashboard.enabled must be a boolean")?,
            }
        }
        _ => return Err("dashboard must be a boolean, a path or an object"),
    };
    if wanted {
        warn(
            "dashboard",
            "the native API downloads no dashboard, so none is served; set 'ui' to a local directory or to 'embedded'",
        );
    }
    Ok(())
}
