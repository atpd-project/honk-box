//! Remote `sing-box` rule-set (`.srs` / `.json`) fetcher, `initial_path`
//! seeder, ETag cache, and `update_interval` parser.
//!
//! Aligns with `github.com/sagernet/sing-box/route/rule/rule_set_remote.go`:
//! - `path` and `initial_path` are mutually exclusive
//! - `{tag}` placeholder is expanded in `url`, `path`, and `initial_path`
//! - Startup resolution order: valid local cache -> `initial_path` seed -> remote HTTP GET
//! - ETag (`If-None-Match` / `304 Not Modified`) sidecar next to the cache file
//! - Fail-closed: downloaded bytes are decoded and validated before atomic rename

#[cfg(unix)]
use std::collections::HashMap;
#[cfg(unix)]
use std::future::Future;
use std::path::{Path, PathBuf};
#[cfg(unix)]
use std::sync::Arc;
#[cfg(unix)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
#[cfg(unix)]
use std::time::{Instant, SystemTime};

use anyhow::{Context, Result, bail};
use honk_config::Config;
use honk_config::routing::RuleSetConfig;
use honk_router::srs::SrsRuleSet;
use http::StatusCode;
use http::header::IF_NONE_MATCH;
use tracing::{debug, info, warn};

#[cfg(unix)]
use crate::download_route::{self, Detour, DownloadRouter, SharedDownloadRouter};
use crate::rule_set::sha256_hex;
use honk_transport::http_client;

const MAX_REMOTE_RULE_SET_BYTES: usize = 64 * 1024 * 1024;
const MAX_REDIRECTS: usize = 5;
const FETCH_TIMEOUT: Duration = Duration::from_secs(30);
const BODY_TIMEOUT: Duration = Duration::from_secs(5 * 60);
const DEFAULT_UPDATE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
#[cfg(unix)]
const MIN_UPDATE_INTERVAL: Duration = Duration::from_secs(60);
#[cfg(unix)]
const UPDATER_TICK_INTERVAL: Duration = Duration::from_secs(30);
#[cfg(unix)]
static RULE_SET_RELOAD_ID: AtomicU64 = AtomicU64::new(0x7000_0000);

/// Prepare all `type: "remote"` entries in `config.routing.rule_set` before
/// router compilation so every remote rule-set has a validated local cache file
/// in `rs.path`. Works identically across Linux, Windows, macOS, and Android.
pub async fn prepare_remote_rule_sets(config: &mut Config) -> Result<()> {
    let has_remote = config
        .routing
        .rule_set
        .iter()
        .any(|rs| rs.kind.eq_ignore_ascii_case("remote"));
    if !has_remote {
        return Ok(());
    }

    let data_dir = resolve_data_dir(config);
    let mut client: Option<http_client::Client> = None;

    for rs in &mut config.routing.rule_set {
        if !rs.kind.eq_ignore_ascii_case("remote") {
            continue;
        }
        let tag = rs.tag.trim().to_owned();
        if tag.is_empty() {
            bail!("route.rule_set entry has an empty tag");
        }
        let has_path = !rs.path.trim().is_empty();
        let has_initial = !rs.initial_path.trim().is_empty();
        if has_path && has_initial {
            bail!("route.rule_set '{tag}': path and initial_path are mutually exclusive");
        }

        let cache_path = resolve_cache_path(rs, &tag, &data_dir);
        let raw_url = expand_tag(&rs.url, &tag);
        let initial_path = has_initial.then(|| PathBuf::from(expand_tag(&rs.initial_path, &tag)));

        let mut ready = false;
        if cache_path.is_file() {
            if !raw_url.is_empty() && !cache_matches_url(&cache_path, &raw_url) {
                info!(
                    tag = %tag,
                    path = %cache_path.display(),
                    "remote rule-set URL changed; invalidating cached file and ETag"
                );
                let _ = std::fs::remove_file(etag_sidecar_path(&cache_path));
            } else {
                match validate_file(&cache_path, &rs.format) {
                    Ok(()) => {
                        debug!(tag = %tag, path = %cache_path.display(), "using cached remote rule-set");
                        ready = true;
                    }
                    Err(err) => {
                        warn!(tag = %tag, path = %cache_path.display(), error = %err, "cached remote rule-set invalid; will re-seed or refetch");
                    }
                }
            }
        }

        if !ready && let Some(ref seed_path) = initial_path {
            match seed_from_initial_path(seed_path, &cache_path, &rs.format) {
                Ok(()) => {
                    if !raw_url.is_empty() {
                        save_url(&cache_path, &raw_url);
                    }
                    info!(tag = %tag, initial_path = %seed_path.display(), cache_path = %cache_path.display(), "seeded remote rule-set from initial_path");
                    ready = true;
                }
                Err(err) => {
                    warn!(tag = %tag, initial_path = %seed_path.display(), error = %err, "failed to load rule-set initial_path; falling back to remote fetch");
                }
            }
        }

        if !ready {
            let http_client = match client.as_ref() {
                Some(c) => c,
                None => {
                    let built = http_client::Client::new()
                        .context("failed to initialize HTTP client for remote rule-set")?;
                    client.insert(built)
                }
            };
            fetch_remote_rule_set(http_client, rs, &tag, &cache_path)
                .await
                .with_context(|| format!("initial remote rule-set '{tag}'"))?;
        }

        // Point `rs.path` at the validated cache file and clear `initial_path`
        // so downstream `load_srs_rule_sets` loads the cache deterministically.
        rs.path = cache_path.to_string_lossy().into_owned();
        rs.initial_path.clear();
    }

    Ok(())
}

/// Manually refresh a single configured `type: "remote"` rule-set by tag using
/// conditional ETag fetch and atomic cache replacement. Returns `Ok(true)` if
/// the cached payload changed, `Ok(false)` on 304 Not Modified or non-remote.
pub async fn refresh_remote_rule_set(config: &Config, tag: &str) -> Result<bool> {
    let rs = config
        .routing
        .rule_set
        .iter()
        .find(|entry| entry.tag == tag)
        .ok_or_else(|| anyhow::anyhow!("rule_set '{tag}' not found"))?;
    if !rs.kind.eq_ignore_ascii_case("remote") {
        return Ok(false);
    }
    let data_dir = resolve_data_dir(config);
    let cache_path = resolve_cache_path(rs, tag, &data_dir);
    let client = http_client::Client::new()?;
    fetch_remote_rule_set(&client, rs, tag, &cache_path).await
}

/// Fetch one remote rule-set over HTTP(S) with ETag conditional GET, redirect
/// handling, payload decode validation, and atomic cache swap.
pub async fn fetch_remote_rule_set(
    client: &http_client::Client,
    rs: &RuleSetConfig,
    tag: &str,
    cache_path: &Path,
) -> Result<bool> {
    let raw_url = expand_tag(&rs.url, tag);
    let original_url = remote_rule_set_url(rs, tag)?;
    let mut current_url = original_url.clone();

    let etag_path = etag_sidecar_path(cache_path);
    let url_matches = cache_matches_url(cache_path, &raw_url);
    let saved_etag = if cache_path.is_file() && url_matches {
        std::fs::read_to_string(&etag_path)
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
    } else {
        None
    };

    for hop in 0..=MAX_REDIRECTS {
        let mut headers = http::HeaderMap::new();
        if let Some(ref etag) = saved_etag
            && let Ok(val) = etag.parse()
        {
            headers.insert(IF_NONE_MATCH, val);
        }
        let host = current_url.host_str().unwrap_or_default().to_owned();
        let response = client
            .get(&current_url, &headers, FETCH_TIMEOUT)
            .await
            .with_context(|| format!("GET remote rule-set '{tag}' from {host}"))?;
        // A slow link may finish a large list; a stalled one may not hold startup.
        let now = tokio::time::Instant::now();
        let reply = http_client::read(
            response,
            |status, _| status == StatusCode::OK,
            http_client::Deadline {
                headers: now,
                idle: Some((FETCH_TIMEOUT, now + BODY_TIMEOUT)),
            },
            MAX_REMOTE_RULE_SET_BYTES,
        )
        .await
        .with_context(|| format!("read remote rule-set '{tag}' from {host}"))?;
        let status = reply.status;

        if http_client::followed_redirect(status) {
            if hop == MAX_REDIRECTS {
                bail!("too many redirects fetching remote rule-set '{tag}'");
            }
            let loc = reply
                .location
                .as_ref()
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| anyhow::anyhow!("redirect missing Location header"))?;
            current_url = redirect_target(&original_url, &current_url, loc, tag)?;
            continue;
        }

        if status == StatusCode::NOT_MODIFIED {
            save_url(cache_path, &raw_url);
            info!(tag = %tag, "remote rule-set not modified (304)");
            return Ok(false);
        }

        if status != StatusCode::OK {
            bail!("unexpected HTTP status {status} for remote rule-set '{tag}'");
        }

        let new_etag = reply
            .etag
            .as_ref()
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);
        let bytes = reply.body;

        validate_bytes(&bytes, &rs.format)
            .with_context(|| format!("decode remote rule-set '{tag}'"))?;
        write_atomic(cache_path, &bytes)?;
        save_url(cache_path, &raw_url);
        if let Some(etag) = new_etag {
            let _ = write_atomic(&etag_path, etag.as_bytes());
        } else {
            let _ = std::fs::remove_file(&etag_path);
        }
        info!(tag = %tag, bytes = bytes.len(), path = %cache_path.display(), "updated remote rule-set");
        return Ok(true);
    }

    bail!("redirect loop fetching remote rule-set '{tag}'")
}

/// Fetch one remote rule-set through `download_detour` (or routing rules /
/// direct) using [`DownloadRouter`], with ETag conditional GET, redirects,
/// decode validation, and atomic cache swap.
#[cfg(unix)]
pub async fn fetch_remote_rule_set_routed(
    config: &tokio::sync::RwLock<Arc<Config>>,
    router: &dyn DownloadRouter,
    rs: &RuleSetConfig,
    tag: &str,
    cache_path: &Path,
) -> Result<bool> {
    let raw_url = expand_tag(&rs.url, tag);
    let original_url = remote_rule_set_url(rs, tag)?;
    let mut current_url = original_url.clone();

    let etag_path = etag_sidecar_path(cache_path);
    let url_matches = cache_matches_url(cache_path, &raw_url);
    let saved_etag = if cache_path.is_file() && url_matches {
        std::fs::read_to_string(&etag_path)
            .ok()
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
    } else {
        None
    };

    let mut session = router.begin_session();

    for hop in 0..=MAX_REDIRECTS {
        let mut headers = http::HeaderMap::new();
        if let Some(ref etag) = saved_etag
            && let Ok(val) = etag.parse()
        {
            headers.insert(IF_NONE_MATCH, val);
        }
        let deadline = http_client::Deadline::from(tokio::time::Instant::now() + FETCH_TIMEOUT);
        let request = download_route::Request {
            url: &current_url,
            headers: &headers,
            wants_body: |status, _| status == StatusCode::OK,
            deadline,
            max_bytes: MAX_REMOTE_RULE_SET_BYTES,
            bootstrap: None,
        };
        let effective_detour: String = if !rs.download_detour.trim().is_empty() {
            rs.download_detour.clone()
        } else {
            let cfg = config.read().await;
            let client_tag = if !rs.http_client.trim().is_empty() {
                Some(rs.http_client.trim())
            } else {
                cfg.routing
                    .default_http_client
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
            };
            client_tag
                .and_then(|tag| cfg.http_clients.iter().find(|c| c.tag == tag))
                .and_then(|c| c.detour.as_deref())
                .unwrap_or("")
                .to_owned()
        };
        let (reply, _group, via) = session
            .fetch(
                Detour::parse(&effective_detour),
                "route.rule_set.download_detour",
                "rule_set",
                &request,
            )
            .await
            .map_err(|err| match err {
                download_route::Failed::Route(e) => {
                    anyhow::anyhow!("route remote rule-set '{tag}': {e}")
                }
                download_route::Failed::Stage(stage, via) => match via {
                    Some(v) => anyhow::anyhow!("fetch remote rule-set '{tag}' via {v}: {stage}"),
                    None => anyhow::anyhow!("fetch remote rule-set '{tag}': {stage}"),
                },
            })?;

        if http_client::followed_redirect(reply.status) {
            if hop == MAX_REDIRECTS {
                bail!("too many redirects fetching remote rule-set '{tag}'");
            }
            let loc = reply
                .location
                .as_ref()
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| anyhow::anyhow!("redirect missing Location header"))?;
            current_url = redirect_target(&original_url, &current_url, loc, tag)?;
            continue;
        }

        if reply.status == StatusCode::NOT_MODIFIED {
            save_url(cache_path, &raw_url);
            debug!(tag = %tag, "remote rule-set not modified (304)");
            return Ok(false);
        }

        if reply.status != StatusCode::OK {
            bail!(
                "unexpected HTTP status {} for remote rule-set '{tag}'",
                reply.status
            );
        }

        validate_bytes(&reply.body, &rs.format)
            .with_context(|| format!("decode remote rule-set '{tag}'"))?;
        write_atomic(cache_path, &reply.body)?;
        save_url(cache_path, &raw_url);
        if let Some(etag) = reply
            .etag
            .as_ref()
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let _ = write_atomic(&etag_path, etag.as_bytes());
        } else {
            let _ = std::fs::remove_file(&etag_path);
        }
        info!(
            tag = %tag,
            bytes = reply.body.len(),
            via = ?via.map(|v| v.to_string()),
            path = %cache_path.display(),
            "updated remote rule-set"
        );
        return Ok(true);
    }

    bail!("redirect loop fetching remote rule-set '{tag}'")
}

/// Outcome of a rule-set reload callback invoked by [`spawn_rule_set_updater`].
#[cfg(unix)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleSetReloadResult {
    /// Reload succeeded (or was a no-op); clear pending reload state.
    Applied,
    /// Reload was rejected (e.g. control plane busy / transient failure); retry on the next tick.
    Retry,
    /// Control plane channel closed; terminate the updater task.
    Closed,
}

/// Spawn the background rule-set updater task:
/// - Periodically refreshes `type: "remote"` rule-sets according to
///   `update_interval` (default 24h) via `download_detour` / routing rules.
/// - Watches `type: "local"` rule-set files for on-disk modification (`len`,
///   `mtime`) and invokes `on_reload(request_id, latest_cfg)` whenever any file
///   changes. Returning [`RuleSetReloadResult::Closed`] (or `true` from
///   `is_closed`) terminates the updater loop; returning
///   [`RuleSetReloadResult::Retry`] schedules a retry on the next tick.
#[cfg(unix)]
pub fn spawn_rule_set_updater<C, F, Fut>(
    config: Arc<tokio::sync::RwLock<Arc<Config>>>,
    router: SharedDownloadRouter,
    mut is_closed: C,
    mut on_reload: F,
) -> tokio::task::JoinHandle<()>
where
    C: FnMut() -> bool + Send + 'static,
    F: FnMut(u64, Config) -> Fut + Send + 'static,
    Fut: Future<Output = RuleSetReloadResult> + Send,
{
    tokio::spawn(async move {
        let mut last_remote_check: HashMap<String, Instant> = HashMap::new();
        let mut local_stamps: HashMap<PathBuf, (u64, Option<SystemTime>)> = HashMap::new();
        let mut pending_reload = false;
        let mut ticker = tokio::time::interval(UPDATER_TICK_INTERVAL);
        // First tick fires immediately; seed stamps without triggering a spurious reload.
        ticker.tick().await;
        {
            let cfg = Arc::clone(&*config.read().await);
            let data_dir = resolve_data_dir(&cfg);
            let now = Instant::now();
            let sys_now = SystemTime::now();
            for rs in &cfg.routing.rule_set {
                let tag = rs.tag.trim();
                if rs.kind.eq_ignore_ascii_case("remote") {
                    let cache_path = resolve_cache_path(rs, tag, &data_dir);
                    let interval =
                        parse_update_interval(&rs.update_interval).max(MIN_UPDATE_INTERVAL);
                    if let Some(age) = std::fs::metadata(&cache_path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|mtime| sys_now.duration_since(mtime).ok())
                        && age < interval
                    {
                        let seeded = now.checked_sub(age).unwrap_or(now);
                        last_remote_check.insert(tag.to_owned(), seeded);
                    }
                } else if rs.kind.eq_ignore_ascii_case("local") && !rs.path.trim().is_empty() {
                    let path = PathBuf::from(expand_tag(&rs.path, tag));
                    if let Some(stamp) = file_stamp(&path) {
                        local_stamps.insert(path, stamp);
                    }
                }
            }
        }

        loop {
            ticker.tick().await;
            if is_closed() {
                break;
            }
            let cfg = Arc::clone(&*config.read().await);
            if cfg.routing.rule_set.is_empty() {
                continue;
            }
            let data_dir = resolve_data_dir(&cfg);
            let now = Instant::now();
            let mut changed = false;

            for rs in &cfg.routing.rule_set {
                let tag = rs.tag.trim();
                if tag.is_empty() {
                    continue;
                }
                if rs.kind.eq_ignore_ascii_case("remote") {
                    let interval =
                        parse_update_interval(&rs.update_interval).max(MIN_UPDATE_INTERVAL);
                    let due = last_remote_check
                        .get(tag)
                        .is_none_or(|prev| now.saturating_duration_since(*prev) >= interval);
                    if !due {
                        continue;
                    }
                    last_remote_check.insert(tag.to_owned(), now);
                    let cache_path = resolve_cache_path(rs, tag, &data_dir);
                    match fetch_remote_rule_set_routed(
                        &config,
                        router.as_ref(),
                        rs,
                        tag,
                        &cache_path,
                    )
                    .await
                    {
                        Ok(true) => changed = true,
                        Ok(false) => {}
                        Err(err) => {
                            warn!(tag = %tag, error = %err, "scheduled remote rule-set refresh failed");
                        }
                    }
                } else if rs.kind.eq_ignore_ascii_case("local") && !rs.path.trim().is_empty() {
                    let path = PathBuf::from(expand_tag(&rs.path, tag));
                    let Some(stamp) = file_stamp(&path) else {
                        continue;
                    };
                    if let Some(prev) = local_stamps.get(&path)
                        && *prev != stamp
                    {
                        if let Err(err) = validate_file(&path, &rs.format) {
                            warn!(tag = %tag, path = %path.display(), error = %err, "modified local rule-set failed validation; keeping active rules");
                        } else {
                            info!(tag = %tag, path = %path.display(), "detected local rule-set update");
                            local_stamps.insert(path, stamp);
                            changed = true;
                        }
                    } else {
                        local_stamps.entry(path).or_insert(stamp);
                    }
                }
            }

            if changed || pending_reload {
                let latest_cfg = (*config.read().await).as_ref().clone();
                let request_id = RULE_SET_RELOAD_ID.fetch_add(1, Ordering::Relaxed);
                match on_reload(request_id, latest_cfg).await {
                    RuleSetReloadResult::Applied => pending_reload = false,
                    RuleSetReloadResult::Retry => pending_reload = true,
                    RuleSetReloadResult::Closed => break,
                }
            }
        }
    })
}

#[cfg(unix)]
fn file_stamp(path: &Path) -> Option<(u64, Option<SystemTime>)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()))
}

/// Parse a `sing-box` `update_interval` duration string (e.g. `"1d"`, `"24h"`,
/// `"12h30m"`, `"30m"`), defaulting to 24 hours when empty.
#[cfg_attr(not(unix), allow(dead_code))]
pub fn parse_update_interval(raw: &str) -> Duration {
    let s = raw.trim();
    if s.is_empty() {
        return DEFAULT_UPDATE_INTERVAL;
    }
    let mut total_secs: u64 = 0;
    let mut num: u64 = 0;
    let mut has_digits = false;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_digit() {
            num = num.saturating_mul(10).saturating_add(u64::from(b - b'0'));
            has_digits = true;
            i += 1;
            continue;
        }
        if !has_digits {
            return DEFAULT_UPDATE_INTERVAL;
        }
        let mult = match b {
            b'd' | b'D' => 86_400,
            b'h' | b'H' => 3_600,
            b'm' | b'M' => 60,
            b's' | b'S' => 1,
            _ => return DEFAULT_UPDATE_INTERVAL,
        };
        total_secs = total_secs.saturating_add(num.saturating_mul(mult));
        num = 0;
        has_digits = false;
        i += 1;
    }
    if has_digits {
        total_secs = total_secs.saturating_add(num);
    }
    if total_secs == 0 {
        DEFAULT_UPDATE_INTERVAL
    } else {
        Duration::from_secs(total_secs)
    }
}

/// The download URL of a remote rule set, with `{tag}` expanded.
pub fn remote_rule_set_url(rs: &RuleSetConfig, tag: &str) -> Result<url::Url> {
    let raw_url = expand_tag(&rs.url, tag);
    if raw_url.is_empty() {
        bail!("remote rule-set '{tag}' has an empty url");
    }
    url::Url::parse(&raw_url).with_context(|| format!("remote rule-set '{tag}' has an invalid url"))
}

fn expand_tag(raw: &str, tag: &str) -> String {
    raw.trim().replace("{tag}", tag)
}

fn sanitize_tag_filename(tag: &str) -> String {
    let sanitized: String = tag
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect();
    if sanitized.is_empty() || sanitized == "." || sanitized == ".." {
        "rule_set".to_owned()
    } else {
        sanitized
    }
}

fn resolve_data_dir(config: &Config) -> PathBuf {
    honk_config::paths::state_dir_for(&config.runtime().data_dir)
}

fn resolve_cache_path(rs: &RuleSetConfig, tag: &str, data_dir: &Path) -> PathBuf {
    if !rs.path.trim().is_empty() {
        return PathBuf::from(expand_tag(&rs.path, tag));
    }
    let ext = if rs.format.eq_ignore_ascii_case("source") {
        "json"
    } else {
        "srs"
    };
    data_dir
        .join("rule_sets")
        .join(format!("{}.{ext}", sanitize_tag_filename(tag)))
}

fn etag_sidecar_path(cache_path: &Path) -> PathBuf {
    let mut os = cache_path.as_os_str().to_os_string();
    os.push(".etag");
    PathBuf::from(os)
}

fn url_sidecar_path(cache_path: &Path) -> PathBuf {
    let mut os = cache_path.as_os_str().to_os_string();
    os.push(".url");
    PathBuf::from(os)
}

fn cache_matches_url(cache_path: &Path, raw_url: &str) -> bool {
    let url_path = url_sidecar_path(cache_path);
    match std::fs::read_to_string(&url_path) {
        // Releases before v0.1.0-beta.21 stored the URL itself.
        Ok(saved) => saved.trim() == sha256_hex(raw_url) || saved.trim() == raw_url,
        Err(_) => true,
    }
}

/// Records which URL the cache came from by hash: the URL may hold a token.
fn save_url(cache_path: &Path, raw_url: &str) {
    let _ = write_atomic(
        &url_sidecar_path(cache_path),
        sha256_hex(raw_url).as_bytes(),
    );
}

fn redirect_target(
    original: &url::Url,
    current: &url::Url,
    location: &str,
    tag: &str,
) -> Result<url::Url> {
    let next = current
        .join(location)
        .with_context(|| format!("remote rule-set '{tag}': invalid redirect Location"))?;
    if let Some(reason) = http_client::redirect_refusal(original, &next) {
        bail!("remote rule-set '{tag}' {reason}");
    }
    Ok(next)
}

fn validate_bytes(bytes: &[u8], format: &str) -> Result<()> {
    if format.eq_ignore_ascii_case("source") {
        let text = std::str::from_utf8(bytes).context("source rule-set is not valid UTF-8")?;
        SrsRuleSet::from_source_json(text)?;
        Ok(())
    } else if format.eq_ignore_ascii_case("binary") {
        SrsRuleSet::from_bytes(bytes)?;
        Ok(())
    } else {
        bail!("unsupported rule-set format '{format}' (expected 'binary' or 'source')")
    }
}

fn validate_file(path: &Path, format: &str) -> Result<()> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    validate_bytes(&bytes, format)
}

fn seed_from_initial_path(seed_path: &Path, cache_path: &Path, format: &str) -> Result<()> {
    let bytes = std::fs::read(seed_path)
        .with_context(|| format!("read initial_path {}", seed_path.display()))?;
    validate_bytes(&bytes, format)
        .with_context(|| format!("decode initial_path {}", seed_path.display()))?;
    write_atomic(cache_path, &bytes)
}

fn write_atomic(dest: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = dest.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create directory {}", parent.display()))?;
    }
    let mut tmp = dest.as_os_str().to_os_string();
    tmp.push(format!(".tmp.{}", std::process::id()));
    let tmp_path = PathBuf::from(tmp);
    // Left behind by an interrupted write; a link here must not be followed either.
    let _ = std::fs::remove_file(&tmp_path);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(&tmp_path)
        .and_then(|mut file| std::io::Write::write_all(&mut file, bytes))
        .and_then(|()| std::fs::rename(&tmp_path, dest))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp_path);
        })
        .with_context(|| format!("write {}", dest.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sing_box_update_intervals() {
        assert_eq!(parse_update_interval(""), DEFAULT_UPDATE_INTERVAL);
        assert_eq!(parse_update_interval("1d"), Duration::from_secs(86_400));
        assert_eq!(parse_update_interval("12h30m"), Duration::from_secs(45_000));
        assert_eq!(parse_update_interval("90s"), Duration::from_secs(90));
    }

    #[tokio::test]
    async fn initial_path_seeds_cache_without_network_and_rejects_mutual_exclusion() {
        let dir = tempfile::tempdir().expect("tempdir");
        let seed_srs = dir.path().join("seed-cn.srs");
        let srs_bytes = SrsRuleSet::from_source_json(
            r#"{ "version": 3, "rules": [{ "domain_suffix": ["cn"] }] }"#,
        )
        .expect("build srs")
        .to_bytes()
        .expect("encode srs");
        std::fs::write(&seed_srs, &srs_bytes).expect("write seed");

        let mut cfg = Config::default();
        cfg.runtime_mut().data_dir = dir.path().join("data").to_string_lossy().into_owned();
        cfg.routing.rule_set.push(RuleSetConfig {
            tag: "seed-cn".into(),
            kind: "remote".into(),
            format: "binary".into(),
            path: String::new(),
            initial_path: dir.path().join("{tag}.srs").to_string_lossy().into_owned(),
            url: "http://127.0.0.1:1/unreachable.srs".into(),
            download_detour: String::new(),
            update_interval: "1d".into(),
            rules: Vec::new(),
            ..Default::default()
        });

        prepare_remote_rule_sets(&mut cfg)
            .await
            .expect("initial_path should seed cache without hitting network");
        assert!(!cfg.routing.rule_set[0].path.is_empty());
        assert!(cfg.routing.rule_set[0].initial_path.is_empty());
        assert!(Path::new(&cfg.routing.rule_set[0].path).is_file());

        let loaded = honk_router::load_srs_rule_sets(&cfg.routing.rule_set).expect("load cache");
        assert!(loaded["seed-cn"].matches(&honk_router::srs::SrsMatchInput {
            domain: Some("www.gov.cn"),
            ..Default::default()
        }));

        // Mutual exclusion check
        let mut conflict = Config::default();
        conflict.routing.rule_set.push(RuleSetConfig {
            tag: "bad".into(),
            kind: "remote".into(),
            format: "binary".into(),
            path: "/tmp/a.srs".into(),
            initial_path: "/tmp/b.srs".into(),
            url: "https://example.com/a.srs".into(),
            ..Default::default()
        });
        assert!(prepare_remote_rule_sets(&mut conflict).await.is_err());
    }

    #[tokio::test]
    async fn remote_url_change_invalidates_cached_file_and_etag() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cache_path = dir.path().join("data").join("rule_sets").join("geo.srs");
        let srs_bytes = SrsRuleSet::from_source_json(
            r#"{ "version": 3, "rules": [{ "domain_suffix": ["cn"] }] }"#,
        )
        .expect("build srs")
        .to_bytes()
        .expect("encode srs");
        write_atomic(&cache_path, &srs_bytes).expect("write cache");
        write_atomic(
            &url_sidecar_path(&cache_path),
            b"https://old.example/geo.srs",
        )
        .expect("write url sidecar");
        write_atomic(&etag_sidecar_path(&cache_path), b"\"old-etag\"").expect("write etag sidecar");

        assert!(cache_matches_url(
            &cache_path,
            "https://old.example/geo.srs"
        ));
        assert!(!cache_matches_url(
            &cache_path,
            "https://new.example/geo.srs"
        ));

        let mut cfg = Config::default();
        cfg.runtime_mut().data_dir = dir.path().join("data").to_string_lossy().into_owned();
        cfg.routing.rule_set.push(RuleSetConfig {
            tag: "geo".into(),
            kind: "remote".into(),
            format: "binary".into(),
            path: String::new(),
            initial_path: String::new(),
            url: "http://127.0.0.1:1/new-geo.srs".into(),
            download_detour: String::new(),
            update_interval: "1d".into(),
            rules: Vec::new(),
            ..Default::default()
        });

        // Must NOT reuse the stale cache for the old URL; attempts fetch against
        // the new (unreachable) URL and clears the stale ETag sidecar.
        assert!(prepare_remote_rule_sets(&mut cfg).await.is_err());
        assert!(!etag_sidecar_path(&cache_path).exists());
    }

    #[test]
    fn the_cache_records_its_url_without_exposing_it() {
        let dir = tempfile::tempdir().expect("tempdir");
        let cache = dir.path().join("list.srs");
        let url = "https://lists.example/list.srs?token=private";
        save_url(&cache, url);
        let saved = std::fs::read_to_string(url_sidecar_path(&cache)).unwrap();
        assert!(!saved.contains("private"), "{saved}");
        assert!(cache_matches_url(&cache, url));
        assert!(!cache_matches_url(&cache, "https://lists.example/other"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = std::fs::metadata(url_sidecar_path(&cache))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn a_redirect_keeps_encryption_and_stays_off_private_addresses() {
        let original: url::Url = "https://lists.example/a?token=private".parse().unwrap();
        let next = |location| redirect_target(&original, &original, location, "geo");
        assert_eq!(
            next("https://cdn.example/a").unwrap().as_str(),
            "https://cdn.example/a"
        );
        for refused in ["http://lists.example/a", "https://192.168.1.1/a"] {
            let error = format!("{:#}", next(refused).unwrap_err());
            assert!(!error.contains("token"), "{error}");
        }
    }

    #[tokio::test]
    async fn a_redirect_never_shows_the_configured_url_or_its_credentials() {
        use tokio::io::{AsyncBufReadExt as _, AsyncWriteExt as _};
        const RULES: &str = r#"{"version":3,"rules":[{"domain_suffix":["example"]}]}"#;
        let origin = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let other = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = origin.local_addr().unwrap();
        let elsewhere = format!("http://{}/last", other.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let found = |location: &str| {
                format!("HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0")
            };
            let list = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{RULES}",
                RULES.len()
            );
            let mut heads = Vec::new();
            for (listener, answer) in [
                (&origin, format!("{}\r\n\r\n", found("/next"))),
                (&origin, format!("{}\r\n\r\n", found(&elsewhere))),
                (&other, list),
            ] {
                let (stream, _) = listener.accept().await.unwrap();
                let mut stream = tokio::io::BufReader::new(stream);
                let mut head = String::new();
                while !head.ends_with("\r\n\r\n") {
                    assert!(stream.read_line(&mut head).await.unwrap() > 0);
                }
                stream.write_all(answer.as_bytes()).await.unwrap();
                heads.push(head.to_lowercase());
            }
            heads
        });
        let dir = tempfile::tempdir().expect("tempdir");
        let rule_set = RuleSetConfig {
            tag: "geo".into(),
            kind: "remote".into(),
            format: "source".into(),
            url: format!("http://user:pass@{address}/geo.json?token=supersecret"),
            ..Default::default()
        };
        let cache = dir.path().join("geo.json");
        fetch_remote_rule_set(&http_client::Client::plain(), &rule_set, "geo", &cache)
            .await
            .unwrap();
        let heads = server.await.unwrap();
        assert!(heads[0].contains("authorization: basic"), "{}", heads[0]);
        for head in &heads[1..] {
            assert!(
                !head.contains("referer") && !head.contains("supersecret"),
                "{head}"
            );
        }
        assert!(!heads[2].contains("authorization"), "{}", heads[2]);
    }

    #[tokio::test(start_paused = true)]
    async fn a_silent_server_ends_the_download() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let dir = tempfile::tempdir().expect("tempdir");
        let rule_set = RuleSetConfig {
            tag: "geo".into(),
            kind: "remote".into(),
            format: "binary".into(),
            url: format!(
                "http://{}/geo.srs?token=private",
                listener.local_addr().unwrap()
            ),
            ..Default::default()
        };
        let error = tokio::time::timeout(
            FETCH_TIMEOUT * 4,
            fetch_remote_rule_set(
                &http_client::Client::plain(),
                &rule_set,
                "geo",
                &dir.path().join("geo.srs"),
            ),
        )
        .await
        .expect("the download gives up by itself")
        .unwrap_err();
        assert!(!format!("{error:#}").contains("token"), "{error:#}");
    }

    #[tokio::test]
    async fn large_chunked_remote_rule_set_fetches_and_validates() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

        let domains: Vec<String> = (0..10_000)
            .map(|i| format!("host-{i:05}.large-stream.example"))
            .collect();
        let payload = serde_json::json!({
            "version": 3,
            "rules": [{ "domain": domains }]
        })
        .to_string();
        assert!(payload.len() > 256 * 1024);

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let body = payload.clone();
        let server = tokio::spawn(async move {
            let (mut sock, _) = listener.accept().await.unwrap();
            let mut head = Vec::new();
            while !head.ends_with(b"\r\n\r\n") {
                head.push(sock.read_u8().await.unwrap());
            }
            sock.write_all(
                b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();
            for chunk in body.as_bytes().chunks(16 * 1024) {
                sock.write_all(format!("{:x}\r\n", chunk.len()).as_bytes())
                    .await
                    .unwrap();
                sock.write_all(chunk).await.unwrap();
                sock.write_all(b"\r\n").await.unwrap();
            }
            sock.write_all(b"0\r\n\r\n").await.unwrap();
        });

        let dir = tempfile::tempdir().expect("tempdir");
        let cache = dir.path().join("large.json");
        let rule_set = RuleSetConfig {
            tag: "large".into(),
            kind: "remote".into(),
            format: "source".into(),
            url: format!("http://{addr}/large.json"),
            ..Default::default()
        };
        assert!(
            fetch_remote_rule_set(&http_client::Client::plain(), &rule_set, "large", &cache)
                .await
                .unwrap()
        );
        assert_eq!(std::fs::read_to_string(&cache).unwrap(), payload);
        server.await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn remote_rule_set_https_fails_closed_on_untrusted_certificate() {
        use boring::pkey::PKey;
        use boring::ssl::{SslAcceptor, SslMethod};
        use boring::x509::X509;
        use tokio::io::AsyncReadExt as _;

        let params = rcgen::CertificateParams::new(vec!["127.0.0.1".to_owned()]).unwrap();
        let key = rcgen::KeyPair::generate().unwrap();
        let cert = params.self_signed(&key).unwrap();
        let mut acceptor = SslAcceptor::mozilla_intermediate(SslMethod::tls()).unwrap();
        acceptor
            .set_certificate(&X509::from_pem(cert.pem().as_bytes()).unwrap())
            .unwrap();
        acceptor
            .set_private_key(&PKey::private_key_from_pem(key.serialize_pem().as_bytes()).unwrap())
            .unwrap();
        let acceptor = std::sync::Arc::new(acceptor.build());

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            if let Ok(mut tls) = tokio_boring::accept(&acceptor, tcp).await {
                let mut byte = [0u8; 1];
                assert!(matches!(tls.read(&mut byte).await, Ok(0) | Err(_)));
            }
        });

        let dir = tempfile::tempdir().expect("tempdir");
        let cache = dir.path().join("tls.json");
        let rule_set = RuleSetConfig {
            tag: "tls".into(),
            kind: "remote".into(),
            format: "source".into(),
            url: format!("https://{addr}/tls.json?token=supersecret"),
            ..Default::default()
        };
        let err = fetch_remote_rule_set(
            &http_client::Client::new().unwrap(),
            &rule_set,
            "tls",
            &cache,
        )
        .await
        .unwrap_err();
        let text = format!("{err:#}");
        assert!(text.contains("TLS handshake failed"), "{text}");
        assert!(!text.contains("supersecret"), "{text}");
        assert!(!cache.exists());
        server.await.unwrap();
    }
}
