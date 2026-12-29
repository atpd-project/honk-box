//! Cross-platform Native API security, edit, observation, and selector contract tests
//! (`pr3-plan-v3.md` §六). Runs on both Linux (`--no-default-features`) and Windows.

use std::sync::Arc;

use honk_adapter::{InboundMeta, InboundRouter, Lifecycle, StartStage, TargetAddr};
use honk_config::Config;
use honk_core::engine::EngineCore;
use honk_core::native_bridge::EngineLevel;
use honk_native_api::gateway::{NativeObservation, UnifiedNativeApiComponent};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

fn write_config(dir: &tempfile::TempDir, value: &Value) -> std::path::PathBuf {
    let path = dir.path().join("config.json");
    std::fs::write(&path, serde_json::to_string_pretty(value).unwrap()).unwrap();
    path
}

async fn start_native(
    dir: &tempfile::TempDir,
    value: &Value,
) -> (
    std::path::PathBuf,
    std::net::SocketAddr,
    Arc<EngineCore>,
    UnifiedNativeApiComponent,
) {
    let mut cfg_val = value.clone();
    if cfg_val["experimental"]["native_api"]["listen"].as_str() == Some("127.0.0.1:0") {
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        cfg_val["experimental"]["native_api"]["listen"] = json!(format!("127.0.0.1:{port}"));
    }
    let path = write_config(dir, &cfg_val);
    let cfg = Config::from_file(path.to_str().unwrap()).unwrap();
    let obs = Arc::new(NativeObservation::new_portable(&cfg));
    let engine = EngineCore::build_with_observation(
        &cfg,
        None,
        None,
        None,
        false,
        Some(dir.path()),
        Some(obs.core_observation()),
    )
    .unwrap();
    let comp = UnifiedNativeApiComponent::from_engine(
        &cfg,
        &path,
        true,
        Arc::clone(&engine),
        obs,
        None,
        EngineLevel::default(),
    )
    .unwrap()
    .expect("native api enabled");
    comp.start(StartStage::Start).await.unwrap();
    let addr = comp.local_addr().expect("bound addr");
    (path, addr, engine, comp)
}

#[tokio::test]
async fn anonymous_non_loopback_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let cfg_val = json!({
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "0.0.0.0:19081",
                "secret": "",
                "allow_anonymous_loopback": true
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let path = write_config(&dir, &cfg_val);
    let cfg = Config::from_file(path.to_str().unwrap()).unwrap();
    let obs = Arc::new(NativeObservation::new_portable(&cfg));
    let engine = EngineCore::build_with_observation(
        &cfg,
        None,
        None,
        None,
        false,
        Some(dir.path()),
        Some(obs.core_observation()),
    )
    .unwrap();
    let res = UnifiedNativeApiComponent::from_engine(
        &cfg,
        &path,
        true,
        engine,
        obs,
        None,
        EngineLevel::default(),
    );
    assert!(
        res.is_err(),
        "anonymous non-loopback native API listener must be rejected before bind"
    );
}

#[tokio::test]
async fn masked_edit_rejected_without_write() {
    let dir = tempfile::tempdir().unwrap();
    let secret = "super-secret-native-key-1234";
    let cfg_val = json!({
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "127.0.0.1:0",
                "secret": secret,
                "config_write": true
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (path, addr, _engine, comp) = start_native(&dir, &cfg_val).await;
    let before = std::fs::read_to_string(&path).unwrap();
    let client = reqwest::Client::new();

    // Fetch masked config source from real endpoint.
    let list: Value = client
        .get(format!("http://{addr}/api/v1/config"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let source_id = list["sources"][0]["id"].as_str().unwrap().to_owned();
    let src_resp = client
        .get(format!("http://{addr}/api/v1/config/sources/{source_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    assert!(
        src_resp.headers().get("etag").is_none(),
        "masked secret source must not emit a replaceable ETag"
    );
    let src_json: Value = src_resp.json().await.unwrap();
    let sha = src_json["content_sha256"].as_str().unwrap().to_owned();
    let masked_content = src_json["content"].as_str().unwrap().to_owned();
    assert!(
        !masked_content.contains(secret),
        "GET config source must mask listener secret"
    );

    // Attempt to write back the masked response verbatim -> must be rejected with zero disk write.
    let put_resp = client
        .put(format!("http://{addr}/api/v1/config/sources/{source_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .header("If-Match", format!("\"{sha}\""))
        .header("Content-Type", "application/json")
        .json(&json!({ "content": masked_content }))
        .send()
        .await
        .unwrap();
    assert_eq!(
        put_resp.status(),
        reqwest::StatusCode::BAD_REQUEST,
        "masked write-back must be rejected with 400 Bad Request, got {}",
        put_resp.status()
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        before,
        "disk file must remain untouched after masked write-back rejection"
    );
    comp.close().await.unwrap();
}

#[tokio::test]
async fn edit_replace_and_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let secret = "edit-replace-secret-1234";
    let editable_path = dir.path().join("editable.json");
    let editable_initial = json!({
        "route": {
            "rules": [{ "domain": ["initial.test"], "outbound": "direct" }]
        }
    });
    honk_platform::secure_fs::write_atomic(
        &editable_path,
        serde_json::to_string_pretty(&editable_initial)
            .unwrap()
            .as_bytes(),
        true,
    )
    .unwrap();
    let cfg_val = json!({
        "include": ["editable.json"],
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "127.0.0.1:0",
                "secret": secret,
                "config_write": true
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (path, addr, _engine, comp) = start_native(&dir, &cfg_val).await;
    let client = reqwest::Client::new();

    let list: Value = client
        .get(format!("http://{addr}/api/v1/config"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let editable_src = list["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| {
            s["path"]
                .as_str()
                .is_some_and(|p| p.ends_with("editable.json"))
        })
        .expect("editable.json source entry");
    let source_id = editable_src["id"].as_str().unwrap().to_owned();
    let src_resp = client
        .get(format!("http://{addr}/api/v1/config/sources/{source_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    let etag = src_resp
        .headers()
        .get("etag")
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();

    let updated = json!({
        "route": {
            "rules": [{ "domain": ["updated.test"], "outbound": "direct" }]
        }
    });
    let put_resp = client
        .put(format!("http://{addr}/api/v1/config/sources/{source_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .header("If-Match", etag)
        .header("Content-Type", "application/json")
        .json(&json!({ "content": serde_json::to_string_pretty(&updated).unwrap() }))
        .send()
        .await
        .unwrap();
    let status = put_resp.status();
    let body_text = put_resp.text().await.unwrap();
    assert!(
        status.is_success(),
        "valid edit must succeed, got {status}: {body_text}"
    );
    let op: Value = serde_json::from_str(&body_text).unwrap();
    let op_id = op["operation_id"].as_str().unwrap();

    // Wait for operation terminal completion.
    let mut final_state = String::new();
    for _ in 0..50 {
        let status: Value = client
            .get(format!("http://{addr}/api/v1/operations/{op_id}"))
            .header("Authorization", format!("Bearer {secret}"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        final_state = status["status"].as_str().unwrap_or("").to_owned();
        if matches!(final_state.as_str(), "succeeded" | "failed" | "rejected") {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert_eq!(final_state, "succeeded");

    // Reopen config from disk with include expansion and confirm updated content survived.
    let reopened = Config::from_json_file_with_sources(
        &path,
        &std::collections::HashMap::new(),
        honk_config::sources::SourceLimits::default(),
        &mut Vec::new(),
    )
    .unwrap()
    .config;
    assert_eq!(reopened.routing.rules.len(), 1);
    assert!(
        std::fs::read_to_string(&editable_path)
            .unwrap()
            .contains("updated.test")
    );
    comp.close().await.unwrap();
}

#[tokio::test]
async fn userspace_flow_dns_events() {
    let dir = tempfile::tempdir().unwrap();
    let secret = "flow-observe-secret-1234";
    let cfg_val = json!({
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "127.0.0.1:0",
                "secret": secret,
                "record_flows": true,
                "record_dns_log": true
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (_path, addr, engine, comp) = start_native(&dir, &cfg_val).await;
    let client = reqwest::Client::new();

    // Activate flow recording through the real HTTP runtime settings endpoint
    // (default RecorderMode::Auto stays paused until demand or explicit `on`).
    let patch_resp = client
        .patch(format!("http://{addr}/api/v1/runtime/settings"))
        .header("Authorization", format!("Bearer {secret}"))
        .json(&json!({ "record_flows": "on" }))
        .send()
        .await
        .unwrap();
    assert!(
        patch_resp.status().is_success(),
        "PATCH /api/v1/runtime/settings must succeed, got {}",
        patch_resp.status()
    );

    // Start a real loopback TCP echo peer and drive a flow through FlowRouter.
    let echo_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let echo_addr = echo_listener.local_addr().unwrap();
    let echo_task = tokio::spawn(async move {
        let (mut sock, _) = echo_listener.accept().await.unwrap();
        let mut buf = [0u8; 16];
        let n = sock.read(&mut buf).await.unwrap();
        sock.write_all(&buf[..n]).await.unwrap();
        let _ = sock.shutdown().await;
    });

    let router = engine.flow_router();
    let meta = InboundMeta {
        inbound_name: "test-in".into(),
        inbound_type: "mixed",
        protocol: "tcp",
        src_addr: "127.0.0.1:50000".parse().unwrap(),
        auth_user: None,
    };
    let mut stream = router
        .open_tcp(&meta, &TargetAddr::Ip(echo_addr))
        .await
        .unwrap();
    stream.write_all(b"ping").await.unwrap();
    let mut reply = [0u8; 4];
    stream.read_exact(&mut reply).await.unwrap();
    assert_eq!(&reply, b"ping");
    let _ = stream.shutdown().await;
    drop(stream);
    echo_task.await.unwrap();

    // Query /api/v1/flows and /api/v1/flows/{id} through real HTTP listener.
    let flows: Value = client
        .get(format!("http://{addr}/api/v1/flows"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let items = flows["flows"].as_array().expect("flows array");
    assert!(!items.is_empty(), "userspace TCP flow must be recorded");
    let flow_id = items[0]["id"].as_str().unwrap();

    let detail: Value = client
        .get(format!("http://{addr}/api/v1/flows/{flow_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(detail["id"], json!(flow_id));
    comp.close().await.unwrap();
}

#[tokio::test]
async fn selector_changes_egress() {
    let dir = tempfile::tempdir().unwrap();
    let secret = "selector-egress-secret-1234";
    let cfg_val = json!({
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "127.0.0.1:0",
                "secret": secret
            }
        },
        "outbounds": [
            { "type": "direct", "tag": "direct" },
            { "type": "block", "tag": "block" },
            { "type": "selector", "tag": "egress", "outbounds": ["direct", "block"] }
        ],
        "route": { "final": "egress" }
    });
    let (_path, addr, engine, comp) = start_native(&dir, &cfg_val).await;
    let client = reqwest::Client::new();

    // Find group_id and member_id for `block`.
    let groups: Value = client
        .get(format!("http://{addr}/api/v1/groups?detail=full"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let group = groups
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["name"] == "egress")
        .expect("egress group");
    let group_id = group["id"].as_str().unwrap().to_owned();
    let block_id = group["members"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["name"] == "block")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();

    // Switch selector to `block` via Native API.
    let put = client
        .put(format!("http://{addr}/api/v1/groups/{group_id}/selection"))
        .header("Authorization", format!("Bearer {secret}"))
        .json(&json!({ "member_id": block_id, "network": "both" }))
        .send()
        .await
        .unwrap();
    assert_eq!(put.status(), reqwest::StatusCode::OK);

    // Next connection through FlowRouter must now be blocked!
    let router = engine.flow_router();
    let meta = InboundMeta {
        inbound_name: "test-in".into(),
        inbound_type: "mixed",
        protocol: "tcp",
        src_addr: "127.0.0.1:50001".parse().unwrap(),
        auth_user: None,
    };
    let err = router
        .open_tcp(&meta, &TargetAddr::Ip("127.0.0.1:80".parse().unwrap()))
        .await
        .unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);

    comp.close().await.unwrap();
}

#[cfg(windows)]
#[tokio::test]
async fn ntfs_edit_dacl() {
    let dir = tempfile::tempdir().unwrap();
    let secret = "win-dacl-secret-1234";
    let editable_path = dir.path().join("editable.json");
    let editable_initial = serde_json::to_string_pretty(&json!({
        "route": {
            "rules": [{ "domain": ["initial-ntfs.test"], "outbound": "direct" }]
        }
    }))
    .unwrap();
    honk_platform::secure_fs::write_atomic(&editable_path, editable_initial.as_bytes(), true)
        .unwrap();
    let cfg_val = json!({
        "include": ["editable.json"],
        "experimental": {
            "native_api": {
                "enabled": true,
                "listen": "127.0.0.1:0",
                "secret": secret,
                "config_write": true
            }
        },
        "outbounds": [{ "type": "direct", "tag": "direct" }],
        "route": { "final": "direct" }
    });
    let (_path, addr, _engine, comp) = start_native(&dir, &cfg_val).await;

    let client = reqwest::Client::new();
    let list: Value = client
        .get(format!("http://{addr}/api/v1/config"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let editable_src = list["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| {
            s["path"]
                .as_str()
                .is_some_and(|p| p.ends_with("editable.json"))
        })
        .expect("editable.json source entry");
    let source_id = editable_src["id"].as_str().unwrap().to_owned();
    let src_resp = client
        .get(format!("http://{addr}/api/v1/config/sources/{source_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .send()
        .await
        .unwrap();
    let etag = src_resp
        .headers()
        .get("etag")
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();

    let updated = json!({
        "route": {
            "rules": [{ "domain": ["updated-ntfs.test"], "outbound": "direct" }]
        }
    });
    let put_resp = client
        .put(format!("http://{addr}/api/v1/config/sources/{source_id}"))
        .header("Authorization", format!("Bearer {secret}"))
        .header("If-Match", etag)
        .header("Content-Type", "application/json")
        .json(&json!({ "content": serde_json::to_string_pretty(&updated).unwrap() }))
        .send()
        .await
        .unwrap();
    let status = put_resp.status();
    let body_text = put_resp.text().await.unwrap();
    assert!(
        status.is_success(),
        "NTFS valid edit must succeed, got {status}: {body_text}"
    );
    let op: Value = serde_json::from_str(&body_text).unwrap();
    let op_id = op["operation_id"].as_str().unwrap();
    for _ in 0..50 {
        let status: Value = client
            .get(format!("http://{addr}/api/v1/operations/{op_id}"))
            .header("Authorization", format!("Bearer {secret}"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        if status["status"].as_str() == Some("succeeded") {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    // Replaced file must remain a non-reparse private file with protected DACL.
    honk_platform::secure_fs::validate_private_file(&editable_path)
        .expect("NTFS edited config file must retain hardened private DACL");
    comp.close().await.unwrap();
}
