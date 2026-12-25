Added

- `route.rule_set[].tag` accepts a list. honk declares one rule set per tag and replaces `{tag}` in its URL and paths. `type` and `format` may be omitted, as in sing-box.
- `http_client` of a rule set accepts an object with `detour`, and providers accept `http_client` as a tag or such an object.
- Providers accept `initial_path`, a local file that supplies the nodes until a download does, and `override_dialer`, dial options for all of their nodes.
- On Windows and without the eBPF gateway, a provider with an empty or `routing` `download_detour` downloads directly. It used to fail with "routing is not ready yet".
- A download detour may name a `direct` outbound by its own tag.
- On Windows and without the eBPF gateway, a provider whose download fails is tried again every minute. It used to wait for its `update_interval`.
- A provider with `"type": "local"` and `path` reads its nodes from a file. `path` on a remote provider means `initial_path`. Any other provider `type` fails validation.
