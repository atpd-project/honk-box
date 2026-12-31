Removed

- The release packages no longer include the Clash API. A configuration that sets `experimental.clash_api`, other than `default_mode` and `mode_list`, is refused at startup, on reload and by `honk-box check`, with an error that points to `experimental.native_api`. Builds with `--features clash_api` still have it.
