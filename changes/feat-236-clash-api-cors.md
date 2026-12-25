Added

- `experimental.clash_api.access_control_allow_origin` names the web pages that may use the Clash API. Browsers keep other sites from reading responses, and honk refuses their WebSocket connections. Without a `secret`, a page listed by its full origin may use the API.
- `experimental.clash_api.access_control_allow_private_network` lets a dashboard on a public site reach the API on a private address.
