Fixed

- A configuration that needs a feature the binary was built without is refused before `dae0` or any eBPF state changes, so such a failed start no longer takes down an instance that runs under another `HONK_RUNTIME_DIR`. An invalid `bypass_mark` is refused at the same point. The message names the inbound or endpoint and the missing feature.
- A Tailscale endpoint in a build without the `tailscale` feature is refused instead of being ignored.
- A start that fails before it created `dae0` no longer removes policy rules that belong to another instance.
