Changed

- Inject `SsmServerRegistry` / `SsmServerHandle` into `honk_service::ssmapi::SsmApiService` from `honk-core` (`box_runtime.rs`), removing `honk-service`'s dependency on `honk-inbound` and lowering the `honk-service -> honk_inbound::` reverse-dependency ceiling from `1` to `0` (#382 B8).
