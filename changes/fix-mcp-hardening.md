Security

- The MCP endpoint now asks for a credential whenever the native API or the MCP service has one: the MCP `secret`, or the native API's own credential. The MCP `secret` opens only the MCP path. An MCP client that sent no token must now send one.
- MCP tools and resources return configuration with credentials replaced by `<redacted>`, in the built-in endpoint and in `honk-mcp`. Source text is returned only by `get_config` with `include_source`, and an edit that contains the placeholder is refused.
- An MCP service with its own `listen` address now works beside the native API, and applies its own `deny_public` and `allow_tailscale` there.
- On Windows and in the userspace router, a native API or MCP listener without a secret refuses requests from web pages, and requests that reach it by a host name other than `localhost`, unless `allow_origins` or `allowed_hosts` lists them. A wrong credential is refused there too. Listeners reachable from other machines refuse every request until a secret or an anonymous setting is configured, `deny_public` is honoured, and an MCP service without `native_api` serves only MCP. Failed MCP tool calls there are marked with `isError`.
- An MCP `secret` with whitespace, commas or non-ASCII characters, or an MCP `path` with braces, is now a configuration error.
