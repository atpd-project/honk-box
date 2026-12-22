Fixed

- Proxied TCP connections through an outbound with `detour` now go through the detour outbound. They previously connected straight to the outbound's own server, while UDP already used the detour. Such outbounds are also no longer warmed up directly or kept as idle pooled streams. Health checks, delay tests and downloads through these outbounds still connect directly.
