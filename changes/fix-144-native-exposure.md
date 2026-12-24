Security

- On Windows and in the userspace engine, an MCP service with its own `listen` address is served only there. It used to be mounted on the native API's address instead.
- On Windows and in the userspace engine, web pages may read API replies only from origins listed in `native_api.allow_origins`. A control panel hosted on another origin must be added there.
- On Windows and in the userspace engine, `/api/v1/reload` accepts only the configuration file the process was started with, and anonymous callers no longer see rule-set paths or the full rule-set URLs.
- Anonymous callers no longer see the pending Tailscale login URL, observed endpoints or peers, and MCP results never show that login URL.
- Anonymous MCP callers can no longer send DNS queries with `query_dns` or `run_diagnostics`.
- A failure to bind the separate MCP address no longer leaves the native API listener running, and one MCP tool result is limited to 16 MiB.
