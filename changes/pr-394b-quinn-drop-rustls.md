Internal

- Disable default `rustls-ring` and `platform-verifier` features on workspace `quinn` and `quinn-proto` (`default-features = false`, enabling only `runtime-tokio`, `ring`, `log`, `bloom` for `quinn` and `ring`, `log`, `bloom` for `quinn-proto`), keeping `quinn/rustls-ring` scoped strictly to test `[dev-dependencies]` and `honk-transport/test_util` (#394).
- Add `ci/check-rustls-guard.py` (with unit tests in `ci/test-check-rustls-guard.py`) to the ordinary-PR `lint` fast-gate lane so any regression reintroducing `rustls` via `quinn`, `quinn-proto`, `reqwest`, or non-ACME `hyper-rustls` paths fails CI immediately.
