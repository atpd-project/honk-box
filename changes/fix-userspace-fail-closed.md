Fixed

- On Windows and in the standalone userspace router, a group with no usable server now refuses traffic. It previously connected directly, without any proxy and without an error. Set `"final": "direct"` on the group to keep going direct; that setting now works there. UDP sent to a group whose servers all lack UDP support is refused too. DNS on port 53 still connects directly then, because Windows may be looking up the proxy servers themselves.
- Health checks there no longer mark working UDP-only servers dead, such as Hysteria2, TUIC, WireGuard and HTTP/3 ones. They tried a plain TCP connection, which those servers do not accept. The health of such servers is now left unchanged, so `fallback` and `urltest` groups do not leave one that stops working.
- On Windows, a proxy server given by hostname is now looked up through Windows itself. The lookup previously read `/etc/resolv.conf`, which Windows does not have. In TUN mode, that lookup can still time out while the group carrying DNS needs the same server; use an IP address there.
- IPv6 destinations there now use a group's servers when only IPv4 health is good.
