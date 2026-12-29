use super::*;
use honk_config::{
    group::{Group, GroupPolicy},
    node::Node,
};
use honk_core::control::{ControlClient, EnginePhase};

#[tokio::test]
async fn gateway_b1_parity_matrix() {
    let mut nodes: Vec<_> = (1080..1082)
        .map(|port| Node::from_share_link(&format!("socks5://127.0.0.1:{port}")).unwrap())
        .collect();
    nodes.sort_unstable_by_key(|node| node.id);
    for (idx, node) in nodes.iter_mut().enumerate() {
        node.name = format!("b1-node-{idx}");
    }
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let mut config = Config::default();
    config.ebpf_inbound_mut().nfqueue_enable = false;
    config.runtime_mut().store_subscribe = false;
    config.experimental.native_api.enabled = true;
    config.experimental.native_api.listen = addr.to_string();
    config.experimental.native_api.secret = SECRET.into();
    config.ensure_builtin_nodes();
    config.experimental.native_api.record_logs = true;
    config.experimental.native_api.record_flows = true;
    config.extend_nodes(nodes.clone());
    config.set_groups(vec![Group {
        name: "b1-auto".into(),
        policy: GroupPolicy::URLTest,
        nodes: nodes.iter().map(|node| node.id).collect(),
        default: Some(nodes[1].name.clone()),
        ..Default::default()
    }]);
    let mut control = control_plane(config);
    let modes: Arc<[String]> = honk_router::builtin_clash_modes().into();
    let mode_state = Arc::new(parking_lot::RwLock::new(
        honk_core::mode::ModeState::native(modes),
    ));
    control.set_mode_state(mode_state);
    control.start_datapath_flags_coordinator().unwrap();
    control
        .datapath_flags_handle()
        .unwrap()
        .initialize(false, false, false)
        .await
        .unwrap();
    let state = Arc::new(
        NativeState::new(&mut control, addr, SystemTime::now(), Instant::now())
            .await
            .unwrap(),
    );
    let weak = Arc::downgrade(&state);
    let server = NativeServer::start(listener, state);
    let app = TestApp {
        addr,
        client: contract::ContractClient(
            Client::builder()
                .no_proxy()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(IO_TIMEOUT)
                .build()
                .unwrap(),
        ),
        control,
        state: weak,
        server,
    };

    let TestApp {
        addr,
        client,
        mut control,
        state,
        server,
    } = app;
    let url = |path: &str| format!("http://{addr}{path}");
    let tracker = control.connection_tracker();
    control.publish_phase(EnginePhase::Running);
    let control_client = ControlClient::new(control.command_sender());
    let control_task = tokio::spawn(async move { control.serve_control_commands().await });

    // Suspend/resume: POST -> 404 capability_not_supported (validated by OpenAPI);
    // GET -> 405 Method Not Allowed with Allow: POST (raw client, since 405 is outside OpenAPI).
    for path in ["/api/v1/operations/suspend", "/api/v1/operations/resume"] {
        error_response(
            client
                .post(url(path))
                .bearer_auth(SECRET)
                .json(&json!({}))
                .send()
                .await
                .unwrap(),
            StatusCode::NOT_FOUND,
            "capability_not_supported",
        )
        .await;
        let wrong = client
            .0
            .get(url(path))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap();
        assert_eq!(wrong.headers()["allow"], "POST");
        error_response(wrong, StatusCode::METHOD_NOT_ALLOWED, "method_not_allowed").await;
    }

    // Auth boundary: bearer succeeds; query tokens fail with 401 + WWW-Authenticate: Bearer.
    response_json(
        client
            .get(url("/api/v1/version"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    for query in [format!("token={SECRET}"), format!("access_token={SECRET}")] {
        error_response(
            client
                .get(url(&format!("/api/v1/version?{query}")))
                .send()
                .await
                .unwrap(),
            StatusCode::UNAUTHORIZED,
            "authentication_required",
        )
        .await;
    }

    // Browser CORS / Origin / PNA OPTIONS preflight.
    let origin = format!("http://localhost:{}", addr.port());
    let preflight = client
        .request(Method::OPTIONS, url("/api/v1/x-honk/runtime/mode"))
        .header("origin", &origin)
        .header("access-control-request-method", "PUT")
        .header(
            "access-control-request-headers",
            "authorization, last-event-id, content-type",
        )
        .header("access-control-request-private-network", "true")
        .send()
        .await
        .unwrap();
    assert_eq!(preflight.status(), StatusCode::NO_CONTENT);
    api_headers(&preflight);
    assert_eq!(preflight.headers()["access-control-allow-origin"], origin);
    let allow_headers = preflight.headers()["access-control-allow-headers"]
        .to_str()
        .unwrap();
    assert!(allow_headers.contains("Authorization"), "{allow_headers}");
    assert!(allow_headers.contains("Last-Event-ID"), "{allow_headers}");
    assert_eq!(
        preflight.headers()["access-control-allow-private-network"],
        "true"
    );
    assert!(
        !preflight
            .headers()
            .contains_key("access-control-allow-credentials")
    );
    error_response(
        client
            .request(Method::OPTIONS, url("/api/v1/x-honk/runtime/mode"))
            .header("origin", "https://evil.example")
            .header("access-control-request-method", "PUT")
            .send()
            .await
            .unwrap(),
        StatusCode::FORBIDDEN,
        "permission_denied",
    )
    .await;

    // Events SSE baseline before runtime mode mutation.
    let events_path = "/api/v1/events?kinds=runtime.updated";
    let mut events = client
        .get(url(events_path))
        .bearer_auth(SECRET)
        .header("accept", "text/event-stream")
        .send()
        .await
        .unwrap();
    assert_eq!(events.status(), StatusCode::OK);
    let mut pending = String::new();
    let (kind, ready_cursor, _) = observations::next_event(&mut events, &mut pending).await;
    assert_eq!(kind, "stream.ready");

    // GET / PUT /api/v1/x-honk/runtime/mode (raw client, since x-honk is outside OpenAPI).
    let initial_mode = response_json(
        client
            .0
            .get(url("/api/v1/x-honk/runtime/mode"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert!(initial_mode["observed_at"].is_string());
    assert_eq!(initial_mode["mode"], "Rule");
    assert_eq!(
        initial_mode["mode_list"],
        json!(["Rule", "Global", "Direct"])
    );

    let switched = response_json(
        client
            .0
            .put(url("/api/v1/x-honk/runtime/mode"))
            .bearer_auth(SECRET)
            .json(&json!({ "mode": "direct" }))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert!(switched["observed_at"].is_string());
    assert_eq!(switched["mode"], "Direct");
    assert_eq!(switched["mode_list"], json!(["Rule", "Global", "Direct"]));

    // Observe runtime.updated event and verify Last-Event-ID replay.
    let (kind, updated_cursor, _) = observations::next_event(&mut events, &mut pending).await;
    assert_eq!(kind, "runtime.updated");
    drop(events);
    let mut replayed = client
        .get(url(events_path))
        .bearer_auth(SECRET)
        .header("accept", "text/event-stream")
        .header("last-event-id", &ready_cursor)
        .send()
        .await
        .unwrap();
    let mut replay_pending = String::new();
    let (kind, cursor, _) = observations::next_event(&mut replayed, &mut replay_pending).await;
    assert_eq!(kind, "stream.ready");
    assert_eq!(cursor, ready_cursor);
    let (kind, cursor, _) = observations::next_event(&mut replayed, &mut replay_pending).await;
    assert_eq!(kind, "runtime.updated");
    assert_eq!(cursor, updated_cursor);
    drop(replayed);

    error_response(
        client
            .0
            .put(url("/api/v1/x-honk/runtime/mode"))
            .bearer_auth(SECRET)
            .json(&json!({ "mode": "unknown-mode" }))
            .send()
            .await
            .unwrap(),
        StatusCode::UNPROCESSABLE_ENTITY,
        "unsupported_value",
    )
    .await;

    // Datapath summary (mock eBPF in TestApp).
    let datapath = response_json(
        client
            .get(url("/api/v1/datapath"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(datapath["kind"], "mock");
    assert_eq!(datapath["state"], "disabled");

    // Groups: list, PUT override, DELETE clear override on URLTest group.
    let groups = response_json(
        client
            .get(url("/api/v1/groups"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    let group_id = groups
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "b1-auto")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let member_id = nodes[0].id.to_string();
    let pinned = response_json(
        client
            .request(
                Method::PUT,
                url(&format!("/api/v1/groups/{group_id}/selection")),
            )
            .bearer_auth(SECRET)
            .json(&json!({ "member_id": member_id, "network": "both" }))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(pinned["group_id"], group_id);
    assert_eq!(pinned["member_id"], member_id);
    assert_eq!(pinned["source"], "override");
    let cleared = response_json(
        client
            .request(
                Method::DELETE,
                url(&format!("/api/v1/groups/{group_id}/selection")),
            )
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(cleared["group_id"], group_id);
    assert_eq!(cleared["network"], "both");
    assert!(cleared["selection"].is_object());

    // Connections snapshot, SSE stream, and bulk close.
    tracker.register(entry("b1-conn", "tcp", "192.0.2.50:5000", Instant::now()));
    let conns = response_json(
        client
            .get(url("/api/v1/connections"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(conns["total_tcp"], 1);
    let mut conn_stream = client
        .get(url("/api/v1/connections/stream?interval_ms=200"))
        .bearer_auth(SECRET)
        .header("accept", "text/event-stream")
        .send()
        .await
        .unwrap();
    assert_eq!(conn_stream.status(), StatusCode::OK);
    let mut conn_pending = String::new();
    let (kind, _, _) = observations::next_event(&mut conn_stream, &mut conn_pending).await;
    assert_eq!(kind, "stream.ready");
    let (kind, _, snap) = observations::next_event(&mut conn_stream, &mut conn_pending).await;
    assert_eq!(kind, "connections.snapshot");
    assert_eq!(snap["tcp"].as_array().unwrap().len(), 1);
    drop(conn_stream);
    let closed = response_json(
        client
            .request(Method::DELETE, url("/api/v1/connections?all=true"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert!(closed["closed"].is_u64());
    assert!(closed["skipped"].is_u64());

    // Logs SSE baseline and Last-Event-ID reconnect.
    let mut logs = client
        .get(url("/api/v1/logs"))
        .bearer_auth(SECRET)
        .header("accept", "text/event-stream")
        .send()
        .await
        .unwrap();
    assert_eq!(logs.status(), StatusCode::OK);
    api_headers(&logs);
    let mut log_pending = String::new();
    let (kind, log_cursor, _) = observations::next_event(&mut logs, &mut log_pending).await;
    assert_eq!(kind, "stream.ready");
    drop(logs);
    let mut logs_resumed = client
        .get(url("/api/v1/logs"))
        .bearer_auth(SECRET)
        .header("accept", "text/event-stream")
        .header("last-event-id", &log_cursor)
        .send()
        .await
        .unwrap();
    let mut log_replay = String::new();
    let (kind, resumed_cursor, _) =
        observations::next_event(&mut logs_resumed, &mut log_replay).await;
    assert_eq!(kind, "stream.ready");
    assert_eq!(resumed_cursor, log_cursor);
    drop(logs_resumed);
    error_response(
        client
            .get(url("/api/v1/logs"))
            .bearer_auth(SECRET)
            .header("accept", "text/event-stream")
            .header("last-event-id", "forged")
            .send()
            .await
            .unwrap(),
        StatusCode::CONFLICT,
        "event_cursor_expired",
    )
    .await;

    // Runtime settings GET / PATCH.
    let settings = response_json(
        client
            .get(url("/api/v1/runtime/settings"))
            .bearer_auth(SECRET)
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(settings["recording"]["logs"]["allowed"], true);
    let patched = response_json(
        client
            .patch(url("/api/v1/runtime/settings"))
            .bearer_auth(SECRET)
            .json(&json!({ "record_flows": "on" }))
            .send()
            .await
            .unwrap(),
    )
    .await;
    assert_eq!(patched["recording"]["flows"]["mode"], "on");

    // Shut down server before stopping control task so NativeState drops cleanly.
    drop(client);
    timeout(Duration::from_secs(6), server.shutdown())
        .await
        .expect("native server exceeded its shutdown budget");
    assert!(
        state.upgrade().is_none(),
        "native state still owned after shutdown"
    );
    control_client.shutdown().await.unwrap();
    control_task.await.unwrap().unwrap();
}
