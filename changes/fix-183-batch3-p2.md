Fixed

- V2Ray HTTP transport multi-host rotation is now scoped per outbound instead of sharing one global counter across all outbounds.
- A transport `host` array with non-string or empty entries, a non-string `host`, or a multi-value host on WebSocket/HTTPUpgrade transport now fails config load naming the entry instead of silently dropping hosts.
- Route rules carrying sing-box action options (`sniff` timeout, `resolve` strategy, `route-options`/`route` overrides, `reject` method, …) or combining an action with `outbound` now fail config load instead of silently dropping the option or action; bare `sniff`/`resolve`/`hijack-dns`/`route-options` rules still load with a warning that states the concrete consequence.
