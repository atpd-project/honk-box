Fixed

- Shadowsocks inbounds with an older AEAD method accept every entry of `users`; only the first one, or only `password`, worked before.
- Taildrop stores a file only when the upload is complete, writes it to disk as it arrives, and refuses an upload without a length.
- Domain rules match a name written with a trailing dot, such as `example.com.`.
- AdGuard rules with many `*` no longer take exponential time to reject a name.
- Closing a bulk TLS connection after a write error no longer waits forever.
- MCP tools escape `&`, `=` and `+` in the values they put into a URL.
