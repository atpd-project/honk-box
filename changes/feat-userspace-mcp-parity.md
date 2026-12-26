Added

- The userspace engine (Windows, builds without `core`) serves 30 of the 43 shared MCP tools, all MCP resources and prompts, and the Native API routes behind them, including `/version`, `/capabilities`, `/runtime/memory`, `/nodes`, `/rules`, `/dns/rules`, routing traces, DNS queries, probes, and reading, checking and editing the configuration file.
- `GET /api/v1/x-honk/datapath/diagnostics` names its `backend` (`ebpf`, `tun` or `userspace_proxy`). Without eBPF it reports the inbounds, the TUN adapter, traffic totals and the process's real memory, also on Windows.
- `run_diagnostics` judges an engine without eBPF by whether its TUN and inbounds run, instead of warning about eBPF.
- The userspace MCP tool `select_group_node` takes `group_id` and `member_id` like everywhere else, instead of `group` and `node`.
- A routing trace evaluates rules with `invert`, and rule lists show what such a rule negates.
