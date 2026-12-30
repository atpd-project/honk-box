Internal

- Extracted the marked/routed BoringSSL HTTP/1.1 client from `honk-provider::marked_http` into `honk-transport::http_client` with a streaming `HttpTransport` trait, explicit `DialPolicy` (`MarkedDirect` / `ViaOutbound`), and URL/credential redaction helpers.
- Migrated all `marked_http` consumers (`honk-provider` subscriptions, remote rule-sets, geodata refreshes, `honk-clash-api` external UI and dashboard downloads, and `honk-box` WARP CLI) onto `honk-transport::http_client`.
- Migrated `honk-service` ACME (`instant-acme` via custom `HttpClient` adapter) and Cloudflare DNS-01 HTTPS requests onto `honk-transport::http_client`, dropping `hyper-rustls` from `instant-acme` and removing `reqwest` from `honk-service` and `honk-provider`.
- Tightened `ci/check-rustls-guard.py` (and `ci/test-check-rustls-guard.py`) to remove the temporary `instant-acme` allowlist and enforce strict zero `rustls` / `rustls-webpki` / `rustls-platform-verifier` / `hyper-rustls` across all shipped Linux feature sets including `acme`.
