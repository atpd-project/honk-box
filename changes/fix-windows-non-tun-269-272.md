Fixed

- Plain `http://` requests through a `mixed` or `http` inbound reach the web server with the path alone (`GET /ok`), and with a `Host` header if the client sent none. Some servers refused the full URL.
- `honk-box generate tls-keypair` works on Windows and in builds without the `core` feature.
