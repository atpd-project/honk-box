Security

- A node with ECH refuses to connect when its ECH settings have no supported parameters or TLS 1.3 is disabled, instead of connecting without ECH and showing the server name.
- The Clash API refuses to start on a non-loopback address without a `secret`. Set `experimental.clash_api.secret`, or bind `127.0.0.1`.
- In password mode, creating the first administrator from another device needs the one-time token printed in the log. Setup from the same machine is unchanged.
