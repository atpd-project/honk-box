Fixed

- Without an `ebpf` inbound, `SIGHUP` and `honk-box reload` with `--store db` reload the active configuration revision instead of the `-c` file.
- Without an `ebpf` inbound, the native API shows the configuration that a `SIGHUP` loaded, and reloads through it download new remote rule sets.
