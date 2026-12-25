Fixed

- UDP sessions of the userspace router (Windows and `tun`) and of server inbounds are now listed as connections and can be closed from the dashboard or the API. Switching a group with `interrupt_exist_connections` ends the ones it carried; the next packet opens a new session on the current route.
- A UDP session whose upstream failed, for example after a "port unreachable" reply, is reopened by the next packet. Before, `direct`, `tproxy`, Shadowsocks, Hysteria2, TUIC, Snell, VLESS, TrustTunnel and multiplexed inbounds kept sending into it without ever receiving again.
- The UDP session limit of `direct` and `tproxy` inbounds now also holds while every session is busy: the least recently used one ends. Multiplexed and TrustTunnel streams have a limit as well.
- Server inbounds wait briefly instead of using a full CPU core when the system has no free file descriptors for a new connection.
- `cloudflared` inbounds no longer report the tunnel ID as the authenticated user, because connections to the listener are not authenticated. A route rule that matched it with `auth_user` must match the `inbound` tag instead.
