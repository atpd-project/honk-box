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
            json!({"content":"{\"password\":\"<redacted>\"}"}),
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
