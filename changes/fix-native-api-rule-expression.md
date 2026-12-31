Fixed

- Formatted JSON route rule expressions in `/api/v1/rules` and `/api/v1/routing/trace` in `sing-box` style (`key=val`, `key=[v1 v2]`, `&&`/`||`, `!(...)`), omitting non-condition metadata (`outbound`, `action`, `name`, `mark`, `_*` comments) and expanding `not` blocks per field instead of exposing raw JSON rule objects.
- Skipped non-routing action rules (`sniff`, `resolve`, `hijack-dns`, `route-options`) in `honk_config::json_edit::source_indices` so subsequent route rules align with their own source location and expression.
