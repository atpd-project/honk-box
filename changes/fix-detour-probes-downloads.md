Fixed

- Health checks, delay tests, subscription and rule downloads, and other internal connections through an outbound with `detour` now go through the detour outbound. Checks and downloads used to refuse such an outbound, so a working server could be marked dead and its traffic dropped; raw TCP checks connected straight to its server. Without a check URL, raw TCP checks now leave its health unchanged. Native API `tcp_connect` probes report it as having no node address, as for a proxy chain.
