Security

- The userspace router (Windows, `tun` and server inbounds) no longer sends traffic direct when its rules do not compile or a rule names an undefined outbound. Startup fails or the reload is rejected in the first case; the traffic is blocked with a warning in the second, except port 53, which still goes direct.
- With `dns` configured, the userspace router no longer asks the operating system's resolver after a failed, empty or rejected lookup. Add a `"type": "local"` DNS server to use it on purpose.
- Userspace DNS servers honour their `detour`, DNS rules can use `rule_set`, and traffic `clash_mode` rules can use names from `mode_list`. A DNS server of type `tailscale`, or with an endpoint as its `detour`, does not work there; its lookups now fail with a warning at startup instead of going to the operating system.
- Rules, `route.final` and DNS detours can name a `direct` or `block` outbound by its own tag.
