Changed

- Added `honk_adapter::RuntimeControlPort` (along with neutral `RuntimeModeSnapshot`, `SelectionNetworkScope`, `SelectionResult`, and `ControlError` types) and routed `honk-native-api` runtime mode and native group selection/override mutations through it, lowering the frozen `honk-native-api` production `honk_core::` direct-reference ceiling in `ci/check-arch-limits.py`.
