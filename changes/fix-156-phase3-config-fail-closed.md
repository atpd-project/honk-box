Fixed

- Reject unknown fields on `direct`/`block`/`dns` outbounds, `inbounds[].users[]`, `services[]` (including unsupported sing-box `derp` options), and `certificate_providers[]` instead of silently dropping them. A `vmess` user may still carry `"alterId": 0`.
- Reject non-default `route.find_neighbor` (`true`) and non-empty `route.dhcp_lease_files` instead of accepting them with no runtime consumer.
