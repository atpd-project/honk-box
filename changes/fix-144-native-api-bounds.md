Security

- `native_api.config_write` needs `secret` or `password_auth`. With only `deny_public` it passed validation although every write was refused.
- A Native API or MCP `secret` shorter than 8 bytes fails validation on a non-loopback address, and startup warns that credentials on such an address are sent unencrypted.
- The Native API no longer serves hidden files such as `.env` from the UI directory.
- A node or provider change that is still running after 30 seconds is reported as unknown, not as not written.
- A configuration dependency that cannot be read during a reload no longer switches off dependency tracking, and the log says so.
- A probe whose cleanup hangs is reported as failed after 15 seconds instead of blocking its target forever.
- `GET /logs` snapshots leave out records past their retention time, and every configuration write through the API is logged with its source and caller.
