Changed

- Unified `honk-native-api`, `honk-clash-api`, and embedded 43-tool MCP across Linux and Windows onto a single shared `EngineCore` control plane (`DatapathCapability` abstraction, userspace TCP/UDP/DNS flow observation, cross-platform `ControlMutationCommand::SelectGroup`, shared `EventHub`/`Observation` injection).
- Retired the duplicate `honk-clash-api/src/userspace.rs` and `honk-native-api/src/userspace*` API trees and added cross-platform `native_portable`, `clash_portable`, and `mcp_unified` test suites on both Linux and Windows CI.
