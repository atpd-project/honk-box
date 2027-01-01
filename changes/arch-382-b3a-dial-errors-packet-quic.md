Changed

- Move dial failure classification and the QUIC endpoint over a proxied packet transport from `honk-outbound` to `honk-transport` without changing behaviour. `honk-outbound` still exports them, `honk-dns` takes them from `honk-transport`, and the `honk-dns -> honk_outbound::` ceiling drops from `20` to `11` (#382 B3a).
