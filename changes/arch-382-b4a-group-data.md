Changed

- Move the plain selection and dial data that `honk-dns` reads out of `honk-group` into `honk-config` and `honk-adapter`, and the control APIs' selection values into `honk-group`. `honk-group` still exports the moved types.
- Remove the live group and router handles of the DNS upstream pool, which each generation's snapshots had already replaced. Behaviour is unchanged; the `honk-dns -> honk_group::` ceiling drops from `53` to `41` (#382 B4a).
