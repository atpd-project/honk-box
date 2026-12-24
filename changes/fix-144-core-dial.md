Fixed

- On Windows, with `tun` and for server inbounds, a URLTest group tries up to three other members when the selected one cannot be reached, before any data is sent.
- Failed and successful connections there now count for node health, as they do on the gateway. A destination refused by the proxy does not count against the node.
- A direct connection to a domain tries every resolved address, not only the first.
- Setting up a TCP connection, including the process and DNS lookups, ends after four times `connect_timeout_ms`, and at least 10 seconds.
- A failed proxy connection keeps its error kind, such as refused or timed out.
