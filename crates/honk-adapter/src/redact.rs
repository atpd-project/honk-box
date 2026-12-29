//! Removes credentials from configuration text and API results before an AI agent reads them.

use serde_json::Value;

const REDACTED: &str = "<redacted>";

/// Keys whose whole value is hidden, including nested objects and lists.
fn is_sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase().replace('-', "_");
    [
        "passw",
        "passphrase",
        "secret",
        "token",
        "psk",
        "credential",
        "cookie",
        "authorization",
        "uuid",
        "short_id",
        "access_key",
    ]
    .iter()
    .any(|part| key.contains(part))
        || (key.ends_with("key") && !key.contains("public"))
        || matches!(
            key.as_str(),
            "auth"
                | "auth_str"
                | "obfs"
                | "username"
                | "headers"
                | "plugin_opts"
                | "encryption"
                | "decryption"
        )
}

/// Keeps a server address, but no userinfo, path or query: subscription URLs carry their token in
/// any of them. The schemes of share links are hidden whole, since those are credentials.
pub fn redact_url(text: &str) -> Option<String> {
    if text.contains("tskey-") {
        return Some(REDACTED.to_owned());
    }
    let (scheme, rest) = text.split_once("://")?;
    let known = |part: &str| {
        [
            "http", "https", "h3", "quic", "tcp", "tls", "udp", "ws", "wss",
        ]
        .iter()
        .any(|known| part.eq_ignore_ascii_case(known))
    };
    if !scheme.split('+').all(known) {
        return Some(REDACTED.to_owned());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let tail = if rest.len() > authority.len() + 1 {
        "/<redacted>"
    } else {
        &rest[authority.len()..]
    };
    Some(format!("{scheme}://{host}{tail}"))
}

/// Hides credentials in a JSON configuration and leaves every other byte in place, so its text can
/// still be quoted in a search-and-replace edit. Text that is not plain JSON is withheld whole.
pub fn redact_config_text(text: &str) -> String {
    if serde_json::from_str::<Value>(text).is_err() {
        return "<redacted>: this source is not plain JSON, so its credentials cannot be located"
            .to_owned();
    }
    redact_json(text)
}

/// Rewrites the string and number tokens of valid JSON.
fn redact_json(text: &str) -> String {
    let bytes = text.as_bytes();
    let quoted = |value: &str| Value::String(value.to_owned()).to_string();
    let mut out = String::with_capacity(text.len());
    // Per open container: whether it is an object, and whether its values are hidden.
    let mut stack: Vec<(bool, bool)> = Vec::new();
    let mut at_key = false;
    let mut hide = false;
    let mut start = 0;
    while start < bytes.len() {
        let mut end = start + 1;
        match bytes[start] {
            b'"' => {
                while bytes[end] != b'"' {
                    end += if bytes[end] == b'\\' { 2 } else { 1 };
                }
                end += 1;
                let raw = &text[start..end];
                let value: String = serde_json::from_str(raw).unwrap_or_default();
                if at_key {
                    at_key = false;
                    hide |= is_sensitive_key(&value);
                    out.push_str(raw);
                } else if hide && !matches!(value.as_str(), "" | "none") {
                    out.push_str(&quoted(REDACTED));
                } else {
                    match redact_url(&value) {
                        Some(redacted) => out.push_str(&quoted(&redacted)),
                        None => out.push_str(raw),
                    }
                }
                start = end;
                continue;
            }
            b'-' | b'0'..=b'9' if hide => {
                while end < bytes.len()
                    && matches!(bytes[end], b'0'..=b'9' | b'.' | b'e' | b'E' | b'+' | b'-')
                {
                    end += 1;
                }
                out.push_str(&quoted(REDACTED));
                start = end;
                continue;
            }
            open @ (b'{' | b'[') => {
                at_key = open == b'{';
                stack.push((at_key, hide));
            }
            b'}' | b']' => {
                at_key = false;
                stack.pop();
                hide = stack.last().is_some_and(|(_, hidden)| *hidden);
            }
            b',' => (at_key, hide) = stack.last().copied().unwrap_or_default(),
            _ => {}
        }
        out.push_str(&text[start..end]);
        start = end;
    }
    out
}

/// Applies the rules above to the parts of an API result that quote the configuration.
pub fn redact_mcp_result(value: &mut Value) {
    match value {
        Value::Array(items) => items.iter_mut().for_each(redact_mcp_result),
        Value::Object(map) => {
            for (key, value) in map {
                let Value::String(text) = value else {
                    redact_mcp_result(value);
                    continue;
                };
                match key.as_str() {
                    "content" => *text = redact_config_text(text),
                    "auth_url" => *text = REDACTED.to_owned(),
                    "url" | "url_redacted" | "source_redacted" => {
                        if let Some(redacted) = redact_url(text) {
                            *text = redacted;
                        }
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

/// Drops the source text from `/api/v1/config`, leaving its metadata.
pub fn drop_config_content(config: &mut Value) {
    let sources = config.get_mut("sources").and_then(Value::as_array_mut);
    for source in sources.into_iter().flatten() {
        if let Some(source) = source.as_object_mut() {
            source.remove("content");
        }
    }
}

/// Refuses an edit that would save the placeholder over a real credential.
pub fn refuse_placeholder(text: &str) -> Result<(), String> {
    if text.contains(REDACTED) {
        return Err(format!(
            "the text contains the placeholder {REDACTED}; use patch_config_source on a part without credentials, or supply the real value"
        ));
    }
    Ok(())
}

/// Redacts an error snippet: by key when it is JSON, else by line.
pub fn redact_sensitive_lines(input: &str) -> String {
    if input.trim_start().starts_with(['{', '[']) && serde_json::from_str::<Value>(input).is_ok() {
        return redact_json(input);
    }
    let mut out = String::with_capacity(input.len());
    for (idx, line) in input.lines().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let lower = line.trim().to_ascii_lowercase().replace('"', "");
        let is_secret_kv = [
            "auth_key:",
            "private_key:",
            "secret:",
            "password:",
            "token:",
            "uuid:",
            "psk:",
            "tskey-",
        ]
        .iter()
        .any(|needle| lower.contains(needle));

        if is_secret_kv {
            if let Some((lhs, _)) = line.split_once(':') {
                out.push_str(lhs);
                out.push_str(": '<redacted>'");
            } else {
                out.push_str(REDACTED);
            }
            continue;
        }

        // Redact subscription URLs containing query tokens or userinfo.
        if (lower.contains("http://") || lower.contains("https://"))
            && (lower.contains("token=")
                || lower.contains("key=")
                || lower.contains("subscribe")
                || lower.contains("substore"))
        {
            if let Some((lhs, _)) = line.split_once(':') {
                out.push_str(lhs);
                out.push_str(": '<redacted-url>'");
            } else {
                out.push_str("<redacted-url>");
            }
            continue;
        }

        out.push_str(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn config_text_keeps_its_bytes_except_credentials() {
        let text = r#"{
  "outbounds" : [ {"type":"vless","tag":"节点","server":"a.example","server_port":443,"uuid":"MARK-1"},
    {"type":"tuic","p\u0061ssword":"MARK-2 \" }","tls":{"key":["MARK-3","MARK-4"],"key_path":"/k"}},
    {"type":"http","username":"MARK-5","headers":{"X-Any":["MARK-6"]},"path":"/ok"}, "ss://MARK-7@h:1",
    {"type":"ss","plugin_opts":"host=x;password=MARK-13"} ],
  "endpoints":[{"private_key":"MARK-8","public_key":"shown","peers":[{"pre_shared_key":"MARK-9"}],"psk":1234567}],
  "subscription":{"a":"https://u:MARK-10@sub.example/MARK-11?token=MARK-12"},
  "experimental":{"native_api":{"password_auth":true,"secret":"","listen":"127.0.0.1:9080"}},
  "after":"shown"
}"#;
        let redacted = redact_config_text(text);
        assert!(!redacted.contains("MARK"), "{redacted}");
        assert!(!redacted.contains("1234567"), "{redacted}");
        let parsed: Value = serde_json::from_str(&redacted).unwrap();
        assert_eq!(parsed["after"], "shown");
        assert_eq!(parsed["endpoints"][0]["public_key"], "shown");
        assert_eq!(
            parsed["subscription"]["a"],
            "https://sub.example/<redacted>"
        );
        assert_eq!(parsed["experimental"]["native_api"]["password_auth"], true);
        assert_eq!(parsed["experimental"]["native_api"]["secret"], "");
        assert!(redacted.starts_with(
            "{\n  \"outbounds\" : [ {\"type\":\"vless\",\"tag\":\"节点\",\"server\":\"a.example\",\"server_port\":443,\"uuid\":\"<redacted>\"},\n"
        ));
        let plain = "{ \"bind\":\"tcp+udp://[::]:53\", \"encryption\":\"none\", \"dns\" : [1, -2.5e3, null, \"节点 \\n\"] }\n";
        assert_eq!(redact_config_text(plain), plain);
    }

    #[test]
    fn text_that_is_not_json_is_withheld() {
        for text in ["// MARK\n{}", "{\"password\":\"MARK", "secret: MARK"] {
            assert!(!redact_config_text(text).contains("MARK"));
        }
    }

    #[test]
    fn api_results_are_redacted_where_they_quote_configuration() {
        let mut value = json!({
            "sources":[{"id":"s","content":"{\"password\":\"MARK\"}"}],
            "items":[{"name":"n","url_redacted":"https://sub.example/MARK"}],
            "instances":[{"auth_url":"https://login.example/a/MARK"},{"auth_url":null}]
        });
        redact_mcp_result(&mut value);
        assert!(!value.to_string().contains("MARK"), "{value}");
        assert_eq!(value["sources"][0]["id"], "s");
        assert_eq!(value["items"][0]["name"], "n");
        assert!(value["instances"][1]["auth_url"].is_null());
    }

    #[test]
    fn error_snippets_are_redacted_in_json_and_text_form() {
        for text in [
            r#"{"error":{"details":{"password":"MARK"}}}"#,
            r#"bad line "password": "MARK""#,
            "private_key: MARK",
        ] {
            assert!(!redact_sensitive_lines(text).contains("MARK"), "{text}");
        }
        assert!(redact_sensitive_lines(r#"{"error":{"code":"not_found"}}"#).contains("not_found"));
    }
}
