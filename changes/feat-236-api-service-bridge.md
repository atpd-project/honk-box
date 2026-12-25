Added

- `services[]` of type `api` accepts sing-box's `access_control_allow_origin` as one string and every form of `dashboard`. Options without effect on the native API give a warning.
- An outbound of type `bridge` loads as a direct connection and gives a warning. One with `interface` is refused.
