# MCP (Model Context Protocol) Reference

`honk` exposes its control and diagnostic surface through the [Model Context Protocol (MCP)](https://modelcontextprotocol.io/) in two modes:

1. **Embedded HTTP endpoint (`POST /mcp`)** — built directly into `honk-core` (`honk-native-api`), dispatching in-process with zero extra hops.
2. **Stdio bridge (`honk-mcp`)** — standalone CLI binary that speaks MCP over stdio and proxies calls to one or more remote `honk-core` Native API endpoints over LAN or Tailscale.

Both modes share the same canonical tool definitions (`honk_adapter::mcp_tools::SHARED_MCP_TOOL_SPECS`, **43 tools**), `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`), `structuredContent` on object tool results, read-only resources (`SHARED_MCP_RESOURCES`), reusable prompts (`SHARED_MCP_PROMPTS`), and the same fail-closed read-only allowlist (`honk_adapter::is_read_only_mcp_tool`). Automated unit tests assert zero drift against `SHARED_MCP_TOOLS` and validate descriptions, `inputSchema`, resources, and prompts.

## Embedded vs. Stdio

| Aspect | Embedded (`POST /mcp`) | Stdio bridge (`honk-mcp`) |
| --- | --- | --- |
| Transport | Streamable HTTP (`POST /mcp`) | JSON-RPC over stdin/stdout |
| Target devices | Local `honk-core` instance | One or more remote profiles in `config.toml` |
| Shared tools | All 43 tools in `SHARED_MCP_TOOLS` ([30 in the userspace engine](#userspace-engine-windows)) | All 43 tools in `SHARED_MCP_TOOLS` (with optional `device` parameter) |
| Extra tools | None | `list_devices` (lists configured device names and URLs without secrets) |
| Read-only gate | `services[type="mcp"].read_only: true` | `--read-only` CLI flag |
| `watch_events` transport | In-process subscription on `observation.events` | Bounded chunked SSE over `GET /api/v1/events` |

## Userspace Engine (Windows)

Windows, and every build without the `ebpf` feature on Unix, serves the same endpoint with 30 of the 43 tools, all resources and all prompts:

- **Read-only:** `get_status`, `get_config`, `validate_config`, `trace_route`, `list_rules`, `list_rule_sets`, `list_dns_rules`, `list_dns_cache`, `query_dns`, `list_groups`, `get_group`, `list_nodes`, `get_node`, `list_providers`, `list_connections`, `get_memory`, `get_outbounds`, `get_tailscale_status`, `get_datapath_diagnostics` and `run_diagnostics`.
- **Mutating:** `set_mode`, `select_group_node`, `probe_delay` (kind `http`), `close_connection`, `close_all_connections`, `flush_dns_cache`, `reload_config`, `refresh_provider`, `update_config_source` and `patch_config_source`.

With the MCP `secret` alone, the two configuration tools cannot change the `native_api`, `clash_api` or `services` settings, and refuse every edit while the file holds the secret of `native_api`, `clash_api` or a `services` entry of type `api`; use the Native API secret for that.

The other tools are not listed, and a call to one is an error. `run_diagnostics` passes the datapath check when the TUN and every configured inbound run; it does not expect eBPF. The [userspace routes](./api.md#userspace-engine) describe the results.

## Security & `read_only` Recommendation

- **Start in `read_only` mode.** Enable `read_only: true` (embedded) or `--read-only` (stdio) when attaching AI assistants for troubleshooting, log inspection, routing traces, and diagnostics. Only disable `read_only` when you explicitly want the assistant to mutate modes, group selections, config sources, or runtime settings.
- **Keep secrets out of config snippets.** Never embed bearer tokens directly in shared documentation or VCS. Pass secrets via environment variables or local non-committed config files.
- **Redaction is always on.** `get_config` and `honk://config` return metadata only. `get_config(include_source=true)` adds the primary source with passwords, keys, UUIDs, tokens, user names, headers and share links replaced by `<redacted>`; an HTTP(S) URL keeps only its host. A source with comments or other non-JSON text is withheld whole. `update_config_source` and `patch_config_source` refuse text that contains `<redacted>`, so the placeholder never overwrites a real value.
- **Redaction is a filter, not a guarantee.** A credential under an unusual key, in a tag or in a file path is not recognized. A client that may edit the configuration can also work out hidden values, for example by testing text with `patch_config_source`. Use `read_only` for a client that must not learn them.
- **Restrict exposure to loopback or Tailscale.** Bind Native API to `127.0.0.1` or the host's Tailscale interface rather than `0.0.0.0`. Example Tailscale ACL policy restricting port `9080` to trusted operator devices:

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

## Client Setup Examples

### Stdio bridge (`honk-mcp`)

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

### Embedded Streamable HTTP (`POST /mcp`)

Both the stdio bridge (`service/mcp` + `mcp` CLI subcommand) and the embedded HTTP endpoint (`POST /mcp` in `honk-native-api`) are gated by the opt-in `mcp` Cargo feature. In a build without `mcp`, enabling `services[type="mcp"]` fails closed with `"mcp is not included in this build, rebuild with --features mcp"`.

Enable the `mcp` service alongside Native API in `honk`'s JSON config:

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

Point an HTTP-capable MCP client at `http://<host>:9080/mcp` with header `Authorization: Bearer <your-mcp-token>`.

The MCP `secret` opens only the MCP path; the rest of the Native API refuses it. It is not a weaker credential: through the tools it can change the configuration, unless `read_only` is `true`. The Native API credential (its `secret`, or a password-login session) opens the MCP path too. Without an MCP `secret`, only that credential does. Without either, the endpoint follows the anonymous settings of [`native_api`](./experimental.md#native_api).

Set `listen` (for example `"127.0.0.1:9081"`) to serve MCP on its own address, with the same credentials. The `deny_public` and `allow_tailscale` settings of the MCP service apply only to that address; on the shared listener those of `native_api` apply. That address serves nothing but MCP. On Windows and in the userspace engine it admits callers without any credential only on a loopback address.

MCP results show a pending Tailscale login URL as `<redacted>`. Anonymous callers cannot use `query_dns`, or `run_diagnostics` with `probe_domain`, because those send DNS queries; `trace_route`, whose request quota all callers share; or `validate_config`, which can read local rule-set files. `query_dns` and `probe_domain` neither read nor fill the DNS cache. Use `list_dns_cache` to see cached answers. A tool result larger than 16 MiB, or replies to one batch that exceed it together, are an error; narrow it with `limit`, `filter` or `detail`.

## Tool Overview (43 Shared Tools + 1 Stdio-Only)

### Read-Only Diagnostic Tools (28 shared + `list_devices`)

- **Health & self-check**: `get_status`, `run_diagnostics` (one-shot `pass`/`warn`/`fail`/`unknown` check across runtime, datapath, groups, nodes, rules, rule sets, DNS rules, Tailscale, and optional `probe_domain`; warns when rules or DNS rules are empty; `unknown` means that the server does not report the value), `get_datapath_diagnostics`, `get_memory`, `get_outbounds`, `get_tailscale_status`.
- **Events & logs**: `watch_events` (bounded long-poll; `timeout_secs` 1–30 default 5, `max_events` 1–100 default 20; never streams indefinitely), `get_logs`, `get_dns_logs`.
- **Routing & DNS inspection**: `trace_route`, `list_rules`, `list_rule_sets`, `list_dns_rules`, `query_dns`, `list_dns_cache`.
- **Topology & traffic**: `list_groups`, `get_group`, `list_providers`, `list_nodes`, `get_node`, `list_connections`, `list_flows`, `get_flow`.
- **Config & operations**: `get_config`, `validate_config`, `list_config_revisions`, `get_runtime_settings`, `get_operation`.
- **Stdio-only**: `list_devices`.

### Mutating Control Tools (15 shared; blocked when `read_only` is enabled)

- **Runtime & traffic**: `set_mode`, `select_group_node`, `probe_delay`, `set_tailscale_exit_node`, `flush_dns_cache`, `close_connection`, `close_all_connections`, `patch_runtime_settings`, `reauth_tailscale`.
- **Configuration & providers**: `reload_config`, `update_config_source`, `patch_config_source` (supports `dry_run: true` to validate without saving), `activate_config_revision`, `patch_group_config` (takes JSON Patch operations; supports `dry_run: true` to preview without saving), `refresh_provider`.

### Arguments and Concurrent Edits

- A call with an unknown argument, a wrong type or a missing required argument is refused. `dry_run: "true"` is an error, not a real write.
- `update_config_source` requires `if_match`: the `content_sha256` that `get_config` returned with the text you edited. If the file has changed since, the write is refused; read it again and redo the edit.
- `patch_config_source` and `patch_group_config` read the current revision themselves and do not write without it.
- `set_tailscale_exit_node` requires `exit_node`; pass `null` or an empty string to clear it.

## Resources & Prompts

- **Resources (`resources/list`, `resources/read`)**: `honk://runtime`, `honk://config`, `honk://groups`, `honk://rules`, `honk://rule-sets`, `honk://dns/rules` (all return `application/json`).
- **Prompts (`prompts/list`, `prompts/get`)**: `diagnose_connectivity`, `explain_domain_routing`, `review_config_health`.

See also [Native API & Clash API reference](./api.md) and [CLI reference](./cli.md).
