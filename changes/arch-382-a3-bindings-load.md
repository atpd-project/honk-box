Internal

- TC program verification and startup prebinding moved out of `bindings.rs` into `bindings/load.rs`, so no production file exceeds the size limit. No behaviour change (#382 A3).
