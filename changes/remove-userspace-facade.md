Changed
- Remove the retired `crates/honk-core/src/userspace.rs` and `crates/honk-core/src/userspace/{decide,inspect,bridge,resolve}.rs` thin `UserspaceRouter` facade (`-529` prod lines; `honk-core` prod LOC `50,200 -> 49,671`) and its `pub mod userspace;` export.
- Switch `crates/honk-box/src/main.rs` and `crates/honk-core/src/box_runtime.rs` tests directly to `EngineCore`, `FlowRouter`, and `honk_transport::util::set_wan_device`.
- Migrate all 80 unit tests verbatim into `crates/honk-core/src/engine/router_tests.rs` (plus `bridge_tests.rs` and `resolve_tests.rs`) and refresh stale `.agents/rules/native-api.md` wording.
