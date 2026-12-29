Fixed

- Tear down and rebuild direct UDP DNS `UdpPool` shards after socket-invalidating local errors: handle `libc::SO_EE_ORIGIN_LOCAL` `MSG_ERRQUEUE` errors and Unix `EACCES` in `send_invalidated_socket`, wake `receive_loop` immediately via `Notify` on `stop()`/`close()`, and evict stopped shards with a single transparent rebuild in `exchange_udp_shards` (#376).
