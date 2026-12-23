Fixed

- On Linux, with a `tun` inbound that sets `auto_route`, connections routed `direct` no longer go back into honk's own TUN and loop. Proxy servers, DNS servers, downloads and WireGuard endpoints that use honk's default socket mark stay off the TUN too, over IPv4 and IPv6. An outbound with its own `routing_mark` still follows your own `ip rule` for that mark.
