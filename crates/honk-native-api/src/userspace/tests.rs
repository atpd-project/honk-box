use super::*;
use tower::ServiceExt as _;

#[tokio::test]
async fn userspace_native_api_serves_health_runtime_and_mcp() {
    let cfg = Config::from_json_str(
        r#"{
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": {
                "native_api": { "enabled": true, "listen": "127.0.0.1:18080" }
            },
            "services": [{
                "type": "mcp",
                "tag": "mcp-ro",
                "path": "/mcp",
                "read_only": true
            }]
        }"#,
    )
    .expect("parse config");
    let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/rule-sets")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/rule-sets/missing/refresh")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    let mcp_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": { "name": "get_status", "arguments": {} }
    });
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/mcp")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(mcp_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
}

/// The entry must not just leave the list while the connection stays open.
#[tokio::test]
async fn deleting_a_connection_closes_it() {
    use honk_adapter::{InboundMeta, InboundRouter, TargetAddr};
    use tokio::io::AsyncReadExt;

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let target = TargetAddr::Ip(listener.local_addr().unwrap());
    let cfg = Config::from_json_str(
        r#"{
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": {
                "native_api": { "enabled": true, "listen": "127.0.0.1:18080" }
            }
        }"#,
    )
    .expect("parse config");
    let userspace = Arc::new(UserspaceRouter::from_config(&cfg, None, None).expect("router"));
    let path = std::path::Path::new("running.json");
    let comp = UserspaceNativeApiComponent::from_config(&cfg, path, true, Arc::clone(&userspace))
        .expect("component");
    let tracker = userspace.connection_tracker();
    tracker.enable();
    let meta = InboundMeta {
        inbound_name: "tun".into(),
        inbound_type: "tun",
        protocol: "tun",
        auth_user: None,
        src_addr: "127.0.0.1:50000".parse().unwrap(),
    };
    let mut stream = userspace.open_tcp(&meta, &target).await.unwrap();
    let (mut server, _) = listener.accept().await.unwrap();
    let relay = tokio::spawn(async move { stream.read_u8().await });
    let id = tracker.snapshot().remove(0).id;

    let response = control::close_connection(
        State(Arc::clone(&comp.listeners[0].1.engine)),
        axum::extract::Path(id),
    )
    .await;
    assert!(matches!(response, Ok(StatusCode::NO_CONTENT)));
    assert!(relay.await.unwrap().is_err());
    assert_eq!(server.read(&mut [0]).await.unwrap(), 0);
}

const NATIVE: &str = "native-only-secret";
const MCP: &str = "mcp-only-secret";

fn app(native: Value, mcp_secret: &str) -> Router {
    let cfg = Config::from_json_str(
        &json!({
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": { "native_api": native },
            "services": [{
                "type": "mcp", "enabled": true, "path": "/mcp",
                "listen": if native["enabled"] == true { "" } else { "127.0.0.1:18081" },
                "secret": mcp_secret
            }]
        })
        .to_string(),
    )
    .expect("parse config");
    let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
    app
}

fn apps(cfg: &Config) -> Vec<Router> {
    let userspace = Arc::new(UserspaceRouter::from_config(cfg, None, None).expect("router"));
    let path = std::path::Path::new("running.json");
    UserspaceNativeApiComponent::from_config(cfg, path, true, userspace)
        .expect("component")
        .listeners
        .iter()
        .map(|(_, state)| build_router(Arc::clone(state)))
        .collect()
}

#[tokio::test]
async fn mcp_with_its_own_address_is_absent_from_the_native_one() {
    let cfg = Config::from_json_str(
        &json!({
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": { "native_api": {
                "enabled": true, "listen": "0.0.0.0:18080", "secret": NATIVE
            } },
            "services": [{ "type": "mcp", "listen": "127.0.0.1:18081" }]
        })
        .to_string(),
    )
    .expect("parse config");
    let [native, mcp]: [Router; 2] = apps(&cfg).try_into().expect("two listeners");
    let bearer = format!("Bearer {NATIVE}");
    let headers = [("authorization", bearer.as_str())];
    for (app, path, expected) in [
        (&native, "/mcp", StatusCode::NOT_FOUND),
        (&native, "/api/v1/health", StatusCode::OK),
        (&mcp, "/mcp", StatusCode::OK),
        (&mcp, "/api/v1/health", StatusCode::NOT_FOUND),
    ] {
        assert_eq!(call(app, path, &headers).await.0, expected, "{path}");
    }
}

#[tokio::test]
async fn rule_set_sources_are_hidden_from_anonymous_callers() {
    let load = |secret: &str| {
        let mut cfg = Config::from_json_str(
            &json!({
                "outbounds": [{ "tag": "direct", "type": "direct" }],
                "route": { "final": "direct" },
                "experimental": { "native_api": {
                    "enabled": true, "listen": "127.0.0.1:18080", "secret": secret
                } }
            })
            .to_string(),
        )
        .expect("parse config");
        cfg.routing
            .rule_set
            .push(honk_config::routing::RuleSetConfig {
                tag: "ads".into(),
                // Loads nothing, so the router needs neither source.
                kind: "inline".into(),
                url: "https://sub.example/list?token=MARK".into(),
                path: "/home/MARK/ads.srs".into(),
                ..Default::default()
            });
        let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
        app
    };
    let (status, body) = call(&load(""), "/api/v1/rule-sets", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["rule_sets"][0]["tag"], "ads");
    assert!(!body.to_string().contains("MARK"), "{body}");

    let bearer = format!("Bearer {NATIVE}");
    let headers = [("authorization", bearer.as_str())];
    let (_, body) = call(&load(NATIVE), "/api/v1/rule-sets", &headers).await;
    assert!(body.to_string().contains("token=MARK"), "{body}");
}

#[tokio::test]
async fn reload_refuses_any_file_but_the_running_one() {
    let dir = tempfile::tempdir().unwrap();
    let text = json!({
        "outbounds": [{ "tag": "direct", "type": "direct" }],
        "route": { "final": "direct" },
        "experimental": { "native_api": {
            "enabled": true, "listen": "127.0.0.1:18080", "secret": NATIVE
        } }
    })
    .to_string();
    let running = dir.path().join("running.json");
    let other = dir.path().join("other.json");
    std::fs::write(&running, &text).unwrap();
    std::fs::write(&other, &text).unwrap();
    let cfg = Config::from_json_str(&text).unwrap();
    let userspace = Arc::new(UserspaceRouter::from_config(&cfg, None, None).unwrap());
    let component =
        UserspaceNativeApiComponent::from_config(&cfg, &running, true, userspace).unwrap();
    let app = build_router(Arc::clone(&component.listeners[0].1));
    for (path, expected) in [
        (&running, StatusCode::NO_CONTENT),
        (&other, StatusCode::FORBIDDEN),
        (&dir.path().join("missing.json"), StatusCode::FORBIDDEN),
    ] {
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/reload")
            .header("authorization", format!("Bearer {NATIVE}"))
            .body(axum::body::Body::from(json!({ "path": path }).to_string()))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected, "{}", path.display());
    }
    std::fs::write(
        &running,
        text.replace(r#""final":"direct""#, r#""final":"typo""#),
    )
    .unwrap();
    let request = Request::builder()
        .method("POST")
        .uri("/api/v1/reload")
        .header("authorization", format!("Bearer {NATIVE}"))
        .body(axum::body::Body::from(
            json!({ "path": running }).to_string(),
        ))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn only_configured_origins_may_read_replies() {
    let app = app(
        json!({
            "enabled": true, "listen": "127.0.0.1:18080", "secret": NATIVE,
            "allow_origins": ["https://panel.example"]
        }),
        "",
    );
    for (origin, allowed) in [
        ("https://panel.example", true),
        ("https://site.example", false),
    ] {
        let request = Request::builder()
            .method("OPTIONS")
            .uri("/api/v1/health")
            .header("origin", origin)
            .header("access-control-request-method", "GET")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let header = response.headers().get("access-control-allow-origin");
        assert_eq!(header.is_some(), allowed, "{origin}");
    }
}

async fn call(app: &Router, path: &str, headers: &[(&str, &str)]) -> (StatusCode, Value) {
    let mut request = Request::builder().uri(path);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let body = if path == "/mcp" {
        request = request.method("POST");
        json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": "select_group_node", "arguments": { "group_id": "missing", "member_id": "x" } }
        })
        .to_string()
    } else {
        String::new()
    };
    let request = request.body(axum::body::Body::from(body)).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn each_secret_opens_only_its_own_paths() {
    const API: &str = "/api/v1/health";
    let ok = StatusCode::OK;
    let denied = StatusCode::UNAUTHORIZED;
    let absent = StatusCode::NOT_FOUND;
    let on =
        |secret: &str| json!({ "enabled": true, "listen": "127.0.0.1:18080", "secret": secret });
    let explicit =
        json!({ "enabled": true, "listen": "127.0.0.1:18080", "allow_anonymous_loopback": true });
    let lan = json!({ "enabled": true, "listen": "0.0.0.0:18080" });
    let password = json!({ "enabled": true, "listen": "127.0.0.1:18080", "password_auth": true });
    // (native API, MCP secret) and the status for (path, no / native / MCP / wrong bearer).
    for (native, mcp, path, expected) in [
        (on(NATIVE), MCP, "/mcp", [denied, ok, ok, denied]),
        (on(NATIVE), MCP, API, [denied, ok, denied, denied]),
        (on(NATIVE), "", "/mcp", [denied, ok, denied, denied]),
        (on(NATIVE), "", API, [denied, ok, denied, denied]),
        (on(""), MCP, "/mcp", [denied, denied, ok, denied]),
        (on(""), MCP, API, [denied, denied, denied, denied]),
        (on(""), "", "/mcp", [ok, denied, denied, denied]),
        (
            json!({ "secret": NATIVE }),
            "",
            "/mcp",
            [denied, ok, denied, denied],
        ),
        (explicit.clone(), MCP, "/mcp", [denied, denied, ok, denied]),
        (explicit.clone(), MCP, API, [ok, denied, denied, denied]),
        (lan.clone(), "", API, [denied, denied, denied, denied]),
        (password.clone(), "", API, [denied, denied, denied, denied]),
        (json!({}), MCP, "/mcp", [denied, denied, ok, denied]),
        (json!({}), MCP, API, [denied, denied, denied, denied]),
        (json!({}), "", API, [absent, denied, denied, denied]),
    ] {
        let app = app(native.clone(), mcp);
        for (token, expected) in ["", NATIVE, MCP, "wrong"].into_iter().zip(expected) {
            let bearer = format!("Bearer {token}");
            let headers: &[(&str, &str)] = if token.is_empty() {
                &[]
            } else {
                &[("authorization", &bearer)]
            };
            let (status, _) = call(&app, path, headers).await;
            assert_eq!(
                status, expected,
                "{native} mcp={mcp:?} {path} token={token:?}"
            );
        }
    }
}

#[tokio::test]
async fn web_pages_cannot_use_a_listener_that_needs_no_credential() {
    let app = app(
        json!({
            "enabled": true, "listen": "127.0.0.1:18080",
            "allow_origins": ["https://panel.example"], "allowed_hosts": ["honk.example:18080"]
        }),
        "",
    );
    let own = ("host", "127.0.0.1:18080");
    for path in ["/mcp", "/api/v1/health"] {
        for (headers, expected) in [
            (vec![own], StatusCode::OK),
            (
                vec![own, ("origin", "http://127.0.0.1:18080")],
                StatusCode::OK,
            ),
            (
                vec![own, ("origin", "https://panel.example")],
                StatusCode::OK,
            ),
            (vec![("host", "honk.example:18080")], StatusCode::OK),
            (
                vec![own, ("origin", "https://site.example")],
                StatusCode::FORBIDDEN,
            ),
            (
                vec![own, ("origin", "http://127.0.0.1:8000")],
                StatusCode::FORBIDDEN,
            ),
            (vec![own, ("origin", "null")], StatusCode::FORBIDDEN),
            (vec![("host", "site.example:18080")], StatusCode::FORBIDDEN),
            (
                vec![
                    ("host", "site.example:18080"),
                    ("origin", "http://site.example:18080"),
                ],
                StatusCode::FORBIDDEN,
            ),
        ] {
            let (status, _) = call(&app, path, &headers).await;
            assert_eq!(status, expected, "{path} {headers:?}");
        }
    }
}

#[tokio::test]
async fn tailscale_names_reach_a_listener_that_allows_tailscale() {
    for (allowed, expected) in [(true, StatusCode::OK), (false, StatusCode::FORBIDDEN)] {
        let app = app(
            json!({ "enabled": true, "listen": "127.0.0.1:18080", "allow_tailscale": allowed }),
            "",
        );
        for host in ["pc.tail1234.ts.net:18080", "pc:18080"] {
            let (status, _) = call(&app, "/api/v1/health", &[("host", host)]).await;
            assert_eq!(status, expected, "{host}");
        }
    }
}

#[tokio::test]
async fn failed_mcp_tools_are_marked_as_errors() {
    let app_authed = app(
        json!({ "enabled": true, "listen": "127.0.0.1:18080", "secret": NATIVE }),
        "",
    );
    let auth_header = format!("Bearer {NATIVE}");
    let (status, reply) = call(&app_authed, "/mcp", &[("authorization", &auth_header)]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reply["result"]["isError"], true, "{reply}");

    // Anonymous callers cannot invoke write tools via MCP even when mcp.read_only is false.
    let anon_app = app(json!({}), "");
    let (anon_status, anon_reply) = call(&anon_app, "/mcp", &[]).await;
    assert_eq!(anon_status, StatusCode::OK);
    assert_eq!(anon_reply["result"]["isError"], true, "{anon_reply}");
    assert!(
        anon_reply.to_string().contains("disabled for anonymous"),
        "{anon_reply}"
    );
}

#[tokio::test]
async fn deny_public_refuses_public_peers_even_with_the_secret() {
    let app = app(
        json!({ "enabled": true, "listen": "0.0.0.0:18080", "secret": NATIVE, "deny_public": true }),
        "",
    );
    // `deny_public` defaults to true on an MCP service that runs alone.
    let alone = self::app(json!({}), MCP);
    for (app, path, secret, peer, expected) in [
        (
            &app,
            "/api/v1/health",
            NATIVE,
            "192.168.1.2:5000",
            StatusCode::OK,
        ),
        (
            &app,
            "/api/v1/health",
            NATIVE,
            "203.0.113.9:5000",
            StatusCode::FORBIDDEN,
        ),
        (
            &alone,
            "/missing",
            MCP,
            "192.168.1.2:5000",
            StatusCode::UNAUTHORIZED,
        ),
        (
            &alone,
            "/missing",
            MCP,
            "203.0.113.9:5000",
            StatusCode::FORBIDDEN,
        ),
    ] {
        let request = Request::builder()
            .uri(path)
            .header("authorization", format!("Bearer {secret}"))
            .extension(ConnectInfo(peer.parse::<SocketAddr>().unwrap()))
            .body(axum::body::Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected, "{peer}");
    }
}

#[tokio::test]
async fn a_peer_is_limited_in_connections_and_guesses() {
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    let cfg = Config::from_json_str(
        r#"{
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": {
                "native_api": { "enabled": true, "secret": "long-enough-secret" }
            }
        }"#,
    )
    .expect("parse config");
    let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(serve(listener, app));
    let get = async |secret: String| {
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        let request = format!(
            "GET /api/v1/health HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nAuthorization: Bearer {secret}\r\n\r\n"
        );
        let _ = stream.write_all(request.as_bytes()).await;
        let mut reply = String::new();
        let _ = stream.read_to_string(&mut reply).await;
        reply.get(9..12).unwrap_or_default().to_owned()
    };

    let mut held = Vec::new();
    for _ in 0..crate::limits::PEER_CONNECTIONS {
        held.push(tokio::net::TcpStream::connect(addr).await.unwrap());
    }
    let mut refused = tokio::net::TcpStream::connect(addr).await.unwrap();
    assert!(!matches!(refused.read(&mut [0; 1]).await, Ok(1..)));
    drop(held);

    // The slots are free once the server has seen the closes.
    let answered = async {
        while get("long-enough-secret".into()).await != "200" {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(5), answered)
        .await
        .expect("a free slot");
    for attempt in 0..20 {
        assert_eq!(get(format!("guess-{attempt}")).await, "401");
    }
    assert_eq!(get("long-enough-secret".into()).await, "429");
    server.abort();
}

/// Runs one MCP request and returns its `result`.
async fn mcp(app: &Router, secret: &str, method: &str, params: Value) -> Value {
    let request = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    let (status, reply) = send(app, "POST", "/mcp", secret, &[], &request).await;
    assert_eq!(status, StatusCode::OK, "{reply}");
    reply["result"].clone()
}

async fn tool(app: &Router, secret: &str, name: &str, arguments: Value) -> Value {
    let params = json!({ "name": name, "arguments": arguments });
    mcp(app, secret, "tools/call", params).await
}

async fn send(
    app: &Router,
    method: &str,
    path: &str,
    secret: &str,
    headers: &[(&str, &str)],
    body: &Value,
) -> (StatusCode, Value) {
    let mut request = Request::builder().method(method).uri(path);
    if !secret.is_empty() {
        request = request.header("authorization", format!("Bearer {secret}"));
    }
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let request = request
        .body(axum::body::Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// An engine whose file on disk is the configuration it runs.
struct Running {
    dir: tempfile::TempDir,
    userspace: Arc<UserspaceRouter>,
    app: Router,
}

impl Running {
    fn path(&self) -> PathBuf {
        self.dir.path().join("config.json")
    }

    fn text(&self) -> String {
        std::fs::read_to_string(self.path()).unwrap()
    }
}

fn document(secret: &str, read_only: bool) -> Value {
    json!({
        "inbounds": [{ "type": "mixed", "tag": "in", "listen": "127.0.0.1", "listen_port": 18090 }],
        "outbounds": [
            { "tag": "direct", "type": "direct" },
            { "tag": "block", "type": "block" },
            {
                "tag": "a", "type": "socks", "server": "192.0.2.1", "server_port": 1080,
                "username": "u", "password": "MARK"
            },
            { "tag": "b", "type": "socks", "server": "192.0.2.2", "server_port": 1080 },
            { "tag": "pick", "type": "selector", "outbounds": ["a", "b"], "default": "b" }
        ],
        "route": {
            "rules": [{ "domain_suffix": ["example.com"], "outbound": "pick" }],
            "final": "direct"
        },
        "experimental": { "native_api": {
            "enabled": true, "listen": "127.0.0.1:18080", "secret": secret
        } },
        "services": [{ "type": "mcp", "path": "/mcp", "read_only": read_only }]
    })
}

fn running(document: &Value, writable: bool) -> Running {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.json");
    std::fs::write(&path, serde_json::to_string_pretty(document).unwrap()).unwrap();
    let cfg = Config::from_file(path.to_str().unwrap()).unwrap();
    let userspace = Arc::new(UserspaceRouter::from_config(&cfg, None, None).unwrap());
    let component =
        UserspaceNativeApiComponent::from_config(&cfg, &path, writable, Arc::clone(&userspace))
            .unwrap();
    let app = build_router(Arc::clone(&component.listeners[0].1));
    Running {
        dir,
        userspace,
        app,
    }
}

const READ_TOOLS: [&str; 20] = [
    "get_status",
    "get_config",
    "validate_config",
    "trace_route",
    "list_rules",
    "list_rule_sets",
    "list_dns_rules",
    "list_dns_cache",
    "query_dns",
    "list_groups",
    "get_group",
    "list_nodes",
    "get_node",
    "list_providers",
    "list_connections",
    "get_memory",
    "get_outbounds",
    "get_tailscale_status",
    "get_datapath_diagnostics",
    "run_diagnostics",
];

const WRITE_TOOLS: [&str; 10] = [
    "set_mode",
    "select_group_node",
    "probe_delay",
    "close_connection",
    "close_all_connections",
    "flush_dns_cache",
    "reload_config",
    "refresh_provider",
    "update_config_source",
    "patch_config_source",
];

async fn offered(app: &Router, secret: &str) -> std::collections::BTreeSet<String> {
    let tools = mcp(app, secret, "tools/list", json!({})).await;
    let tools = tools["tools"].as_array().unwrap().iter();
    tools
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn tools_are_offered_by_what_the_caller_may_do() {
    let names = |lists: &[&[&str]]| -> std::collections::BTreeSet<String> {
        lists.concat().into_iter().map(str::to_owned).collect()
    };
    let full = running(&document(NATIVE, false), true);
    assert_eq!(
        offered(&full.app, NATIVE).await,
        names(&[&READ_TOOLS, &WRITE_TOOLS])
    );
    let read_only = running(&document(NATIVE, true), true);
    assert_eq!(offered(&read_only.app, NATIVE).await, names(&[&READ_TOOLS]));
    let anonymous = running(&document("", false), true);
    let mut safe = names(&[&READ_TOOLS]);
    for tool in ["validate_config", "query_dns", "trace_route"] {
        safe.remove(tool);
    }
    assert_eq!(offered(&anonymous.app, "").await, safe);

    for (app, secret, reason) in [
        (&read_only.app, NATIVE, "read_only is true"),
        (&anonymous.app, "", "disabled for anonymous"),
    ] {
        for name in WRITE_TOOLS {
            let reply = tool(app, secret, name, json!({})).await;
            assert_eq!(reply["isError"], true, "{name} {reply}");
            assert!(reply.to_string().contains(reason), "{name} {reply}");
        }
    }
    for (name, arguments) in [
        ("validate_config", json!({ "content": "{}" })),
        ("query_dns", json!({ "domain": "a.test" })),
        ("trace_route", json!({ "domain": "a.test" })),
        ("run_diagnostics", json!({ "probe_domain": "a.test" })),
    ] {
        let reply = tool(&anonymous.app, "", name, arguments).await;
        assert!(
            reply.to_string().contains("needs a credential"),
            "{name} {reply}"
        );
    }
    let absent = tool(&full.app, NATIVE, "get_logs", json!({})).await;
    assert_eq!(absent["isError"], true);
    assert!(
        absent
            .to_string()
            .contains("not available in the userspace engine"),
        "{absent}"
    );
}

#[tokio::test]
async fn every_read_tool_resource_and_prompt_answers() {
    let engine = running(&document(NATIVE, true), true);
    for name in READ_TOOLS {
        let arguments = match name {
            "validate_config" => json!({ "content": document(NATIVE, true).to_string() }),
            "trace_route" | "query_dns" => json!({ "domain": "www.example.com" }),
            "get_group" => json!({ "group_id": "pick" }),
            "get_node" => json!({ "node_id": "a" }),
            _ => json!({}),
        };
        let reply = tool(&engine.app, NATIVE, name, arguments).await;
        assert_eq!(reply["isError"], false, "{name} {reply}");
    }
    let listed = mcp(&engine.app, NATIVE, "resources/list", json!({})).await;
    let resources = listed["resources"].as_array().unwrap();
    assert_eq!(
        resources.len(),
        honk_adapter::mcp_tools::SHARED_MCP_RESOURCES.len()
    );
    for resource in resources {
        let read = json!({ "uri": resource["uri"] });
        let reply = mcp(&engine.app, NATIVE, "resources/read", read).await;
        assert!(reply["contents"][0]["text"].is_string(), "{resource}");
        assert!(!reply.to_string().contains("MARK"), "{reply}");
    }
    let listed = mcp(&engine.app, NATIVE, "prompts/list", json!({})).await;
    for prompt in listed["prompts"].as_array().unwrap() {
        let get = json!({ "name": prompt["name"], "arguments": { "domain": "a.test" } });
        let reply = mcp(&engine.app, NATIVE, "prompts/get", get).await;
        assert!(reply["messages"][0].is_object(), "{prompt}");
    }
}

#[tokio::test]
async fn reads_show_the_running_rules_nodes_and_groups() {
    let engine = running(&document(NATIVE, false), true);
    let read = async |name: &str, arguments: Value| {
        tool(&engine.app, NATIVE, name, arguments).await["structuredContent"].clone()
    };
    let rules = read("list_rules", json!({})).await;
    assert_eq!(
        rules["rules"][0]["expression"],
        "domain(suffix: example.com)"
    );
    assert_eq!(rules["rules"][0]["outbound"], "pick");
    assert_eq!(rules["rules"][1]["kind"], "fallback");

    let trace = read("trace_route", json!({ "domain": "www.example.com" })).await;
    assert_eq!(trace["outbound"], "pick", "{trace}");
    assert_eq!(trace["matched_rule"]["index"], 0);
    let miss = read("trace_route", json!({ "domain": "other.test" })).await;
    assert_eq!(miss["outbound"], "direct", "{miss}");

    let nodes = read("list_nodes", json!({ "group_id": "pick", "limit": 1 })).await;
    assert_eq!(nodes["nodes"][0]["name"], "a");
    assert_eq!(nodes["nodes"][0]["group_ids"], json!(["pick"]));
    let cursor = nodes["next_cursor"].clone();
    let rest = read(
        "list_nodes",
        json!({ "group_id": "pick", "cursor": cursor }),
    )
    .await;
    assert_eq!(rest["nodes"][0]["name"], "b");
    assert_eq!(rest["next_cursor"], Value::Null);
    let id = rest["nodes"][0]["id"].clone();
    assert_eq!(
        read("get_node", json!({ "node_id": id })).await["name"],
        "b"
    );

    let group = read("get_group", json!({ "group_id": "pick" })).await;
    assert_eq!(group["current"], "b", "{group}");
    let node = nodes["nodes"][0]["id"].clone();
    let select = json!({ "group_id": "pick", "member_id": node });
    let reply = tool(&engine.app, NATIVE, "select_group_node", select).await;
    assert_eq!(reply["isError"], false, "{reply}");
    let group = read("get_group", json!({ "group_id": "pick" })).await;
    assert_eq!(group["selection"], json!({ "tcp": "a", "udp": "a" }));

    let memory = read("get_memory", json!({})).await;
    let rss: u64 = memory["process"]["rss_bytes"]
        .as_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!(rss > 1024 * 1024);

    let bad = tool(&engine.app, NATIVE, "set_mode", json!({ "mode": "nope" })).await;
    assert_eq!(bad["isError"], true);
    let reply = tool(&engine.app, NATIVE, "set_mode", json!({ "mode": "direct" })).await;
    assert_eq!(reply["isError"], false, "{reply}");
    let trace = read("trace_route", json!({ "domain": "www.example.com" })).await;
    assert_eq!(trace["outbound"], "direct", "the mode decides, {trace}");
}

#[tokio::test]
async fn configuration_text_never_shows_credentials_over_mcp() {
    for secret in ["", NATIVE] {
        let engine = running(&document(secret, false), true);
        let arguments = json!({ "include_source": true });
        let reply = tool(&engine.app, secret, "get_config", arguments).await;
        assert_eq!(reply["isError"], false, "{reply}");
        let content = &reply["structuredContent"]["primary_source"]["content"];
        assert!(content.as_str().unwrap().contains("<redacted>"), "{reply}");
        for hidden in ["MARK", NATIVE] {
            assert!(!reply.to_string().contains(hidden), "{reply}");
        }
    }
    let engine = running(&document("", false), true);
    let path = "/api/v1/config/sources/main";
    let (_, source) = send(&engine.app, "GET", path, "", &[], &Value::Null).await;
    assert!(source["content"].as_str().unwrap().contains("<redacted>"));
    assert_eq!(source["path"], Value::Null);
    assert!(!source.to_string().contains("MARK"));
}

#[tokio::test]
async fn an_edit_is_applied_and_saved_or_changes_nothing() {
    let engine = running(&document(NATIVE, false), true);
    let before = engine.text();
    let path = "/api/v1/config/sources/main";
    let sha = async || {
        let (_, source) = send(&engine.app, "GET", path, NATIVE, &[], &Value::Null).await;
        source["content_sha256"].as_str().unwrap().to_owned()
    };
    let edit = |target: &str, replacement: &str| {
        let next = before.replace(target, replacement);
        assert_ne!(next, before);
        json!({ "content": next })
    };
    let good = edit("example.com", "edited.test");
    let current = sha().await;
    for (headers, body, expected) in [
        (vec![], &good, StatusCode::PRECONDITION_REQUIRED),
        (
            vec![("if-match", "\"stale\"")],
            &good,
            StatusCode::PRECONDITION_FAILED,
        ),
        (
            vec![("if-match", current.as_str())],
            &json!({ "content": "{ not json" }),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            vec![("if-match", current.as_str())],
            &edit("\"final\": \"direct\"", "\"final\": \"typo\""),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    ] {
        let (status, reply) = send(&engine.app, "PUT", path, NATIVE, &headers, body).await;
        assert_eq!(status, expected, "{reply}");
        assert_eq!(engine.text(), before);
        assert_eq!(engine.userspace.generation(), 1);
    }

    let headers = [("if-match", current.as_str())];
    let (status, reply) = send(&engine.app, "PUT", path, NATIVE, &headers, &good).await;
    assert_eq!(status, StatusCode::OK, "{reply}");
    assert_eq!(engine.text(), good["content"].as_str().unwrap());
    assert_eq!(reply["content_sha256"], sha().await);
    assert_eq!(reply["restart_required"], json!([]));
    assert_eq!(engine.userspace.generation(), 2);
    let files = std::fs::read_dir(engine.dir.path()).unwrap().count();
    assert_eq!(files, 1, "no temporary file stays");

    // The patch tool sees the text with its credentials, which the caller does not.
    let patch = |dry_run: bool| json!({ "target": "edited.test", "replacement": "patched.test", "dry_run": dry_run });
    let reply = tool(&engine.app, NATIVE, "patch_config_source", patch(true)).await;
    assert_eq!(
        reply["structuredContent"]["validation"]["valid"], true,
        "{reply}"
    );
    assert_eq!(engine.userspace.generation(), 2);
    let reply = tool(&engine.app, NATIVE, "patch_config_source", patch(false)).await;
    assert_eq!(reply["isError"], false, "{reply}");
    assert!(engine.text().contains("patched.test") && engine.text().contains("MARK"));

    std::fs::write(engine.path(), &before).unwrap();
    let reply = tool(&engine.app, NATIVE, "reload_config", json!({})).await;
    assert_eq!(reply["isError"], false, "{reply}");
    assert_eq!(engine.userspace.generation(), 4);

    let merged = running(&document(NATIVE, false), false);
    let (status, _) = send(&merged.app, "PUT", path, NATIVE, &headers, &good).await;
    assert_eq!(status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn the_mcp_secret_neither_finds_nor_changes_what_opens_the_native_api() {
    let with_mcp_secret = |native: &str| {
        let mut document = document(native, false);
        document["services"][0]["secret"] = json!(MCP);
        document
    };
    let patch = |target: &str, replacement: &str, dry_run: bool| json!({ "target": target, "replacement": replacement, "dry_run": dry_run });

    let engine = running(&with_mcp_secret(NATIVE), true);
    let before = engine.text();
    for (secret, finds) in [(MCP, false), (NATIVE, true)] {
        let guess = patch(NATIVE, "guessed-by-search", true);
        let reply = tool(&engine.app, secret, "patch_config_source", guess).await;
        assert_eq!(reply["isError"], !finds, "{reply}");
    }
    let edit = patch("example.com", "edited.test", false);
    let reply = tool(&engine.app, MCP, "patch_config_source", edit.clone()).await;
    assert_eq!(reply["isError"], true, "{reply}");
    assert_eq!(engine.text(), before);

    let mut anonymous = with_mcp_secret("");
    anonymous["experimental"]["native_api"]["allow_anonymous_loopback"] = json!(true);

    let mut other = anonymous.clone();
    let api = json!({ "type": "api", "listen": "127.0.0.1:9095", "secret": "api-service-token" });
    other["services"].as_array_mut().unwrap().push(api);
    let engine = running(&other, true);
    let guess = patch("api-service-token", "guessed-by-search", true);
    let reply = tool(&engine.app, MCP, "patch_config_source", guess).await;
    assert_eq!(reply["isError"], true, "{reply}");

    let engine = running(&anonymous, true);
    let before = engine.text();
    for (target, replacement) in [
        ("127.0.0.1:18080", "127.0.0.1:18081"),
        ("\"read_only\": false", "\"read_only\": true"),
    ] {
        let edit = patch(target, replacement, false);
        let reply = tool(&engine.app, MCP, "patch_config_source", edit).await;
        assert_eq!(reply["isError"], true, "{reply}");
        assert!(reply.to_string().contains("service settings"), "{reply}");
        assert_eq!(engine.text(), before);
    }
    let reply = tool(&engine.app, MCP, "patch_config_source", edit).await;
    assert_eq!(reply["isError"], false, "{reply}");
    assert!(engine.text().contains("edited.test"));
}

/// The new version must not become readable to users the old one was hidden from.
#[cfg(unix)]
#[tokio::test]
async fn an_edit_keeps_the_permissions_of_the_file() {
    use std::os::unix::fs::PermissionsExt as _;

    let engine = running(&document(NATIVE, false), true);
    let mode = |mode| std::fs::Permissions::from_mode(mode);
    for wanted in [0o600, 0o640] {
        std::fs::set_permissions(engine.path(), mode(wanted)).unwrap();
        let arguments = json!({ "target": "192.0.2.2", "replacement": "192.0.2.2" });
        let reply = tool(&engine.app, NATIVE, "patch_config_source", arguments).await;
        assert_eq!(reply["isError"], false, "{reply}");
        let saved = std::fs::metadata(engine.path()).unwrap().permissions();
        assert_eq!(saved.mode() & 0o777, wanted);
    }
}

#[tokio::test]
async fn diagnostics_follow_the_inbounds() {
    use honk_adapter::{InboundRouter as _, InboundStatus};
    use std::sync::atomic::{AtomicBool, Ordering};

    let engine = running(&document(NATIVE, true), true);
    let report = async || {
        let datapath = tool(
            &engine.app,
            NATIVE,
            "get_datapath_diagnostics",
            json!({}),
        )
        .await["structuredContent"]
            .clone();
        let checks =
            tool(&engine.app, NATIVE, "run_diagnostics", json!({})).await["structuredContent"]
                ["checks"]
                .clone();
        let checks = checks.as_array().unwrap().clone();
        let check = checks.into_iter().find(|check| check["name"] == "datapath");
        (datapath, check.unwrap())
    };
    let (datapath, check) = report().await;
    assert_eq!(datapath["inbounds"][0]["state"], "not_started");
    assert_eq!(check["status"], "fail", "{check}");

    let up = Arc::new(AtomicBool::new(true));
    let start = |kind, listen: Option<&str>, tun: bool| InboundStatus {
        tag: "in".to_owned(),
        kind,
        listen: listen.map(|listen| listen.parse().unwrap()),
        running: {
            let up = Arc::clone(&up);
            Box::new(move || up.load(Ordering::Relaxed))
        },
        tun: tun.then(|| Box::new(|| json!({ "adapter_name": "honk0", "mtu": 1400 })) as _),
    };
    engine
        .userspace
        .inbound_started(start("mixed", Some("127.0.0.1:18090"), false));
    let (datapath, check) = report().await;
    assert_eq!(datapath["backend"], "userspace_proxy");
    assert_eq!(datapath["state"], "active", "{datapath}");
    assert_eq!(datapath["inbounds"][0]["listen"], "127.0.0.1:18090");
    assert_eq!(datapath["ebpf"], Value::Null);
    assert_eq!(datapath["tun"], Value::Null);
    assert_eq!(datapath["active_tcp"], 0);
    assert!(datapath["rss_bytes"].is_string());
    assert_eq!(check["status"], "pass");
    assert_eq!(check["detail"], "userspace proxy mode (no eBPF)");

    // `--tun` adds one that the configuration does not list.
    engine.userspace.inbound_started(start("tun", None, true));
    let (datapath, check) = report().await;
    assert_eq!(datapath["backend"], "tun");
    assert_eq!(datapath["tun"]["adapter_name"], "honk0");
    assert_eq!(datapath["tun"]["state"], "listening");
    assert_eq!(check["status"], "pass", "{check}");

    up.store(false, Ordering::Relaxed);
    let (datapath, check) = report().await;
    assert_eq!(datapath["state"], "failed");
    assert_eq!(check["status"], "fail");
    let status = tool(&engine.app, NATIVE, "get_status", json!({})).await;
    let degradations = &status["structuredContent"]["degradations"];
    assert_eq!(degradations.as_array().unwrap().len(), 2, "{status}");
}

#[tokio::test]
async fn closing_every_connection_needs_to_be_asked_for() {
    let engine = running(&document(NATIVE, false), true);
    let path = "/api/v1/connections";
    let (status, _) = send(&engine.app, "DELETE", path, NATIVE, &[], &Value::Null).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let reply = tool(&engine.app, NATIVE, "close_all_connections", json!({})).await;
    assert_eq!(
        reply["structuredContent"],
        json!({ "closed": 0, "skipped": 0 })
    );
}

#[tokio::test]
async fn discovery_geodata_and_mode_get_answer_a_dashboard() {
    let cfg = Config::from_json_str(
        r#"{
            "outbounds": [{ "tag": "direct", "type": "direct" }],
            "route": { "final": "direct" },
            "experimental": {
                "native_api": { "enabled": true, "listen": "127.0.0.1:18080", "secret": "native-only-secret" }
            }
        }"#,
    )
    .expect("parse config");
    let [app]: [Router; 1] = apps(&cfg).try_into().expect("one listener");
    // Discovery is public and reports token mode, so no login round trip.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let discovery: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(discovery["auth"]["mode"], "token");
    // Public view withholds the full link table.
    assert!(discovery["links"].get("geodata").is_none());
    assert!(discovery["auth"].get("anonymous").is_none());
    // A carried-but-invalid credential is 401, never the public view.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api")
                .header(header::AUTHORIZATION, "Bearer <redacted>")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    // Admitted discovery carries the full links.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api")
                .header(header::AUTHORIZATION, "Bearer native-only-secret")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap();
    let discovery: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(discovery["links"]["geodata"], "/api/v1/geodata");

    for (method, uri) in [
        ("GET", "/api/v1/geodata"),
        ("POST", "/api/v1/geodata/update"),
        ("GET", "/api/v1/x-honk/runtime/mode"),
    ] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header(header::AUTHORIZATION, "Bearer native-only-secret")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "{method} {uri}");
        if uri.ends_with("/mode") {
            let body = axum::body::to_bytes(resp.into_body(), usize::MAX)
                .await
                .unwrap();
            let mode: Value = serde_json::from_slice(&body).unwrap();
            assert!(mode["observed_at"].is_string());
            assert!(
                mode["mode_list"]
                    .as_array()
                    .is_some_and(|list| !list.is_empty()),
                "mode_list for the dashboard picker: {mode}"
            );
        }
    }
}
