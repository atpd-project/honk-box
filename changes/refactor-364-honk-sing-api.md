Internal

- Move the sing-box `services[type=api]` implementation from `honk-clash-api` into the new `honk-sing-api` crate; it always calls the engine directly instead of the in-process Clash routes, and `v2ray_api` builds without `clash_api` no longer contain `honk-clash-api`.
- Opening the sing-box dashboard page at the moment its first download finished no longer returns an empty page.
