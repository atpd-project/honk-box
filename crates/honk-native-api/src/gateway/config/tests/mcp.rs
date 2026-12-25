use super::*;

const PASSWORD: &str = "marker-node-password";

impl Fixture {
    async fn rpc(&self, method: &str, params: Value) -> Value {
        ok(self
            .request(Method::POST, "/mcp")
            .json(&json!({"jsonrpc":"2.0","id":1,"method":method,"params":params}))
            .send()
            .await
            .unwrap())
        .await["result"]
            .take()
    }

    async fn tool(&self, name: &str, arguments: Value) -> Value {
        self.rpc("tools/call", json!({"name":name,"arguments":arguments}))
            .await
    }

    /// Calls the tool through the embedded endpoint, or through `honk-mcp` over HTTP.
    async fn call(&self, stdio: bool, name: &str, arguments: Value) -> Result<Value, String> {
        if stdio {
            let url = format!("http://{}", self.addr);
            let config = honk_mcp::config::McpConfig::load(
                None,
                Some(url),
                Some(SECRET.into()),
                None,
                false,
            )
            .unwrap();
            return honk_mcp::tools::dispatch_tool(&config, name, &arguments)
                .await
                .map_err(|error| error.to_string());
        }
        let mut result = self.tool(name, arguments).await;
        let text = result["content"][0]["text"].take();
        if result["isError"] == true {
            return Err(text.as_str().unwrap().to_owned());
        }
        Ok(serde_json::from_str(text.as_str().unwrap()).unwrap())
    }

    /// Runs a write tool to the end of its reload.
    async fn write(&self, stdio: bool, name: &str, arguments: Value) {
        let accepted = self.call(stdio, name, arguments).await.unwrap();
        let operation = self.terminal(&accepted).await;
        assert_eq!(operation["status"], "succeeded", "{name}: {operation}");
    }
}

/// A node in the main file and its groups in an included one.
async fn proxy_fixture() -> Fixture {
    Fixture::new_custom(Access::Admin, false, |_, files| {
        let main = files.get_mut("main.json").unwrap();
        let mut parsed: Value = serde_json::from_str(main).unwrap();
        parsed["services"] = json!([{"type":"mcp","enabled":true}]);
        parsed["outbounds"] = json!([{
            "type":"trojan","tag":"node","server":"127.0.0.1","server_port":9,"password":PASSWORD
        }]);
        parsed["route"]["rules"] = json!([{"domain_suffix":["ads.example"],"outbound":"block"}]);
        parsed["route"]["rule_set"] =
            json!([{"tag":"ads","type":"inline","rules":[{"domain_suffix":["ads.example"]}]}]);
        parsed["dns"] = json!({
            "servers": [{"tag":"dns","type":"udp","server":"192.0.2.53","server_port":53}],
            "rules": [{"domain_suffix":["blocked.example"],"action":"reject"}],
            "final": "dns"
        });
        *main = serde_json::to_string_pretty(&parsed).unwrap();
        files.insert(
            "editable.json",
            serde_json::to_string_pretty(&json!({
                "outbounds": [{"tag":"G","type":"selector","outbounds":["node"]}]
            }))
            .unwrap(),
        );
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn every_tool_reaches_the_api_from_both_servers() {
    let fixture = proxy_fixture().await;
    let config = fixture.get(CONFIG).await;
    let main = source(&config, &fixture.originals["main.json"]);
    let include = source(&config, &fixture.originals["editable.json"]);
    let group = fixture.get("/api/v1/groups").await[0]["id"].clone();
    let detail = fixture
        .get(&format!("/api/v1/groups/{}", group.as_str().unwrap()))
        .await;
    let node = detail["members"][0]["id"].clone();
    let tailscale = if cfg!(feature = "tailscale") {
        "No Tailscale instances are configured"
    } else {
        "Capability is not supported"
    };
    for stdio in [false, true] {
        // The error names what is absent; an empty one means the call succeeds.
        let calls = [
            ("get_status", json!({}), ""),
            ("get_datapath_diagnostics", json!({"detail":"deep"}), ""),
            ("get_tailscale_status", json!({}), ""),
            ("list_groups", json!({}), ""),
            ("get_group", json!({"group_id":group}), ""),
            (
                "list_connections",
                json!({"filter":"example","limit":5}),
                "",
            ),
            ("get_dns_logs", json!({"limit":5}), ""),
            (
                "trace_route",
                json!({"domain":"ads.example","dst_ip":"192.0.2.9","pname":"curl","detail":"summary"}),
                "",
            ),
            ("get_logs", json!({"limit":5,"level":"warn"}), ""),
            ("get_config", json!({"include_source":true}), ""),
            (
                "validate_config",
                json!({"content":fixture.originals["main.json"]}),
                "",
            ),
            (
                "list_config_revisions",
                json!({}),
                "capability_not_supported",
            ),
            ("list_providers", json!({"limit":5}), ""),
            ("list_nodes", json!({"group_id":group,"limit":5}), ""),
            ("get_node", json!({"node_id":node}), ""),
            ("list_rules", json!({}), ""),
            ("list_rule_sets", json!({}), ""),
            ("list_dns_rules", json!({}), ""),
            (
                "query_dns",
                json!({"domain":"blocked.example","types":["A","AAAA"]}),
                "",
            ),
            ("list_dns_cache", json!({"limit":5,"detail":"full"}), ""),
            ("list_flows", json!({"limit":5,"detail":"full"}), ""),
            ("get_flow", json!({"flow_id":"missing"}), "Flow not found"),
            ("get_memory", json!({}), ""),
            ("get_outbounds", json!({}), ""),
            ("get_runtime_settings", json!({}), ""),
            (
                "get_operation",
                json!({"operation_id":"missing"}),
                "requested operation was not found",
            ),
            (
                "run_diagnostics",
                json!({"probe_domain":"blocked.example"}),
                "",
            ),
            (
                "watch_events",
                json!({"kinds":["stream.ready"],"timeout_secs":1,"max_events":1}),
                "",
            ),
            ("set_mode", json!({"mode":"Rule"}), ""),
            (
                "select_group_node",
                json!({"group_id":group,"member_id":node}),
                "",
            ),
            (
                "probe_delay",
                json!({"target_type":"node","target_id":"missing","kind":"tcp_connect"}),
                "Probe target or member was not found",
            ),
            (
                "set_tailscale_exit_node",
                json!({"name":"missing","exit_node":null}),
                tailscale,
            ),
            ("reauth_tailscale", json!({"name":"missing"}), tailscale),
            ("flush_dns_cache", json!({}), ""),
            (
                "close_connection",
                json!({"connection_id":"missing"}),
                "Connection not found",
            ),
            ("close_all_connections", json!({}), ""),
            (
                "update_config_source",
                json!({"content":fixture.originals["main.json"],"if_match":"0".repeat(64)}),
                "stale_revision",
            ),
            (
                "patch_config_source",
                json!({"target":"9,","replacement":"10,","dry_run":true}),
                "",
            ),
            (
                "activate_config_revision",
                json!({"number":1}),
                "capability_not_supported",
            ),
            (
                "patch_group_config",
                json!({"group_id":group,"patch":[],"dry_run":true}),
                "",
            ),
            (
                "refresh_provider",
                json!({"provider_id":"missing"}),
                "Provider was not found",
            ),
            (
                "patch_runtime_settings",
                json!({"settings":{"log":{"level":"debug"}}}),
                "",
            ),
            ("reload_config", json!({}), ""),
        ];
        let mut called: Vec<&str> = calls.iter().map(|(name, _, _)| *name).collect();
        let mut tools = honk_adapter::SHARED_MCP_TOOLS.to_vec();
        called.sort_unstable();
        tools.sort_unstable();
        assert_eq!(called, tools);
        for (name, arguments, absent) in calls {
            match fixture.call(stdio, name, arguments).await {
                Ok(result) => {
                    assert_eq!(absent, "", "{name} (stdio: {stdio}): {result}");
                    if name == "reload_config" {
                        fixture.terminal(&result).await;
                    }
                }
                Err(error) => assert!(
                    !absent.is_empty() && error.contains(absent),
                    "{name} (stdio: {stdio}): {error}"
                ),
            }
        }
        for (uri, key) in [
            ("honk://rule-sets", "rule_sets"),
            ("honk://dns/rules", "request"),
        ] {
            let read = fixture.rpc("resources/read", json!({"uri":uri})).await;
            assert!(read.to_string().contains(key), "{read}");
        }

        let rule_sets = fixture
            .call(stdio, "list_rule_sets", json!({}))
            .await
            .unwrap();
        assert_eq!(rule_sets["rule_sets"][0]["tag"], "ads");
        let report = fixture
            .call(
                stdio,
                "run_diagnostics",
                json!({"probe_domain":"blocked.example"}),
            )
            .await
            .unwrap();
        let status = |name: &str| {
            let checks = report["checks"].as_array().unwrap();
            checks.iter().find(|check| check["name"] == name).unwrap()["status"].clone()
        };
        for name in ["groups", "rules", "rule_sets", "dns_rules", "tailscale"] {
            assert_eq!(status(name), "pass", "{name}: {report}");
        }
        // The mock datapath intercepts nothing and a rejected name returns REFUSED.
        assert_eq!(status("datapath"), "warn", "{report}");
        assert_eq!(status("dns_probe"), "fail", "{report}");
        assert_ne!(status("runtime"), "unknown", "{report}");

        // The dry run checks an included file as part of the whole configuration.
        for (replacement, valid) in [("G", true), ("node", false)] {
            let result = fixture
                .call(
                    stdio,
                    "patch_config_source",
                    json!({
                        "source_id": include["id"],
                        "target": "\"tag\": \"G\"",
                        "replacement": format!("\"tag\": \"{replacement}\""),
                        "dry_run": true
                    }),
                )
                .await
                .unwrap();
            assert_eq!(result["if_match"], etag(include), "{result}");
            assert_eq!(result["validation"]["valid"], valid, "{result}");
        }
        for (name, arguments) in [
            (
                "patch_config_source",
                json!({"target":"9,","replacement":"10,","dry_run":"true"}),
            ),
            (
                "update_config_source",
                json!({"content":"{}","if_match":main["content_sha256"],"dry_run":true}),
            ),
            (
                "patch_group_config",
                json!({"group_id":group,"patch":[],"dry_run":1}),
            ),
        ] {
            let error = fixture.call(stdio, name, arguments).await.unwrap_err();
            assert!(error.contains("dry_run"), "{name}: {error}");
        }
    }
    for name in ["main.json", "editable.json"] {
        let text = std::fs::read_to_string(fixture.path(name)).unwrap();
        assert_eq!(text, fixture.originals[name]);
    }
    fixture.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn edits_from_both_servers_apply_and_never_overwrite_a_newer_version() {
    for stdio in [false, true] {
        let fixture = proxy_fixture().await;
        let main = fixture.path("main.json");
        let text = fixture.originals["main.json"].clone();
        let read = fixture
            .call(stdio, "get_config", json!({"include_source":true}))
            .await
            .unwrap()["primary_source"]
            .take();
        let hash = read["content_sha256"].clone();
        let mut edited = text.replace("\"server_port\": 9,", "\"server_port\": 10,");
        edited.push('\n');
        assert_ne!(edited, text);

        let external = format!("{text}\n");
        std::fs::write(&main, &external).unwrap();
        for (name, arguments) in [
            (
                "update_config_source",
                json!({"content":edited,"if_match":hash}),
            ),
            (
                "patch_config_source",
                json!({"target":"\"server_port\": 9,","replacement":"\"server_port\": 10,"}),
            ),
        ] {
            let error = fixture.call(stdio, name, arguments).await.unwrap_err();
            assert!(
                error.contains("stale_revision") || error.contains("state_conflict"),
                "{name}: {error}"
            );
            assert_eq!(std::fs::read_to_string(&main).unwrap(), external);
        }

        std::fs::write(&main, &text).unwrap();
        fixture
            .write(
                stdio,
                "update_config_source",
                json!({"content":edited,"if_match":hash}),
            )
            .await;
        assert_eq!(std::fs::read_to_string(&main).unwrap(), edited);
        fixture
            .write(
                stdio,
                "patch_config_source",
                json!({"target":"\"server_port\": 10,","replacement":"\"server_port\": 11,"}),
            )
            .await;
        assert!(
            std::fs::read_to_string(&main)
                .unwrap()
                .contains("\"server_port\": 11,")
        );
        let group = fixture.get("/api/v1/groups").await[0]["id"].clone();
        fixture
            .write(
                stdio,
                "patch_group_config",
                json!({"group_id":group,"patch":[
                    {"op":"replace","path":"/config/check_url","value":"https://check.example/204"}
                ]}),
            )
            .await;
        assert!(
            std::fs::read_to_string(fixture.path("editable.json"))
                .unwrap()
                .contains("https://check.example/204")
        );
        fixture.shutdown().await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn mcp_reads_and_edits_configuration_without_exposing_credentials() {
    let fixture = Fixture::new_custom(Access::Admin, false, |_, files| {
        let main = files.get_mut("main.json").unwrap();
        let mut parsed: Value = serde_json::from_str(main).unwrap();
        parsed["services"] = json!([{"type":"mcp","enabled":true}]);
        parsed["outbounds"] = json!([{
            "type":"trojan","tag":"node","server":"192.0.2.1","server_port":443,"password":PASSWORD
        }]);
        *main = serde_json::to_string_pretty(&parsed).unwrap();
    })
    .await;

    // The administrator's own API still returns the source as written.
    assert!(fixture.get(CONFIG).await.to_string().contains(PASSWORD));
    for (result, source) in [
        (fixture.tool("get_config", json!({})).await, false),
        (
            fixture
                .tool("get_config", json!({"include_source":true}))
                .await,
            true,
        ),
        (
            fixture
                .rpc("resources/read", json!({"uri":"honk://config"}))
                .await,
            false,
        ),
    ] {
        let text = result.to_string();
        assert!(text.contains("content_sha256"), "{text}");
        assert!(!text.contains(PASSWORD), "{text}");
        assert_eq!(text.contains("192.0.2.1"), source, "{text}");
    }

    for (tool, arguments) in [
        (
            "update_config_source",
            json!({"content":"{\"password\":\"<redacted>\"}","if_match":"0"}),
        ),
        (
            "patch_config_source",
            json!({"target":"192.0.2.1","replacement":"<redacted>","dry_run":true}),
        ),
    ] {
        let refused = fixture.tool(tool, arguments).await;
        assert_eq!(refused["isError"], true, "{refused}");
        assert!(refused.to_string().contains("placeholder"), "{refused}");
    }
    // Text quoted from the redacted source still matches the real one.
    let patched = fixture
        .tool(
            "patch_config_source",
            json!({"target":"\"server\": \"192.0.2.1\"","replacement":"\"server\": \"192.0.2.2\"","dry_run":true}),
        )
        .await;
    assert_eq!(patched["structuredContent"]["matches"], 1, "{patched}");
    fixture.shutdown().await;
}
