Fixed

- Align `suspend`/`resume` OpenAPI contract responses with `404 capability_not_supported` and advertise `runtime_mode` under discovery `links["x-honk"]`.
- Update the audited native SSE log target allowlist for the extracted `honk-native-api` and `honk-clash-api` crates, admitting `native HTTP listener recovered` and `native_api: rejected anonymous write request` while continuing to withhold remote `peer_ip`, `domain`, and rejection `status` values.
