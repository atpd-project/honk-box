Changed

- A configuration with an unsupported key in a routing or DNS rule no longer loads. The key used to be ignored, so a rule could match more than intended, and a DNS rule left without conditions matched every query. `honk-box check` prints each such key. Keys that start with `_` are still comments. See the `v0.1.0-beta.21` migration note.
- A DNS request rule without conditions, or one that mixes matcher fields with `conditions`, no longer loads.
