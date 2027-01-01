Internal

- `honk-dns` asks for outbound paths and reports its exchanges through the `DnsPaths` contract in `honk-adapter`, which `honk-group` implements, and no longer depends on `honk-group`. No behaviour change; the `honk-dns -> honk_group::` ceiling drops from `41` to `0` (#382 B4b).
