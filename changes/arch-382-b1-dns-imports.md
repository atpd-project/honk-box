Changed

- Unwrap `h2::Error::get_io()` inside `honk_transport::error::find_packet_rejection` (and re-export `packet_rejection` / `is_packet_rejection` from `honk-outbound`) so HTTP/2 packet rejections are detected identically without going through `honk-outbound` (#382 B1).
- Import `honk-adapter` and `honk-transport` types directly in `honk-dns` instead of via `honk_outbound::` re-exports, lowering the `honk-dns -> honk_outbound::` reverse-dependency ceiling from `138` to `20` (#382 B1).
