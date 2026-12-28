use super::*;

#[tokio::test]
async fn authentication_precedes_capability_and_query_validation() {
    let app = TestApp::new(|config| {
        config.experimental.native_api.allow_anonymous_loopback = true;
    })
    .await;
    // Discovery tells a client how to authenticate, so it answers without a credential.
    let discovery = app.client.get(app.url("/api")).send().await.unwrap();
    assert_eq!(discovery.status(), StatusCode::OK);
    for (method, path) in [
        (Method::GET, "/api/v1/version"),
        (Method::GET, "/api/v1/capabilities"),
        (Method::GET, "/api/v1/config"),
        (Method::GET, "/api/v1/missing"),
        (Method::GET, "/api/v1/runtime?unknown=x"),
        (Method::GET, "/api/v1/x-honk/runtime/mode?unknown=x"),
        (Method::POST, "/api/v1/runtime"),
    ] {
        error_response(
            app.client
                .request(method, app.url(path))
                .send()
                .await
                .unwrap(),
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        )
        .await;
    }
    for authorization in [
        "Bearer wrong",
        "Basic native-test-only-secret",
        "Bearer",
        "Bearer ",
        "Bearer native-test-only-secret,other",
    ] {
        error_response(
            app.client
                .get(app.url("/api"))
                .header("authorization", authorization)
                .send()
                .await
                .unwrap(),
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        )
        .await;
    }
    error_response(
        app.get("/api")
            .header("authorization", "Bearer wrong")
            .send()
            .await
            .unwrap(),
        StatusCode::UNAUTHORIZED,
        "authentication_required",
    )
    .await;
    for query in [
        "token=native-test-only-secret",
        "%74oken=native-test-only-secret",
        "access_token=native-test-only-secret",
    ] {
        error_response(
            app.get(&format!("/api?{query}")).send().await.unwrap(),
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        )
        .await;
    }
    response_json(app.get("/api").send().await.unwrap()).await;
    app.shutdown().await;
}

#[tokio::test]
async fn discovery_withholds_detail_from_callers_without_a_credential() {
    let app = TestApp::new(|_| {}).await;
    // Without a credential a caller learns only how to sign in.
    let public = response_json(app.client.get(app.url("/api")).send().await.unwrap()).await;
    assert_eq!(
        public,
        serde_json::json!({
            "name": "daeuniverse/native",
            "api_major": 1,
            "links": {"auth_setup": null, "auth_login": null},
            "auth": {"mode": "token", "setup_required": false},
        })
    );
    // The contract serves discovery at one path only.
    let alias = app.get("/api/v1/discovery").send().await.unwrap();
    assert_eq!(alias.status(), StatusCode::NOT_FOUND);
    let full = response_json(app.get("/api").send().await.unwrap()).await;
    assert_eq!(full["name"], "daeuniverse/native");
    assert_eq!(full["status"], "draft");
    assert_eq!(
        full["links"]["x-honk"],
        serde_json::json!({
            "config_export": "/api/v1/x-honk/config/export",
            "config_import": "/api/v1/x-honk/config/import",
            "config_revisions": "/api/v1/x-honk/config/revisions",
            "datapath_diagnostics": "/api/v1/x-honk/datapath/diagnostics",
        })
    );
    assert!(full["links"].get("config_export").is_none());
    let resources =
        response_json(app.get("/api/v1/capabilities").send().await.unwrap()).await["resources"]
            .take();
    for key in [
        "config_export",
        "config_import",
        "config_revisions",
        "datapath_diagnostics",
        "runtime_mode",
    ] {
        assert!(resources.get(key).is_none(), "{key}");
        assert!(resources["x-honk"][key]["available"].is_boolean(), "{key}");
    }
    assert!(resources["config"].get("store").is_none());
    assert_eq!(resources["config"]["x-honk"]["store"], "file");
    let version = response_json(app.get("/api/v1/version").send().await.unwrap()).await;
    assert_eq!(version["api"]["name"], "daeuniverse/native");
    assert_eq!(version["engine"]["name"], "honk");
    assert_eq!(full["links"]["version"], "/api/v1/version");
    assert_eq!(
        full["links"]["operations"],
        "/api/v1/operations/{operation_id}"
    );
    assert_eq!(full["auth"]["anonymous_loopback"], false);
    app.shutdown().await;
}

#[tokio::test]
async fn anonymous_loopback_does_not_forgive_credentials_or_cross_site_requests() {
    let app = TestApp::new(|config| {
        config.experimental.native_api.secret.clear();
        config.experimental.native_api.allow_anonymous_loopback = true;
    })
    .await;
    // A secretless loopback listener admits the caller, so it gets the full view.
    let full = response_json(app.client.get(app.url("/api")).send().await.unwrap()).await;
    assert_eq!(full["links"]["version"], "/api/v1/version");
    assert_eq!(full["auth"]["anonymous_loopback"], true);
    for authorization in ["Bearer wrong", "Basic value", "Bearer"] {
        error_response(
            app.client
                .get(app.url("/api"))
                .header("authorization", authorization)
                .send()
                .await
                .unwrap(),
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        )
        .await;
    }
    error_response(
        app.client
            .get(app.url("/api?token=ignored"))
            .send()
            .await
            .unwrap(),
        StatusCode::UNAUTHORIZED,
        "authentication_required",
    )
    .await;
    error_response(
        app.client
            .get(app.url("/api"))
            .header("sec-fetch-site", "cross-site")
            .send()
            .await
            .unwrap(),
        StatusCode::FORBIDDEN,
        "permission_denied",
    )
    .await;
    app.shutdown().await;
}

#[tokio::test]
async fn host_origin_and_proxy_authorities_are_not_inferred_from_forwarded_headers() {
    let app = TestApp::new(|config| {
        config.experimental.native_api.allowed_hosts =
            vec!["Panel.Example".into(), "panel.example:443".into()];
        config.experimental.native_api.allow_origins = vec!["https://panel.example".into()];
    })
    .await;
    for host in [
        format!("LOCALHOST:{}", app.addr.port()),
        format!("[::1]:{}", app.addr.port()),
        "PANEL.EXAMPLE".into(),
        "panel.example:80".into(),
        "panel.example:443".into(),
    ] {
        let response = app
            .get("/api")
            .header("host", host)
            .header("origin", "https://PANEL.EXAMPLE:443")
            .send()
            .await
            .unwrap();
        assert_eq!(
            response.headers()["access-control-allow-origin"],
            "https://PANEL.EXAMPLE:443"
        );
        response_json(response).await;
    }
    response_json(
        app.get("/api")
            .header("origin", format!("http://localhost:{}", app.addr.port()))
            .send()
            .await
            .unwrap(),
    )
    .await;
    for host in [
        "attacker.example",
        "panel.example:81",
        "user@panel.example",
        "::1",
    ] {
        error_response(
            app.get("/api")
                .header("host", host)
                .header("x-forwarded-host", app.addr.to_string())
                .send()
                .await
                .unwrap(),
            StatusCode::FORBIDDEN,
            "permission_denied",
        )
        .await;
    }
    for origin in [
        "null",
        "http://panel.example",
        "https://panel.example:444",
        "https://panel.example/path",
        "https://user@panel.example",
        "https://attacker.example",
    ] {
        error_response(
            app.get("/api")
                .header("host", "panel.example")
                .header("origin", origin)
                .header("x-forwarded-proto", "https")
                .send()
                .await
                .unwrap(),
            StatusCode::FORBIDDEN,
            "permission_denied",
        )
        .await;
    }
    raw_error(
        raw_request(
            &app,
            "/api",
            &format!("Authorization: Bearer {SECRET}\r\nHost: attacker.example\r\n"),
            b"",
        )
        .await,
        403,
        "permission_denied",
    );
    raw_error_details(
        raw_request(
            &app,
            &app.url("/api"),
            &format!("Authorization: Bearer {SECRET}\r\n"),
            b"",
        )
        .await,
        400,
        "invalid_request",
        json!({"field":"target","kind":"not_origin_form"}),
    );
    app.shutdown().await;
}

#[tokio::test]
async fn wildcard_bind_accepts_its_own_ip_literal_authorities_but_no_names() {
    let app = TestApp::bound("0.0.0.0:0", |_| {}).await;
    let port = app.addr.port();
    for host in [
        format!("127.0.0.1:{port}"),
        format!("192.0.2.7:{port}"),
        format!("[2001:db8::7]:{port}"),
        format!("localhost:{port}"),
    ] {
        response_json(app.get("/api").header("host", &host).send().await.unwrap()).await;
        // The listener's own plain-HTTP origin follows its Host; the UI it hosts posts with it.
        let response = app
            .get("/api")
            .header("host", &host)
            .header("origin", format!("http://{host}"))
            .send()
            .await
            .unwrap();
        assert_eq!(
            response.headers()["access-control-allow-origin"],
            format!("http://{host}")
        );
        response_json(response).await;
    }
    for host in [
        format!("192.0.2.7:{}", port.wrapping_add(1)),
        "192.0.2.7".to_string(),
        format!("panel.example:{port}"),
    ] {
        error_response(
            app.get("/api").header("host", &host).send().await.unwrap(),
            StatusCode::FORBIDDEN,
            "permission_denied",
        )
        .await;
    }
    // Only plain HTTP is the listener's own scheme; a TLS proxy still declares its origin.
    // A page on another address at the same port is another site, not the listener.
    for (host, origin) in [
        (
            format!("192.0.2.7:{port}"),
            format!("https://192.0.2.7:{port}"),
        ),
        (
            format!("192.0.2.7:{port}"),
            format!("http://198.51.100.10:{port}"),
        ),
        (
            format!("127.0.0.1:{port}"),
            format!("http://localhost:{port}"),
        ),
    ] {
        error_response(
            app.get("/api")
                .header("host", host)
                .header("origin", origin)
                .send()
                .await
                .unwrap(),
            StatusCode::FORBIDDEN,
            "permission_denied",
        )
        .await;
    }
    app.shutdown().await;
}

#[tokio::test]
async fn preflight_uses_route_methods_but_never_grants_authorization() {
    let app = TestApp::new(|_| {}).await;
    let origin = format!("http://localhost:{}", app.addr.port());
    let preflight = |path: &str, method: &str| {
        app.client
            .request(Method::OPTIONS, app.url(path))
            .header("origin", &origin)
            .header("access-control-request-method", method)
            .header(
                "access-control-request-headers",
                "authorization, Content-Type",
            )
    };
    for (path, method) in [
        ("/api", "GET"),
        ("/api", "HEAD"),
        ("/api/v1/connections", "DELETE"),
        ("/api/v1/providers/raw%2Fid/refresh", "POST"),
        ("/api/v1/dns/cache/flush", "POST"),
        ("/api/v1/x-honk/runtime/mode", "PUT"),
    ] {
        let response = preflight(path, method).send().await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        api_headers(&response);
        assert_eq!(response.headers()["access-control-allow-origin"], origin);
        assert!(
            !response
                .headers()
                .contains_key("access-control-allow-credentials")
        );
        assert!(
            response.headers()["access-control-allow-methods"]
                .to_str()
                .unwrap()
                .split(", ")
                .any(|value| value == method)
        );
    }
    // A permitted preflight still grants nothing: the protected request after it needs its bearer.
    error_response(
        app.client
            .get(app.url("/api/v1/version"))
            .header("origin", &origin)
            .send()
            .await
            .unwrap(),
        StatusCode::UNAUTHORIZED,
        "authentication_required",
    )
    .await;
    for (path, method) in [
        ("/api", "PUT"),
        ("/api/v1/missing", "GET"),
        ("/api/v1/dns/cache/flush", "DELETE"),
        ("/api/v1/dns/cache/%66lush", "POST"),
    ] {
        error_response(
            preflight(path, method).send().await.unwrap(),
            StatusCode::NOT_FOUND,
            "resource_not_found",
        )
        .await;
    }
    error_response(
        preflight("/api", "GET")
            .header("access-control-request-headers", "x-not-allowed")
            .send()
            .await
            .unwrap(),
        StatusCode::FORBIDDEN,
        "permission_denied",
    )
    .await;
    error_response(
        preflight("/api", "GET")
            .header("origin", "https://attacker.example")
            .send()
            .await
            .unwrap(),
        StatusCode::FORBIDDEN,
        "permission_denied",
    )
    .await;
    let options = || app.client.request(Method::OPTIONS, app.url("/api"));
    for (request, details) in [
        (
            options().header("access-control-request-method", "GET"),
            json!({"header":"origin","kind":"missing"}),
        ),
        (
            options().header("origin", &origin),
            json!({"header":"access-control-request-method","kind":"missing"}),
        ),
        (
            preflight("/api", "GET").header("access-control-request-method", "POST"),
            json!({"header":"access-control-request-method","kind":"duplicate"}),
        ),
        (
            options().header("origin", &origin).header(
                "access-control-request-method",
                reqwest::header::HeaderValue::from_bytes(b"PRIVATE\xff").unwrap(),
            ),
            json!({"header":"access-control-request-method","kind":"not_text"}),
        ),
        (
            preflight("/api", "GET")
                .header("access-control-request-headers", "authorization,,PRIVATE"),
            json!({"header":"access-control-request-headers","kind":"empty_name"}),
        ),
    ] {
        error_response_details(
            request.send().await.unwrap(),
            StatusCode::BAD_REQUEST,
            "invalid_request",
            details,
        )
        .await;
    }
    app.shutdown().await;
}

#[cfg(feature = "clash_api")]
#[tokio::test]
async fn native_and_clash_tokens_do_not_cross_authorize() {
    use honk_clash_api::gateway::{self as clash_api, ClashState};
    use honk_core::mode::ModeState;

    let mut app = TestApp::new(|config| {
        config.experimental.clash_api.secret = "clash-test-only-secret".into();
    })
    .await;
    let mode = Arc::new(parking_lot::RwLock::new(ModeState::new("Rule", "direct")));
    app.control.set_mode_state(mode.clone());
    let mode = app.control.mode_state_handle();
    app.control.start_datapath_flags_coordinator().unwrap();
    let state = Arc::new(ClashState {
        config: app.control.config_handle(),
        diagnostics: app.control.diagnostics_handle(),
        stats: app.control.stats_handle(),
        alive_set: app.control.alive_set(),
        group_manager: app.control.group_manager(),
        cache_db: None,
        connection_tracker: app.control.connection_tracker(),
        proxy_registry: app.control.proxy_registry(),
        runtime_registry: app.control.runtime_registry(),
        mode_state: mode,
        engine: None,
        datapath_flags: Some(app.control.datapath_flags_handle().unwrap()),
        control: Some(app.control.control_client()),
        reload: honk_core::configuration::ReloadRequester::new(None).0,
        ui_download: app.control.ui_download_handle(),
        access: honk_clash_api::AccessControl::default(),
        secret: "clash-test-only-secret".into(),
        connection_pool: app.control.connection_pool(),
        external_ui: String::new(),
        router: app.control.traffic_router(),
        log_handle: clash_api::logs::layer::<tracing_subscriber::Registry>().1,
        dns_service: app.control.dns_service(),
        stream_samplers: Arc::new(clash_api::StreamSamplers::new()),
    });
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let clash_url = format!("http://{}/version", listener.local_addr().unwrap());
    let (stop, stopped) = tokio::sync::oneshot::channel();
    let server = tokio::spawn(async move {
        axum::serve(listener, clash_api::router(state))
            .with_graceful_shutdown(async {
                let _ = stopped.await;
            })
            .await
            .unwrap();
    });
    assert_eq!(
        app.client
            .get(&clash_url)
            .bearer_auth("clash-test-only-secret")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::OK
    );
    assert_eq!(
        app.client
            .get(&clash_url)
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::UNAUTHORIZED
    );
    error_response(
        app.client
            .get(app.url("/api"))
            .bearer_auth("clash-test-only-secret")
            .send()
            .await
            .unwrap(),
        StatusCode::UNAUTHORIZED,
        "authentication_required",
    )
    .await;
    response_json(app.get("/api").send().await.unwrap()).await;
    stop.send(()).unwrap();
    timeout(IO_TIMEOUT, server).await.unwrap().unwrap();
    app.shutdown().await;
}

const MCP_SECRET: &str = "mcp-test-only-secret";
const VERSION: &str = "/api/v1/version";

fn mcp(secret: &str, listen: &str) -> McpServiceConfig {
    McpServiceConfig {
        enabled: true,
        listen: listen.into(),
        secret: secret.into(),
        ..Default::default()
    }
}

/// The status for `path` with no credential, the native secret, the MCP secret and a wrong one.
async fn statuses(app: &TestApp, url: &str) -> [u16; 4] {
    let client = &app.client.0;
    let mut statuses = [0; 4];
    for (status, token) in statuses.iter_mut().zip(["", SECRET, MCP_SECRET, "wrong"]) {
        let mut request = if url.ends_with("/mcp") {
            client
                .post(url)
                .json(&json!({"jsonrpc":"2.0","id":1,"method":"ping"}))
        } else {
            client.get(url)
        };
        if !token.is_empty() {
            request = request.bearer_auth(token);
        }
        *status = request.send().await.unwrap().status().as_u16();
    }
    statuses
}

#[tokio::test]
async fn mounted_mcp_admits_its_own_secret_or_the_native_credential() {
    for (native, secret, mcp_path, api) in [
        (
            SECRET,
            MCP_SECRET,
            [401, 200, 200, 401],
            [401, 200, 401, 401],
        ),
        (SECRET, "", [401, 200, 401, 401], [401, 200, 401, 401]),
        ("", MCP_SECRET, [401, 401, 200, 401], [200, 401, 401, 401]),
        ("", "", [200, 401, 401, 401], [200, 401, 401, 401]),
    ] {
        let app = TestApp::new(|config| {
            config.experimental.native_api.secret = native.into();
            config.experimental.native_api.allow_anonymous_loopback = true;
            config.set_mcp(Some(mcp(secret, "")));
        })
        .await;
        let case = format!("native={native:?} mcp={secret:?}");
        assert_eq!(statuses(&app, &app.url("/mcp")).await, mcp_path, "{case}");
        assert_eq!(statuses(&app, &app.url(VERSION)).await, api, "{case}");
        for query in ["token", "access_token"] {
            let response = app
                .client
                .post(app.url(&format!("/mcp?{query}={MCP_SECRET}")))
                .bearer_auth(MCP_SECRET)
                .send()
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{case}");
        }
        app.shutdown().await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn password_login_also_protects_the_mcp_endpoint() {
    for (secret, expected) in [
        ("", [401, 401, 401, 401]),
        (MCP_SECRET, [401, 401, 200, 401]),
    ] {
        let data = tempfile::tempdir().unwrap();
        let app = TestApp::new(|config| {
            config.runtime_mut().data_dir = data.path().to_string_lossy().into_owned();
            config.experimental.native_api.secret = String::new();
            config.experimental.native_api.password_auth = true;
            config.set_mcp(Some(mcp(secret, "")));
        })
        .await;
        assert_eq!(statuses(&app, &app.url("/mcp")).await, expected);
        assert_eq!(
            statuses(&app, &app.url(VERSION)).await,
            [401, 401, 401, 401]
        );
        app.shutdown().await;
    }
}

#[tokio::test]
async fn a_dedicated_mcp_listener_serves_only_mcp_beside_the_native_one() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let service = mcp(MCP_SECRET, &address.to_string());
    let app = TestApp::new(|config| config.set_mcp(Some(service.clone()))).await;
    let server = NativeServer::start_mcp(listener, app.state.upgrade().unwrap(), &service).unwrap();

    let dedicated = |path: &str| format!("http://{address}{path}");
    assert_eq!(
        statuses(&app, &dedicated("/mcp")).await,
        [401, 200, 200, 401]
    );
    assert_eq!(
        statuses(&app, &dedicated(VERSION)).await,
        [401, 404, 401, 401]
    );
    assert_eq!(statuses(&app, &app.url("/mcp")).await, [404; 4]);
    assert_eq!(
        statuses(&app, &app.url(VERSION)).await,
        [401, 200, 401, 401]
    );
    timeout(Duration::from_secs(6), server.shutdown())
        .await
        .unwrap();
    app.shutdown().await;
}

#[tokio::test]
async fn anonymous_mcp_callers_cannot_send_dns_queries_or_use_shared_quotas() {
    let app = TestApp::new(|config| {
        config.experimental.native_api.secret = String::new();
        config.experimental.native_api.allow_anonymous_loopback = true;
        config.set_mcp(Some(mcp("", "")));
    })
    .await;
    let rpc = async |method: &str, params: serde_json::Value| -> serde_json::Value {
        app.client
            .0
            .post(app.url("/mcp"))
            .json(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap()
    };
    for (tool, arguments, refused) in [
        ("query_dns", json!({"domain":"a.example"}), true),
        ("run_diagnostics", json!({"probe_domain":"a.example"}), true),
        ("trace_route", json!({"domain":"a.example"}), true),
        ("validate_config", json!({"content":"{}"}), true),
        ("run_diagnostics", json!({}), false),
        ("get_status", json!({}), false),
    ] {
        let reply = rpc("tools/call", json!({"name":tool,"arguments":arguments})).await;
        let text = reply["result"]["content"][0]["text"].as_str().unwrap();
        assert_eq!(reply["result"]["isError"], refused, "{tool}: {reply}");
        assert_eq!(
            text.contains("needs a credential"),
            refused,
            "{tool}: {text}"
        );
    }
    let tools = rpc("tools/list", json!({})).await.to_string();
    assert!(!tools.contains("\"query_dns\""));
    assert!(!tools.contains("\"trace_route\""));
    assert!(!tools.contains("\"validate_config\""));
    assert!(tools.contains("\"run_diagnostics\""));
    app.shutdown().await;
}
