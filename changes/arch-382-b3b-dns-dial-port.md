Changed

- `honk-dns` dials through the `DnsDialer` contract in `honk-adapter` instead of calling `honk-outbound`, which now implements it. Queries through a node behave as before; the `honk-dns -> honk_outbound::` ceiling drops from `11` to `0` (#382 B3b).
