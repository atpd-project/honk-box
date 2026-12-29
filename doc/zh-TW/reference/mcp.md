# MCP（Model Context Protocol）參考

`honk` 透過兩種方式對外提供 [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) 控制與診斷介面：

1. **內建 HTTP 端點（`POST /mcp`）**：內建於 `honk-core`（`honk-native-api`），行程內直接分發，無額外網路跳轉。
2. **Stdio 橋接器（`honk-mcp`）**：獨立命令列二進位檔，透過 stdio 對接 MCP 用戶端，並經由區域網路或 Tailscale 代理至一個或多個遠端 `honk-core` Native API。

兩種模式共享同一份單源工具定義（`honk_adapter::mcp_tools::SHARED_MCP_TOOL_SPECS`，共 **43 個工具**）、`annotations`（`readOnlyHint`、`destructiveHint`、`idempotentHint`、`openWorldHint`）、物件型回傳值的 `structuredContent`、唯讀資源（`SHARED_MCP_RESOURCES`）、可重複使用提示範本（`SHARED_MCP_PROMPTS`），以及同一套 fail-closed 唯讀白名單（`honk_adapter::is_read_only_mcp_tool`）。單元測試確保工具集與 `SHARED_MCP_TOOLS` 零漂移，並驗證 `description`、`inputSchema`、resources 與 prompts。

## 內建與 Stdio 差異

| 維度 | 內建（`POST /mcp`） | Stdio 橋接（`honk-mcp`） |
| --- | --- | --- |
| 傳輸方式 | Streamable HTTP（`POST /mcp`） | stdin/stdout JSON-RPC |
| 目標裝置 | 目前 `honk-core` 行程 | `config.toml` 中設定的一個或多個裝置 |
| 共享工具 | `SHARED_MCP_TOOLS` 全部 43 個（[使用者態引擎為 30 個](#使用者態引擎windows)） | `SHARED_MCP_TOOLS` 全部 43 個（附加可選 `device` 參數） |
| 獨有工具 | 無 | `list_devices`（列出裝置名稱與 URL，不回傳密鑰） |
| 唯讀門禁 | `services[type="mcp"].read_only: true` | `--read-only` 啟動參數 |
| `watch_events` 實作 | 行程內訂閱 `observation.events` | 基於 `GET /api/v1/events` 的有界分塊 SSE |

## 使用者態引擎（Windows）

Windows 以及所有未在 Unix 上啟用 `ebpf` feature 的建置也提供此端點，支援 43 個工具中的 30 個，以及全部資源與提示詞：

- **唯讀：** `get_status`、`get_config`、`validate_config`、`trace_route`、`list_rules`、`list_rule_sets`、`list_dns_rules`、`list_dns_cache`、`query_dns`、`list_groups`、`get_group`、`list_nodes`、`get_node`、`list_providers`、`list_connections`、`get_memory`、`get_outbounds`、`get_tailscale_status`、`get_datapath_diagnostics` 與 `run_diagnostics`。
- **修改：** `set_mode`、`select_group_node`、`probe_delay`（僅 `http`）、`close_connection`、`close_all_connections`、`flush_dns_cache`、`reload_config`、`refresh_provider`、`update_config_source` 與 `patch_config_source`。

只持有 MCP `secret` 時，兩個設定工具不能修改 `native_api`、`clash_api` 與 `services` 設定；如果檔案中有 `native_api`、`clash_api` 或 `api` 類型 `services` 條目的金鑰，則拒絕所有修改。此時請使用原生 API 的金鑰。

其他工具不會列出，呼叫時回傳錯誤。只要 TUN 與所有已設定的入站都在執行，`run_diagnostics` 的資料路徑檢查就會通過；它不要求 eBPF。結果格式見[使用者態引擎的路由](./api.md#使用者態引擎)。

## 安全與 `read_only` 建議

- **預設建議開啟 `read_only`。** 將 AI 助手用於排障、日誌分析、路由追蹤與健康自檢時，優先開啟 `read_only: true`（內建）或 `--read-only`（stdio）。僅在確實需要助手修改模式、切換節點、更新設定或調整執行期參數時才關閉唯讀保護。
- **避免明文密鑰入庫。** 不要將 Bearer Token 直接寫入共享設定或版本庫，建議透過環境變數或本機未提交的設定檔注入。
- **一律脫敏。** `get_config` 與 `honk://config` 只回傳中繼資料。`get_config(include_source=true)` 另外回傳主設定來源，其中的密碼、金鑰、UUID、權杖、使用者名稱、標頭與分享連結都替換為 `<redacted>`；HTTP(S) URL 只保留主機。含註解或其他非 JSON 內容的設定來源會整體隱藏。`update_config_source` 與 `patch_config_source` 拒絕包含 `<redacted>` 的文字，因此佔位符不會覆寫真實值。
- **脫敏是過濾，不是保證。** 位於不常見鍵名、標籤或檔案路徑中的憑證無法辨識。能夠編輯設定的用戶端也可以推斷出被隱藏的值，例如用 `patch_config_source` 試探文字。不應得知這些值的用戶端請使用 `read_only`。
- **僅暴露給迴環位址或 Tailscale。** 建議將 Native API 綁定到 `127.0.0.1` 或 Tailscale 介面，不要直接暴露至公網。以下 Tailscale ACL 範例僅允許受信任的維運裝置存取 `9080` 連接埠：

```json
{
  "acls": [
    {
      "action": "accept",
      "src": ["tag:operator"],
      "dst": ["tag:honk-node:9080"]
    }
  ]
}
```

## 用戶端設定範例

### Stdio 橋接（`honk-mcp`）

```json
{
  "mcpServers": {
    "honk": {
      "command": "honk-mcp",
      "args": ["--read-only"],
      "env": {
        "HONK_API_URL": "http://100.64.0.10:9080",
        "HONK_API_SECRET": "<your-bearer-token>"
      }
    }
  }
}
```

### 內建 Streamable HTTP（`POST /mcp`）

stdio 橋接（`service/mcp` 與 `mcp` CLI 子命令）和內建 HTTP 端點（`honk-native-api` 中的 `POST /mcp`）都由按需啟用的 `mcp` Cargo feature 門控。未編譯 `mcp` 時，啟用 `services[type="mcp"]` 會 fail-closed 報錯 `"mcp is not included in this build, rebuild with --features mcp"`。

在 `honk` 的 JSON 設定中啟用 `mcp` 服務：

```json
{
  "services": [
    {
      "type": "mcp",
      "enabled": true,
      "secret": "<your-mcp-token>",
      "read_only": true
    }
  ]
}
```

支援 HTTP MCP 的用戶端可直接連線 `http://<host>:9080/mcp`，並攜帶標頭 `Authorization: Bearer <your-mcp-token>`。

MCP 的 `secret` 只能存取 MCP 路徑，Native API 的其餘部分會拒絕它。它並不是權限較低的憑證：除非 `read_only` 為 `true`，否則可以透過工具修改設定。Native API 的憑證（其 `secret` 或密碼登入工作階段）也能存取 MCP 路徑。未設定 MCP `secret` 時，只接受該憑證。兩者都未設定時，端點遵循 [`native_api`](./experimental.md#native_api) 的匿名存取設定。

設定 `listen`（例如 `"127.0.0.1:9081"`）可讓 MCP 使用獨立位址，憑證規則相同。MCP 服務的 `deny_public` 與 `allow_tailscale` 只對該位址生效；共用監聽位址時，以 `native_api` 的設定為準。該位址只提供 MCP。在 Windows 與使用者態引擎中，只有當它是 loopback 位址時，才允許不帶任何憑證的存取。

MCP 結果中，待完成的 Tailscale 登入 URL 顯示為 `<redacted>`。匿名呼叫者不能使用 `query_dns`，也不能在 `run_diagnostics` 中使用 `probe_domain`，因為它們會送出 DNS 查詢；也不能使用 `trace_route`，因為它的請求配額由所有呼叫者共用；也不能使用 `validate_config`，因為它可以讀取本機規則集檔案。`query_dns` 和 `probe_domain` 既不讀取也不寫入 DNS 快取。要檢視快取的回應，請使用 `list_dns_cache`。超過 16 MiB 的工具結果，或合計超過 16 MiB 的同一批回覆，都會回報錯誤；請用 `limit`、`filter` 或 `detail` 縮小範圍。

## 工具總覽（43 個共享 + 1 個 stdio 獨有）

### 唯讀診斷工具（28 個共享 + `list_devices`）

- **健康與自檢**：`get_status`、`run_diagnostics`（一次性 `pass`/`warn`/`fail`/`unknown` 自檢，涵蓋 runtime、datapath、groups、nodes、rules、rule_sets、dns_rules、tailscale 及可選 `probe_domain`；`rules` 或 `dns_rules` 為 0 時標記 `warn`；`unknown` 表示伺服器沒有回報該值）、`get_datapath_diagnostics`、`get_memory`、`get_outbounds`、`get_tailscale_status`。
- **事件與日誌**：`watch_events`（有界長輪詢，`timeout_secs` 1–30 預設 5，`max_events` 1–100 預設 20，絕不無限串流掛起）、`get_logs`、`get_dns_logs`。
- **路由與 DNS 解釋**：`trace_route`、`list_rules`、`list_rule_sets`、`list_dns_rules`、`query_dns`、`list_dns_cache`。
- **拓撲與流量**：`list_groups`、`get_group`、`list_providers`、`list_nodes`、`get_node`、`list_connections`、`list_flows`、`get_flow`。
- **設定與非同步操作**：`get_config`、`validate_config`、`list_config_revisions`、`get_runtime_settings`、`get_operation`。
- **stdio 獨有**：`list_devices`。

### 變更控制工具（15 個共享；開啟 `read_only` 時全部攔截）

- **執行期與連線**：`set_mode`、`select_group_node`、`probe_delay`、`set_tailscale_exit_node`、`flush_dns_cache`、`close_connection`、`close_all_connections`、`patch_runtime_settings`、`reauth_tailscale`。
- **設定與訂閱源**：`reload_config`、`update_config_source`、`patch_config_source`（支援 `dry_run: true` 僅驗證不落盤）、`activate_config_revision`、`patch_group_config`（接收 JSON Patch 操作，支援 `dry_run: true` 僅預覽不落盤）、`refresh_provider`。

### 參數與並行編輯

- 含未知參數、型別錯誤或缺少必填參數的呼叫會被拒絕。`dry_run: "true"` 會回報錯誤，不會真正寫入。
- `update_config_source` 必須提供 `if_match`，即 `get_config` 隨原文一起回傳的 `content_sha256`。如果檔案在此之後已變更，寫入會被拒絕；請重新讀取後再編輯。
- `patch_config_source` 與 `patch_group_config` 會自行讀取目前的修訂版本；讀不到時不會寫入。
- `set_tailscale_exit_node` 必須提供 `exit_node`；傳入 `null` 或空字串表示清除。

## Resources 與 Prompts

- **Resources（`resources/list`、`resources/read`）**：`honk://runtime`、`honk://config`、`honk://groups`、`honk://rules`、`honk://rule-sets`、`honk://dns/rules`（皆回傳 `application/json`）。
- **Prompts（`prompts/list`、`prompts/get`）**：`diagnose_connectivity`、`explain_domain_routing`、`review_config_health`。

另見 [Native API 與 Clash API 參考](./api.md) 與 [CLI 參考](./cli.md)。
