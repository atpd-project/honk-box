Fixed

- On Windows and in the standalone userspace router, TCP and UDP sent to a group with `exit` now go through that exit. They previously connected through the selected member alone and skipped it.
- When such a group has no usable path, its traffic is now refused. It previously connected directly, without any proxy. This includes UDP when the exit cannot carry UDP through another server, such as SOCKS5 or Shadowsocks. DNS on port 53 still connects directly then, because Windows may be looking up the proxy servers themselves.
- Health checks there no longer connect straight to a server used only as an `exit`, which may accept connections only from the server before it.
