//! Cross-platform Clash API security, reload, mode/selector, delay/provider, and UI tests
//! (`pr3-plan-v3.md` §六). Runs on both Linux and Windows with zero Unix/eBPF fixtures.

use std::sync::Arc;

use honk_adapter::{InboundMeta, InboundRouter, TargetAddr};
use honk_clash_api::gateway::{ClashState, GatewayClashApiComponent, logs, router};
use honk_config::Config;
use honk_core::configuration::{ActivationFailure, ReloadRequester};
use honk_core::engine::EngineCore;
use serde_json::{Value, json};
use tokio::net::TcpListener;

async fn spawn_clash(
    cfg_val: &Value,
    config_path: Option<std::path::PathBuf>,
) -> (
    std::net::SocketAddr,
    Arc<EngineCore>,
    Arc<ClashState>,
    tokio::task::JoinHandle<()>,
) {
    let cfg = Config::from_json_str(&cfg_val.to_string()).unwrap();
    let engine = EngineCore::build_with_options(&cfg, None, None, None, false, None).unwrap();
    let (reload, mut reload_rx) = ReloadRequester::new(config_path.clone());
    let log_handle = logs::layer::<tracing_subscriber::Registry>().1;
    let comp = GatewayClashApiComponent::from_engine(&cfg, Arc::clone(&engine), reload, log_handle)
        .unwrap()
        .expect("clash api enabled");
    let state = Arc::clone(comp.state());

    if let Some(path) = config_path {
        let reload_engine = Arc::clone(&engine);
        tokio::spawn(async move {
            while let Some(answer) = reload_rx.recv().await {
                let outcome = async {
                    let raw =
                        std::fs::read_to_string(&path).map_err(|_| ActivationFailure::Rejected)?;
                    honk_adapter::refuse_placeholder(&raw)
                        .map_err(|_| ActivationFailure::Rejected)?;
                    let new_cfg = Config::from_file(path.to_str().unwrap())
                        .map_err(|_| ActivationFailure::Rejected)?;
                    match reload_engine.reload_config(new_cfg, Vec::new()).await {
                        Ok(honk_adapter::ReloadOutcome::CommittedDegraded { generation }) => {
                            Err(ActivationFailure::Degraded(generation))
                        }
                        Ok(other) => Ok(other),
                        Err(_) => Err(ActivationFailure::Rejected),
                    }
                }
                .await;
                let _ = answer.send(outcome);
            }
        });
    }

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = router(Arc::clone(&state));
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (addr, engine, state, server)
}

#[test]
fn anonymous_non_loopback_rejected() {
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "0.0.0.0:19090",
                "secret": ""
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let cfg = Config::from_json_str(&cfg_val.to_string()).unwrap();
    let engine = EngineCore::build_with_options(&cfg, None, None, None, false, None).unwrap();
    let (reload, _rx) = ReloadRequester::new(None);
    let log_handle = logs::layer::<tracing_subscriber::Registry>().1;
    let res = GatewayClashApiComponent::from_engine(&cfg, engine, reload, log_handle);
    assert!(
        res.is_err(),
        "anonymous non-loopback Clash controller must be rejected"
    );
}

#[tokio::test]
async fn secret_and_ws_origin() {
    let secret = "clash-secret-1234";
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": secret,
                "access_control_allow_origin": ["http://allowed.local"]
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (addr, _engine, _state, server) = spawn_clash(&cfg_val, None).await;
    let client = reqwest::Client::new();

    // Missing secret -> 401
    let unauth = client
        .get(format!("http://{addr}/version"))
        .send()
        .await
        .unwrap();
    assert_eq!(unauth.status(), reqwest::StatusCode::UNAUTHORIZED);

    // Wrong secret -> 401
    let bad = client
        .get(format!("http://{addr}/version"))
        .header("Authorization", "Bearer wrong")
        .send()
        .await
        .unwrap();
    assert_eq!(bad.status(), reqwest::StatusCode::UNAUTHORIZED);

    // Valid secret -> 200
    let ok = client
        .get(format!("http://{addr}/version"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), reqwest::StatusCode::OK);

    // WebSocket upgrade with disallowed Origin must be rejected (403).
    let ws_bad = client
        .get(format!("http://{addr}/traffic?token={secret}"))
        .header("Upgrade", "websocket")
        .header("Connection", "Upgrade")
        .header("Origin", "http://evil.example")
        .send()
        .await
        .unwrap();
    assert_eq!(ws_bad.status(), reqwest::StatusCode::FORBIDDEN);

    server.abort();
}

#[tokio::test]
async fn masked_reload_keeps_old_proxy() {
    let dir = tempfile::tempdir().unwrap();
    let config_path = dir.path().join("config.json");
    let secret = "clash-reload-secret-1234";
    let initial = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": secret
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    std::fs::write(
        &config_path,
        serde_json::to_string_pretty(&initial).unwrap(),
    )
    .unwrap();
    let (addr, engine, _state, server) = spawn_clash(&initial, Some(config_path.clone())).await;
    let client = reqwest::Client::new();

    // Replace disk file with masked secret placeholder -> PUT /configs must reject and keep active config.
    let mut masked = initial.clone();
    masked["experimental"]["clash_api"]["secret"] = json!("<redacted>");
    let masked_str = serde_json::to_string_pretty(&masked).unwrap();
    std::fs::write(&config_path, &masked_str).unwrap();

    let resp = client
        .put(format!("http://{addr}/configs"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        reqwest::StatusCode::BAD_REQUEST,
        "masked secret placeholder on disk must be rejected on PUT /configs"
    );
    // File was not overwritten by honk, and active engine still has original secret.
    assert_eq!(std::fs::read_to_string(&config_path).unwrap(), masked_str);
    assert_eq!(engine.view().config.experimental.clash_api.secret, secret);

    // Now write a valid updated config and verify empty-body PUT /configs succeeds.
    let mut valid = initial.clone();
    valid["log"] = json!({ "level": "debug" });
    std::fs::write(&config_path, serde_json::to_string_pretty(&valid).unwrap()).unwrap();
    let ok = client
        .put(format!("http://{addr}/configs"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    assert_eq!(ok.status(), reqwest::StatusCode::NO_CONTENT);
    assert_eq!(engine.view().config.log.effective_level(), "debug");

    server.abort();
}

#[tokio::test]
async fn mode_and_selector_roundtrip() {
    let secret = "clash-mode-secret-1234";
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": secret
            }
        },
        "outbounds": [
            { "type": "direct", "tag": "direct" },
            { "type": "block", "tag": "block" },
            { "type": "selector", "tag": "proxy", "outbounds": ["direct", "block"] }
        ],
        "route": { "final": "proxy" }
    });
    let (addr, engine, _state, server) = spawn_clash(&cfg_val, None).await;
    let client = reqwest::Client::new();

    // PATCH /configs mode -> global
    let patch = client
        .patch(format!("http://{addr}/configs"))
        .header("Authorization", format!("Bearer {secret}"))
        .json(&json!({ "mode": "global" }))
        .send()
        .await
        .unwrap();
    assert_eq!(patch.status(), reqwest::StatusCode::NO_CONTENT);

    let cfg: Value = client
        .get(format!("http://{addr}/configs"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(cfg["mode"], json!("Global"));

    // Switch back to rule and select `block` on `proxy` selector.
    client
        .patch(format!("http://{addr}/configs"))
        .header("Authorization", format!("Bearer {secret}"))
        .json(&json!({ "mode": "rule" }))
        .send()
        .await
        .unwrap();

    let put = client
        .put(format!("http://{addr}/proxies/proxy"))
        .header("Authorization", format!("Bearer {secret}"))
        .json(&json!({ "name": "block" }))
        .send()
        .await
        .unwrap();
    assert_eq!(put.status(), reqwest::StatusCode::NO_CONTENT);

    let router = engine.flow_router();
    let meta = InboundMeta {
        inbound_name: "test-in".into(),
        inbound_type: "mixed",
        protocol: "tcp",
        src_addr: "127.0.0.1:50002".parse().unwrap(),
        auth_user: None,
    };
    let err = router
        .open_tcp(&meta, &TargetAddr::Ip("127.0.0.1:80".parse().unwrap()))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);

    server.abort();
}

#[tokio::test]
async fn delay_provider_and_score() {
    let secret = "clash-delay-secret-1234";
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": secret
            }
        },
        "outbounds": [
            { "type": "direct", "tag": "direct" },
            { "type": "socks", "tag": "dead-node", "server": "127.0.0.1", "server_port": 1 },
            { "type": "selector", "tag": "proxy", "outbounds": ["direct", "dead-node"] }
        ],
        "route": { "final": "proxy" }
    });
    let (addr, _engine, _state, server) = spawn_clash(&cfg_val, None).await;
    let client = reqwest::Client::new();

    // Providers endpoint returns 200 JSON object.
    let providers: Value = client
        .get(format!("http://{addr}/providers/proxies"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(providers["providers"].is_object());

    // Stats/score endpoint returns structured score snapshot.
    let stats: Value = client
        .get(format!("http://{addr}/stats"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(stats["score"].is_object());

    // Delay probe against unreachable local port returns 503/504 failure (not 200).
    let delay = client
        .get(format!(
            "http://{addr}/proxies/dead-node/delay?url=http://127.0.0.1:1/&timeout=500"
        ))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    assert!(
        delay.status().is_server_error() || delay.status() == reqwest::StatusCode::REQUEST_TIMEOUT,
        "unreachable node delay must fail, got {}",
        delay.status()
    );

    server.abort();
}

#[tokio::test]
async fn ui_download_cleanup() {
    let dir = tempfile::tempdir().unwrap();
    let ui_dir = dir.path().join("ui");
    std::fs::create_dir(&ui_dir).unwrap();

    // Start a local HTTP server that returns a corrupt zip body.
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let zip_addr = listener.local_addr().unwrap();
    let zip_server = tokio::spawn(async move {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        if let Ok((mut sock, _)) = listener.accept().await {
            let mut req = [0u8; 512];
            let _ = sock.read(&mut req).await;
            let _ = sock
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 8\r\nConnection: close\r\n\r\nNOTAZIP!",
                )
                .await;
            let _ = sock.shutdown().await;
        }
    });

    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": "clash-ui-secret-1234",
                "external_ui": ui_dir.to_string_lossy(),
                "external_ui_download_url": format!("http://{zip_addr}/dist.zip"),
                "external_ui_download_detour": "direct"
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (_addr, _engine, state, server) = spawn_clash(&cfg_val, None).await;
    // Wait for the background download task to fetch the corrupt archive first,
    // then join it cleanly so temp-file cleanup finishes before we inspect `ui_dir`.
    tokio::time::timeout(std::time::Duration::from_secs(10), zip_server)
        .await
        .expect("UI download must connect to mock zip server")
        .unwrap();
    // Give the extractor a brief moment to fail and drop the temp file before stopping.
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    if let Some(mut task) = state.ui_download.lock().await.take() {
        let _ = task.stop_and_join().await;
    }
    server.abort();

    // Directory must have no leftover partial or temp archive files after corrupt download.
    assert!(
        std::fs::read_dir(&ui_dir).unwrap().next().is_none(),
        "corrupt UI download must leave ui directory empty with zero temp leftovers"
    );
}

#[tokio::test]
async fn start_fails_when_listener_port_occupied() {
    let occupied = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let occupied_addr = occupied.local_addr().unwrap();
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": occupied_addr.to_string(),
                "secret": ""
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let cfg = Config::from_json_str(&cfg_val.to_string()).unwrap();
    let engine = EngineCore::build_with_options(&cfg, None, None, None, false, None).unwrap();
    let (reload, _rx) = ReloadRequester::new(None);
    let log_handle = logs::layer::<tracing_subscriber::Registry>().1;
    let comp = GatewayClashApiComponent::from_engine(&cfg, engine, reload, log_handle)
        .unwrap()
        .expect("clash api enabled");
    let tracker = Arc::clone(&comp.state().connection_tracker);
    assert!(
        honk_adapter::Lifecycle::start(&comp, honk_adapter::StartStage::Start)
            .await
            .is_err(),
        "GatewayClashApiComponent::start must fail when its port is already bound"
    );
    assert!(!tracker.is_enabled());
}

#[tokio::test]
async fn patch_configs_rejects_non_string_mode() {
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": ""
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (addr, _engine, _state, server) = spawn_clash(&cfg_val, None).await;
    let client = reqwest::Client::new();

    for invalid in [json!(123), json!(null), json!(true), json!({})] {
        let resp = client
            .patch(format!("http://{addr}/configs"))
            .json(&json!({ "mode": invalid }))
            .send()
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            reqwest::StatusCode::BAD_REQUEST,
            "non-string mode {invalid} must return 400"
        );
    }

    server.abort();
}

#[tokio::test]
async fn put_global_maps_not_found_to_bad_request() {
    let cfg_val = json!({
        "experimental": {
            "clash_api": {
                "external_controller": "127.0.0.1:0",
                "secret": ""
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (addr, _engine, _state, server) = spawn_clash(&cfg_val, None).await;
    let client = reqwest::Client::new();

    let resp = client
        .put(format!("http://{addr}/proxies/GLOBAL"))
        .json(&json!({ "name": "nonexistent-proxy" }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        resp.status(),
        reqwest::StatusCode::BAD_REQUEST,
        "unknown GLOBAL selection must map ModeMutationError::NotFound to 400, not 503"
    );

    server.abort();
}
