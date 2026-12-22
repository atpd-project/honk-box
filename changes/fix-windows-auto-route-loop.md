Fixed

- On Windows, with `--auto-route` or a `tun` inbound with `auto_route`, connections routed `direct` no longer go back into honk's own TUN and loop. honk's own DNS queries are covered too. Such a connection now fails at once when the PC has no network besides the TUN.
