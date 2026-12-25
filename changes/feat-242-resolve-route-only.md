Changed

- A route rule with `"action": "resolve"` now looks the destination name up, as in sing-box, with `server`, `route_only` and its earlier name `match_only`. IP rules below it match the addresses found. Without `route_only` the outbound dials the addresses instead of the name. The rule used to be ignored with a warning; see the migration notes.
- An unsupported key on a `resolve`, `route-options` or `hijack-dns` rule fails loading, and `honk-box check` names it. Such keys used to be ignored.
