# MCP（Model Context Protocol）參考

`honk` 透過兩種方式對外提供 [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) 控制與診斷介面：

1. **內建 HTTP 端點（`POST /mcp`）**：內建於 `honk-core`（`honk-native-api`），行程內直接分發，無額外網路跳轉。
2. **Stdio 橋接器（`honk-mcp`）**：獨立命令列二進位檔，透過 stdio 對接 MCP 用戶端，並經由區域網路或 Tailscale 代理至一個或多個遠端 `honk-core` Native API。

兩種模式共享同一份單源工具定義（`honk_adapter::mcp_tools::SHARED_MCP_TOOL_SPECS`，共 **45 個工具**）、`annotations`（`readOnlyHint`、`destructiveHint`、`idempotentHint`、`openWorldHint`）、物件型回傳值的 `structuredContent`、唯讀資源（`SHARED_MCP_RESOURCES`）、可重複使用提示範本（`SHARED_MCP_PROMPTS`），以及同一套 fail-closed 唯讀白名單（`honk_adapter::is_read_only_mcp_tool`）。單元測試確保工具集與 `SHARED_MCP_TOOLS` 零漂移，並驗證 `description`、`inputSchema`、resources 與 prompts。

## 內建與 Stdio 差異

| 維度 | 內建（`POST /mcp`） | Stdio 橋接（`honk-mcp`） |
| --- | --- | --- |
| 傳輸方式 | Streamable HTTP（`POST /mcp`） | stdin/stdout JSON-RPC |
| 目標裝置 | 目前 `honk-core` 行程 | `config.toml` 中設定的一個或多個裝置 |
| 共享工具 | `SHARED_MCP_TOOLS` 全部 45 個 | `SHARED_MCP_TOOLS` 全部 45 個（附加可選 `device` 參數） |
| 獨有工具 | 無 | `list_devices`（列出裝置名稱與 URL，不回傳密鑰） |
| 唯讀門禁 | `services[type="mcp"].read_only: true` | `--read-only` 啟動參數 |
| `watch_events` 實作 | 行程內訂閱 `observation.events` | 基於 `GET /api/v1/events` 的有界分塊 SSE |

## 安全與 `read_only` 建議

- **預設建議開啟 `read_only`。** 將 AI 助手用於排障、日誌分析、路由追蹤與健康自檢時，優先開啟 `read_only: true`（內建）或 `--read-only`（stdio）。僅在確實需要助手修改模式、切換節點、更新設定或調整執行期參數時才關閉唯讀保護。
- **避免明文密鑰入庫。** 不要將 Bearer Token 直接寫入共享設定或版本庫，建議透過環境變數或本機未提交的設定檔注入。
- **預設脫敏。** `get_config(include_source=true)` 及錯誤片段會自動脫敏 `auth_key`、密鑰與訂閱連結中的敏感參數。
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

在 `honk` 的 JSON 設定中啟用 `mcp` 服務：

```json
{
  "services": [
    {
      "type": "mcp",
      "read_only": true
    }
  ]
}
```

支援 HTTP MCP 的用戶端可直接連線 `http://<host>:9080/mcp`，並攜帶標頭 `Authorization: Bearer <your-bearer-token>`。

## 工具總覽（45 個共享 + 1 個 stdio 獨有）

### 唯讀診斷工具（28 個共享 + `list_devices`）

- **健康與自檢**：`get_status`、`run_diagnostics`（一次性 `pass`/`warn`/`fail` 自檢，涵蓋 runtime、datapath、groups、nodes、rules、rule_sets、dns_rules、tailscale 及可選 `probe_domain`；`rules` 或 `dns_rules` 為 0 時標記 `warn`）、`get_datapath_diagnostics`、`get_memory`、`get_outbounds`、`get_tailscale_status`。
- **事件與日誌**：`watch_events`（有界長輪詢，`timeout_secs` 1–30 預設 5，`max_events` 1–100 預設 20，絕不無限串流掛起）、`get_logs`、`get_dns_logs`。
- **路由與 DNS 解釋**：`trace_route`、`list_rules`、`list_rule_sets`、`list_dns_rules`、`query_dns`、`list_dns_cache`。
- **拓撲與流量**：`list_groups`、`get_group`、`list_providers`、`list_nodes`、`get_node`、`list_connections`、`list_flows`、`get_flow`。
- **設定與非同步操作**：`get_config`、`validate_config`、`list_config_revisions`、`get_runtime_settings`、`get_operation`。
- **stdio 獨有**：`list_devices`。

### 變更控制工具（17 個共享；開啟 `read_only` 時全部攔截）

- **執行期與連線**：`set_mode`、`select_group_node`、`probe_delay`、`set_tailscale_exit_node`、`flush_dns_cache`、`close_connection`、`close_all_connections`、`patch_runtime_settings`、`suspend`、`resume`、`reauth_tailscale`。
- **設定與訂閱源**：`reload_config`、`update_config_source`、`patch_config_source`（支援 `dry_run: true` 僅驗證不落盤）、`activate_config_revision`、`patch_group_config`（支援 `dry_run: true` 僅預覽不落盤）、`refresh_provider`。

## Resources 與 Prompts

- **Resources（`resources/list`、`resources/read`）**：`honk://runtime`、`honk://config`、`honk://groups`、`honk://rules`、`honk://rule-sets`、`honk://dns/rules`（皆回傳 `application/json`）。
- **Prompts（`prompts/list`、`prompts/get`）**：`diagnose_connectivity`、`explain_domain_routing`、`review_config_health`。

另見 [Native API 與 Clash API 參考](./api.md) 與 [CLI 參考](./cli.md)。
