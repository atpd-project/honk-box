Removed

- The Clash API is gone, together with the `clash_api` build feature. `experimental.clash_api` accepts only `default_mode` and `mode_list`; any other setting is refused with an error that points to `experimental.native_api`.
- `honk-box api` no longer has `status`, `version`, `outbounds`, `group`, `mode`, `connection` and `reload`, which spoke only to the Clash API. `honk-box reload` still reloads.
- The `v2ray_api` build feature is now called `sing_api`. It still adds the sing-box `services[type=api]`, whose dashboard now also shows logs, and the release packages still do not include it.
