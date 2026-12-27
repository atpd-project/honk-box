Changed

- Box fallback userspace copy futures out of `relay_bidirectional_with_reply_prefix` and `relay_tcp_splice_tracked` so idle spliced TCP connections do not retain 8 KiB inline relay buffers per task, and remove the 16 MiB forced `yield_now()` while enabling `SPLICE_F_MOVE` on both splice directions.
