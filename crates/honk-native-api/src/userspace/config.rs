//! The one configuration file this engine runs: reading, checking, editing, reloading.

use std::path::Path as FilePath;

use super::*;
use axum::body::Bytes;
use axum::extract::Path;
use axum::http::HeaderMap;
use honk_adapter::redact_config_text;
use honk_config::diagnostic::{DetailedDiagnostic, Severity};
use honk_dns::digest::digest;
use honk_provider::rule_set_remote::prepare_remote_rule_sets;
use serde::Deserialize;

/// The only source there is: this engine reads no includes.
const MAIN: &str = "main";

pub(super) const MAX_CONTENT_BYTES: usize = 8 * 1024 * 1024;
/// A document as a JSON string takes up to twice its size, but for control characters.
pub(super) const MAX_BODY_BYTES: usize = 2 * MAX_CONTENT_BYTES + 64 * 1024;

fn read(engine: &Engine) -> Result<String, Refusal> {
    std::fs::read_to_string(&engine.config_path).map_err(|error| {
        tracing::warn!(%error, "the configuration file could not be read");
        refuse(
            StatusCode::SERVICE_UNAVAILABLE,
            "the configuration file could not be read",
        )
    })
}

fn row(engine: &Engine, content: &str, anonymous: bool) -> Value {
    json!({
        "id": MAIN,
        "kind": "main",
        // A path names a local user.
        "path": (!anonymous).then(|| engine.config_path.display().to_string()),
        "content_sha256": digest(content.as_bytes()),
        "bytes": content.len(),
        "writable": engine.config_writable,
    })
}

pub(super) async fn metadata(
    State(engine): State<Arc<Engine>>,
    anonymous: Option<Extension<AnonymousCaller>>,
) -> Reply {
    let content = read(&engine)?;
    Ok(Json(json!({
        "generation_id": engine.generation_id(),
        "main_source_id": MAIN,
        "sources": [row(&engine, &content, anonymous.is_some())],
    })))
}

pub(super) async fn source(
    State(engine): State<Arc<Engine>>,
    Path(id): Path<String>,
    anonymous: Option<Extension<AnonymousCaller>>,
    mcp_secret: Option<Extension<McpSecretCaller>>,
) -> Reply {
    known(&id)?;
    let content = read(&engine)?;
    let anonymous = anonymous.is_some();
    let mut source = row(&engine, &content, anonymous);
    source["content"] = json!(if anonymous
        || (mcp_secret.is_some() && holds_api_secret(parse(&content).0.as_ref()))
    {
        redact_config_text(&content)
    } else {
        content
    });
    Ok(Json(source))
}

/// Whether the file declares a secret that opens more than the MCP path, or may do so.
/// Searching such a text for a patch target would tell the secret piece by piece.
fn holds_api_secret(config: Option<&Config>) -> bool {
    config.is_none_or(|config| {
        let apis = &config.experimental;
        !apis.native_api.secret.is_empty()
            || !apis.clash_api.secret.is_empty()
            || config.api_services().any(|api| !api.secret.is_empty())
    })
}

/// The MCP secret must not open the other APIs, neither now nor after a restart.
fn within_mcp_secret(current: &str, next: &Config) -> Result<(), Refusal> {
    let current = parse(current).0;
    if holds_api_secret(current.as_ref()) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "the file holds an API secret; editing it needs the Native API credential",
        ));
    }
    if current.is_some_and(|current| {
        current.experimental.native_api != next.experimental.native_api
            || current.experimental.clash_api != next.experimental.clash_api
            || current.services != next.services
    }) {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "changing the API or service settings needs the Native API credential",
        ));
    }
    Ok(())
}

fn known(id: &str) -> Result<(), Refusal> {
    if id == MAIN {
        Ok(())
    } else {
        Err(refuse(StatusCode::NOT_FOUND, "no such source"))
    }
}

fn checked_size(content: &str) -> Result<(), Refusal> {
    if content.len() > MAX_CONTENT_BYTES {
        return Err(refuse(
            StatusCode::PAYLOAD_TOO_LARGE,
            "the configuration is too large",
        ));
    }
    Ok(())
}

fn finding(level: &str, code: &str, message: &str) -> Value {
    json!({
        "level": level,
        "source_id": MAIN,
        "line": null,
        "column": null,
        "code": code,
        "message": message,
    })
}

fn parse(content: &str) -> (Option<Config>, Vec<Value>) {
    let mut diagnostics: Vec<DetailedDiagnostic> = Vec::new();
    let config = Config::from_json_str_with_detailed_diagnostics(content, &mut diagnostics).ok();
    let rows = diagnostics
        .iter()
        .map(|diagnostic| {
            let setting = diagnostic.setting.to_string();
            let mut row = finding(
                match diagnostic.severity {
                    Severity::Info => "info",
                    Severity::Warning => "warning",
                    Severity::Error => "error",
                },
                diagnostic.code,
                &if setting.is_empty() {
                    diagnostic.message.to_string()
                } else {
                    format!("{setting}: {}", diagnostic.message)
                },
            );
            row["line"] = json!(diagnostic.line);
            row["column"] = json!(diagnostic.byte_column);
            row
        })
        .collect();
    (config, rows)
}

#[derive(Deserialize)]
struct Candidate {
    #[serde(default)]
    id: Option<String>,
    content: String,
}

#[derive(Deserialize)]
struct ValidateBody {
    sources: Vec<Candidate>,
}

pub(super) async fn validate(State(engine): State<Arc<Engine>>, raw: Bytes) -> Reply {
    let ValidateBody { sources } = body(&raw)?;
    let Ok([candidate]) = <[Candidate; 1]>::try_from(sources) else {
        return Err(refuse(
            StatusCode::UNPROCESSABLE_ENTITY,
            "this engine runs exactly one source",
        ));
    };
    known(candidate.id.as_deref().unwrap_or(MAIN))?;
    checked_size(&candidate.content)?;
    let (config, mut diagnostics) = parse(&candidate.content);
    let mut valid = config.is_some();
    if let Some(config) = config {
        match engine.userspace.check(&config).await {
            Ok(true) => {}
            Ok(false) => diagnostics.push(finding(
                "warning",
                "rule-set-not-downloaded",
                "a remote rule_set was never downloaded, so the rules were not compiled",
            )),
            Err(error) => {
                valid = false;
                diagnostics.push(finding("error", "config-check", &format!("{error:#}")));
            }
        }
    }
    Ok(Json(json!({
        "valid": valid,
        "diagnostics": diagnostics,
        "validated_at": timestamp(SystemTime::now()),
    })))
}

fn applied(engine: &Engine, config: &Config) -> Value {
    json!({
        "applied": true,
        "generation_id": engine.generation_id(),
        "restart_required": engine.userspace.restart_sections(config),
    })
}

/// Downloads what `config` needs and does not have yet.
async fn prepare(config: &mut Config) -> Result<(), Refusal> {
    prepare_remote_rule_sets(config).await.map_err(|error| {
        // The cause may quote a URL with its token.
        tracing::warn!(
            error = format!("{error:#}"),
            "a remote rule_set is not available"
        );
        refuse(
            StatusCode::BAD_GATEWAY,
            &format!("{error}; the log has the cause"),
        )
    })
}

/// Runs the file as it is on disk now inside a daemon-owned mutation holding `config_lock`.
async fn reload_file(engine: &Arc<Engine>) -> Reply {
    let engine = Arc::clone(engine);
    let userspace = Arc::clone(&engine.userspace);
    userspace
        .run_daemon_mutation(async move {
            let _lock = Arc::clone(&engine.config_lock).lock_owned().await;
            let path = engine.config_path.to_string_lossy().into_owned();
            let mut config = Config::from_file(&path).map_err(|error| {
                refuse(
                    StatusCode::BAD_REQUEST,
                    &format!("config parse failed: {error}"),
                )
            })?;
            prepare(&mut config).await?;
            engine.userspace.reload(&config).await.map_err(|error| {
                refuse(
                    StatusCode::BAD_REQUEST,
                    &format!("reload failed: {error:#}"),
                )
            })?;
            Ok(Json(applied(&engine, &config)))
        })
        .await
        .unwrap_or_else(|_| {
            Err(refuse(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the change stopped before it was complete",
            ))
        })
}

pub(super) async fn reload(State(engine): State<Arc<Engine>>) -> Reply {
    reload_file(&engine).await
}

#[derive(Deserialize)]
struct ReloadBody {
    path: String,
}

pub(super) async fn reload_path(
    State(engine): State<Arc<Engine>>,
    raw: Bytes,
) -> Result<StatusCode, Refusal> {
    let ReloadBody { path } = body(&raw)?;
    let requested = std::fs::canonicalize(path).ok();
    if requested.is_none() || requested != std::fs::canonicalize(&engine.config_path).ok() {
        return Err(refuse(
            StatusCode::FORBIDDEN,
            "only the configuration file this process was started with can be reloaded",
        ));
    }
    reload_file(&engine).await.map(|_| StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct SourceBody {
    content: String,
}

pub(super) async fn replace_source(
    State(engine): State<Arc<Engine>>,
    Path(id): Path<String>,
    mcp_secret: Option<Extension<McpSecretCaller>>,
    headers: HeaderMap,
    raw: Bytes,
) -> Reply {
    known(&id)?;
    if !engine.config_writable {
        return Err(refuse(
            StatusCode::CONFLICT,
            "this configuration was merged from several files; edit those and restart",
        ));
    }
    let expected = headers
        .get(header::IF_MATCH)
        .and_then(|value| value.to_str().ok())
        .map(|value| value.trim().trim_matches('"').to_owned())
        .filter(|value| !value.is_empty())
        .ok_or_else(|| {
            refuse(
                StatusCode::PRECONDITION_REQUIRED,
                "If-Match must hold the content_sha256 this edit is based on",
            )
        })?;
    let SourceBody { content } = body(&raw)?;
    checked_size(&content)?;
    let engine = Arc::clone(&engine);
    let userspace = Arc::clone(&engine.userspace);
    userspace
        .run_daemon_mutation(async move {
            let _lock = Arc::clone(&engine.config_lock).lock_owned().await;
            unchanged(&engine, &expected)?;
            let (config, diagnostics) = parse(&content);
            let Some(mut config) = config else {
                return Err(Refusal(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    json!({
                        "error": "the configuration is not valid; nothing was changed",
                        "diagnostics": diagnostics,
                    }),
                ));
            };
            if mcp_secret.is_some() {
                within_mcp_secret(&read(&engine)?, &config)?;
            }
            prepare(&mut config).await?;
            commit(&engine, &content, &config, &expected).await
        })
        .await
        .unwrap_or_else(|_| {
            Err(refuse(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the change stopped before it was complete",
            ))
        })
}

fn unchanged(engine: &Engine, expected: &str) -> Result<(), Refusal> {
    if digest(read(engine)?.as_bytes()) == expected {
        Ok(())
    } else {
        Err(refuse(
            StatusCode::PRECONDITION_FAILED,
            "stale_revision: the file changed since it was read; read it again",
        ))
    }
}

/// Runs `config`, then puts `content` in place of the file. Either both happen or neither.
async fn commit(engine: &Engine, content: &str, config: &Config, expected: &str) -> Reply {
    let unwritable = |error: std::io::Error| {
        tracing::warn!(%error, "the configuration file could not be written");
        refuse(
            StatusCode::INTERNAL_SERVER_ERROR,
            "the configuration file could not be written; nothing was changed",
        )
    };
    // Through a symlink, so that the link survives.
    let path = std::fs::canonicalize(&engine.config_path).map_err(unwritable)?;
    let staged = Staged::write(&path, content).map_err(unwritable)?;
    unchanged(engine, expected)?;
    let previous = engine.userspace.loaded_config();
    engine.userspace.reload(config).await.map_err(|error| {
        refuse(
            StatusCode::UNPROCESSABLE_ENTITY,
            &format!("the configuration was refused; nothing was changed: {error:#}"),
        )
    })?;
    if let Err(error) = staged.replace(&path) {
        if let Err(error) = engine.userspace.reload(&previous).await {
            tracing::error!(
                error = format!("{error:#}"),
                "an edit that could not be saved stays active until the next reload"
            );
        }
        return Err(unwritable(error));
    }
    let mut result = applied(engine, config);
    result["content_sha256"] = json!(digest(content.as_bytes()));
    Ok(Json(result))
}

/// A new version of a file, next to it until it replaces it.
struct Staged(PathBuf);

impl Staged {
    fn write(path: &FilePath, content: &str) -> std::io::Result<Self> {
        use std::io::Write as _;

        let name = format!(".honk-{}.tmp", Uuid::new_v4());
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        // shortcut: on Windows the new file takes the access list of its directory, not that of
        // the old file; copy the list if someone restricts the file alone.
        let staged = Self(path.with_file_name(name));
        let mut file = options.open(&staged.0)?;
        file.write_all(content.as_bytes())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt as _;
            let old = std::fs::metadata(path)?;
            std::os::unix::fs::fchown(&file, Some(old.uid()), Some(old.gid()))?;
            file.set_permissions(old.permissions())?;
        }
        file.sync_all()?;
        Ok(staged)
    }

    fn replace(&self, path: &FilePath) -> std::io::Result<()> {
        std::fs::rename(&self.0, path)?;
        // The new file is in place whether or not this succeeds.
        #[cfg(unix)]
        if let Some(Err(error)) = path
            .parent()
            .map(|directory| std::fs::File::open(directory).and_then(|d| d.sync_all()))
        {
            tracing::warn!(%error, "a power loss may bring back the previous configuration file");
        }
        Ok(())
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        // Gone already once it replaced the file.
        let _ = std::fs::remove_file(&self.0);
    }
}
