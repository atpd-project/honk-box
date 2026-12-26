Changed

- Server-side gRPC and XHTTP HTTP/2 inbounds start with a 64 KiB stream / 128 KiB connection window and dynamically expand to 1 MiB (capped at 64 concurrent large-window connections) once sustained traffic is observed, while enforcing `max_concurrent_streams` (128) and `max_header_list_size` (16 KiB).
