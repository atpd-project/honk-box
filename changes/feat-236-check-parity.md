Fixed

- `honk-box check` accepts Clash modes from `experimental.clash_api.mode_list` in route rules.
- Without `mode_list`, custom Clash modes are the ones that rules and `default_mode` name, as in sing-box. Such a configuration used to be refused.
- `honk-box check` accepts a remote rule set that has not been downloaded yet. It names the rule set and checks it as empty.
- These sing-box options load: `dns.optimistic` as an object, `experimental.cache_file.store_fakeip`, `endpoint_independent_nat` of a `tun` inbound and `state_directory` of a `tailscale` endpoint. All but `optimistic.enabled` have no effect and give a warning.
- `path` and `cache_id` of `experimental.cache_file` give the `legacy-cache-file` warning the documentation describes.
