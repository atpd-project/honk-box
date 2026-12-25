Fixed

- Plain `http://` requests through a `mixed` or `http` inbound reach the web server with the path alone (`GET /ok`), and with a `Host` header if the client sent none. Some servers refused the full URL.
- Without the gateway engine, as on Windows, reloading a configuration that fails validation or names an undefined outbound is refused, and the running configuration stays. The Clash API and the native API answer 400 with the reason; the Clash API used to answer 204.
- `honk-box generate tls-keypair` works on Windows and in builds without the `core` feature.
