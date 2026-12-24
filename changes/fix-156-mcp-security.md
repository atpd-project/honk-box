Security

- Anonymous MCP callers can no longer call `validate_config`, which previously bypassed the anonymous HTTP `POST` restriction and could trigger local `rule_set` path reads.
- MCP `query_dns` and `run_diagnostics(probe_domain)` now send `cache_mode: "bypass"`, so read-only MCP diagnostic queries do not write to the live DNS cache.
