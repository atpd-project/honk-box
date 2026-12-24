Fixed

- `tls.insecure` and `tls.alpn` of a DNS server take effect. The loader used to drop them with a warning.
- `dns.timeout` no longer logs that it is not implemented; it already set the query timeout.
- A `fakeip` DNS server fails loading with an error that names it. `dns.independent_cache` logs that it is deprecated.
