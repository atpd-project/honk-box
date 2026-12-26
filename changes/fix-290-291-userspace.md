Fixed

- A reload closes connections of the userspace router (Windows, `tun`) and of server inbounds when the new configuration no longer covers them: all of them after a change of rules or groups, otherwise those that use a removed or edited node. This needs the Clash or native API, or a group with `interrupt_exist_connections`; otherwise a reload still leaves them open. (#290)
- A reload of the userspace router no longer empties groups with `providers` until the next subscription refresh.
- `mixed` and `http` inbounds answer an HTTP proxy request that routing blocks with `403 Forbidden`, and one whose target cannot be reached with `502 Bad Gateway`. They used to close the connection without a reply, and still do when honk had to accept a `CONNECT` first to sniff it. (#291)
- On Windows, `process_name` rules match SOCKS5 UDP clients, and IPv4 clients of a listener on `[::]`. (#291)
