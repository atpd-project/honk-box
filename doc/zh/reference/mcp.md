# MCP（Model Context Protocol）参考

`honk` 通过两种方式对外提供 [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) 控制与诊断接口：

1. **内置 HTTP 端点（`POST /mcp`）**：内置于 `honk-core`（`honk-native-api`），进程内直接分发，无额外网络跳转。
2. **Stdio 桥接器（`honk-mcp`）**：独立命令行二进制，通过 stdio 对接 MCP 客户端，并经由局域网或 Tailscale 代理至一个或多个远端 `honk-core` Native API。

两种模式共享同一份单源工具定义（`honk_adapter::mcp_tools::SHARED_MCP_TOOL_SPECS`，共 **43 个工具**）、`annotations`（`readOnlyHint`、`destructiveHint`、`idempotentHint`、`openWorldHint`）、对象型返回值的 `structuredContent`、只读资源（`SHARED_MCP_RESOURCES`）、可复用提示模板（`SHARED_MCP_PROMPTS`），以及同一套 fail-closed 只读白名单（`honk_adapter::is_read_only_mcp_tool`）。单元测试确保工具集与 `SHARED_MCP_TOOLS` 零漂移，并校验 `description`、`inputSchema`、resources 与 prompts。

## 内置与 Stdio 差异

| 维度 | 内置（`POST /mcp`） | Stdio 桥接（`honk-mcp`） |
| --- | --- | --- |
| 传输方式 | Streamable HTTP（`POST /mcp`） | stdin/stdout JSON-RPC |
| 目标设备 | 当前 `honk-core` 进程 | `config.toml` 中配置的一个或多个设备 |
| 共享工具 | `SHARED_MCP_TOOLS` 全部 43 个（[用户态引擎为 30 个](#用户态引擎windows)） | `SHARED_MCP_TOOLS` 全部 43 个（附加可选 `device` 参数） |
| 独有工具 | 无 | `list_devices`（列出设备名与 URL，不返回密钥） |
| 只读门禁 | `services[type="mcp"].read_only: true` | `--read-only` 启动参数 |
| `watch_events` 实现 | 进程内订阅 `observation.events` | 基于 `GET /api/v1/events` 的有界分块 SSE |

## 用户态引擎（Windows）

Windows 以及所有未在 Unix 上启用 `ebpf` feature 的构建也提供该端点，支持 43 个工具中的 30 个，以及全部资源和提示词：

- **只读：** `get_status`、`get_config`、`validate_config`、`trace_route`、`list_rules`、`list_rule_sets`、`list_dns_rules`、`list_dns_cache`、`query_dns`、`list_groups`、`get_group`、`list_nodes`、`get_node`、`list_providers`、`list_connections`、`get_memory`、`get_outbounds`、`get_tailscale_status`、`get_datapath_diagnostics` 和 `run_diagnostics`。
- **修改：** `set_mode`、`select_group_node`、`probe_delay`（仅 `http`）、`close_connection`、`close_all_connections`、`flush_dns_cache`、`reload_config`、`refresh_provider`、`update_config_source` 和 `patch_config_source`。

只持有 MCP `secret` 时，两个配置工具不能修改 `native_api`、`clash_api` 和 `services` 设置；如果文件中有 `native_api`、`clash_api` 或 `api` 类型 `services` 条目的密钥，则拒绝所有修改。此时请使用原生 API 的密钥。

其他工具不会列出，调用时返回错误。只要 TUN 和所有已配置的入站都在运行，`run_diagnostics` 的数据路径检查就会通过；它不要求 eBPF。结果格式见[用户态引擎的路由](./api.md#用户态引擎)。

## 安全与 `read_only` 建议

- **默认建议开启 `read_only`。** 将 AI 助手用于排障、日志分析、路由追踪和健康自检时，优先开启 `read_only: true`（内置）或 `--read-only`（stdio）。仅在确实需要助手修改模式、切换节点、更新配置或调整运行时参数时才关闭只读保护。
- **避免明文密钥入库。** 不要将 Bearer Token 直接写入共享配置或版本库，建议通过环境变量或本地未提交的配置文件注入。
- **始终脱敏。** `get_config` 与 `honk://config` 只返回元数据。`get_config(include_source=true)` 额外返回主配置源，其中的密码、密钥、UUID、令牌、用户名、请求头和分享链接都替换为 `<redacted>`；HTTP(S) URL 只保留主机。含注释或其他非 JSON 内容的配置源会整体隐藏。`update_config_source` 与 `patch_config_source` 拒绝包含 `<redacted>` 的文本，因此占位符不会覆盖真实值。
- **脱敏是过滤，不是保证。** 位于不常见键名、标签或文件路径中的凭据无法识别。能够编辑配置的客户端也可以推断出被隐藏的值，例如用 `patch_config_source` 试探文本。不应获知这些值的客户端请使用 `read_only`。
- **仅暴露给回环地址或 Tailscale。** 建议将 Native API 绑定到 `127.0.0.1` 或 Tailscale 网卡，不要直接暴露至公网。以下 Tailscale ACL 示例仅允许受信任的运维设备访问 `9080` 端口：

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

## 客户端配置示例

### Stdio 桥接（`honk-mcp`）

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

### 内置 Streamable HTTP（`POST /mcp`）

stdio 桥接（`service/mcp` 与 `mcp` CLI 子命令）和内置 HTTP 端点（`honk-native-api` 中的 `POST /mcp`）都由按需启用的 `mcp` Cargo feature 门控。未编译 `mcp` 时，启用 `services[type="mcp"]` 会 fail-closed 报错 `"mcp is not included in this build, rebuild with --features mcp"`。

在 `honk` 的 JSON 配置中启用 `mcp` 服务：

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

支持 HTTP MCP 的客户端可直接连接 `http://<host>:9080/mcp`，并携带请求头 `Authorization: Bearer <your-mcp-token>`。

MCP 的 `secret` 只能访问 MCP 路径，Native API 的其余部分会拒绝它。它并不是权限更低的凭据：除非 `read_only` 为 `true`，否则可以通过工具修改配置。Native API 的凭据（其 `secret` 或密码登录会话）也能访问 MCP 路径。未设置 MCP `secret` 时，只接受该凭据。两者都未设置时，端点遵循 [`native_api`](./experimental.md#native_api) 的匿名访问设置。

设置 `listen`（例如 `"127.0.0.1:9081"`）可让 MCP 使用独立地址，凭据规则相同。MCP 服务的 `deny_public` 与 `allow_tailscale` 只对该地址生效；共用监听地址时，以 `native_api` 的设置为准。该地址只提供 MCP。在 Windows 和用户态引擎中，只有当它是 loopback 地址时，才允许不带任何凭据的访问。

MCP 结果中，待完成的 Tailscale 登录 URL 显示为 `<redacted>`。匿名调用者不能使用 `query_dns`，也不能在 `run_diagnostics` 中使用 `probe_domain`，因为它们会发出 DNS 查询；也不能使用 `trace_route`，因为它的请求配额由所有调用者共用；也不能使用 `validate_config`，因为它可以读取本地规则集文件。`query_dns` 和 `probe_domain` 既不读取也不写入 DNS 缓存。要查看缓存的应答，请使用 `list_dns_cache`。超过 16 MiB 的工具结果，或合计超过 16 MiB 的同一批回复，都会报错；请用 `limit`、`filter` 或 `detail` 缩小范围。

## 工具总览（43 个共享 + 1 个 stdio 独有）

### 只读诊断工具（28 个共享 + `list_devices`）

- **健康与自检**：`get_status`、`run_diagnostics`（一次性 `pass`/`warn`/`fail`/`unknown` 自检，覆盖 runtime、datapath、groups、nodes、rules、rule_sets、dns_rules、tailscale 及可选 `probe_domain`；`rules` 或 `dns_rules` 为 0 时标记 `warn`；`unknown` 表示服务端没有报告该值）、`get_datapath_diagnostics`、`get_memory`、`get_outbounds`、`get_tailscale_status`。
- **事件与日志**：`watch_events`（有界长轮询，`timeout_secs` 1–30 默认 5，`max_events` 1–100 默认 20，绝不无限流式挂起）、`get_logs`、`get_dns_logs`。
- **路由与 DNS 解释**：`trace_route`、`list_rules`、`list_rule_sets`、`list_dns_rules`、`query_dns`、`list_dns_cache`。
- **拓扑与流量**：`list_groups`、`get_group`、`list_providers`、`list_nodes`、`get_node`、`list_connections`、`list_flows`、`get_flow`。
- **配置与异步操作**：`get_config`、`validate_config`、`list_config_revisions`、`get_runtime_settings`、`get_operation`。
- **stdio 独有**：`list_devices`。

### 变更控制工具（15 个共享；开启 `read_only` 时全部拦截）

- **运行时与连接**：`set_mode`、`select_group_node`、`probe_delay`、`set_tailscale_exit_node`、`flush_dns_cache`、`close_connection`、`close_all_connections`、`patch_runtime_settings`、`reauth_tailscale`。
- **配置与订阅源**：`reload_config`、`update_config_source`、`patch_config_source`（支持 `dry_run: true` 仅校验不落盘）、`activate_config_revision`、`patch_group_config`（接收 JSON Patch 操作，支持 `dry_run: true` 仅预览不落盘）、`refresh_provider`。

### 参数与并发编辑

- 含未知参数、类型错误或缺少必填参数的调用会被拒绝。`dry_run: "true"` 会报错，不会真正写入。
- `update_config_source` 必须提供 `if_match`，即 `get_config` 随原文一起返回的 `content_sha256`。如果文件在此之后已改变，写入会被拒绝；请重新读取后再编辑。
- `patch_config_source` 与 `patch_group_config` 会自行读取当前修订版本；读不到时不会写入。
- `set_tailscale_exit_node` 必须提供 `exit_node`；传入 `null` 或空字符串表示清除。

## Resources 与 Prompts

- **Resources（`resources/list`、`resources/read`）**：`honk://runtime`、`honk://config`、`honk://groups`、`honk://rules`、`honk://rule-sets`、`honk://dns/rules`（均返回 `application/json`）。
- **Prompts（`prompts/list`、`prompts/get`）**：`diagnose_connectivity`、`explain_domain_routing`、`review_config_health`。

另见 [Native API 与 Clash API 参考](./api.md) 和 [CLI 参考](./cli.md)。
