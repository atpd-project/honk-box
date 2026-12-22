Fixed

- MCP configuration edits no longer overwrite a change made in the meantime. `update_config_source` now requires `if_match`, the `content_sha256` from `get_config`, and no edit is sent without a known revision.
- MCP tools refuse unknown arguments and wrong types. A `dry_run` of `"true"` or `1` used to perform the real write, and a misspelled `exit_node` used to clear the Tailscale exit node.
- `run_diagnostics` reads the values the API reports, so it no longer passes a failed runtime or datapath, an unresolved DNS probe or a disconnected Tailscale instance. It reports `unknown` for what the server does not say.
- `close_all_connections`, `select_group_node`, `query_dns` with record types, `patch_group_config`, `list_rule_sets`, the `list_connections` filter and limit, and `get_logs` in `honk-mcp` now work. `patch_group_config` takes a list of JSON Patch operations, and `select_group_node` uses `both` instead of `all`.
- A `patch_config_source` dry run on an included file now checks it together with the main file.
- The `suspend` and `resume` MCP tools and the `resolve` argument of `trace_route` are gone; the engine never supported them.
- The native API gains `GET /api/v1/rule-sets` and `GET /api/v1/x-honk/logs`.
