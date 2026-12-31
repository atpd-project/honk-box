Removed

- The release packages no longer include the Clash API. A configuration that sets `experimental.clash_api`, or uses a custom `clash_mode` name, is refused at startup, on reload and by `honk-box check`, with an error that points to `experimental.native_api`. Builds with `--features clash_api` still have it.
