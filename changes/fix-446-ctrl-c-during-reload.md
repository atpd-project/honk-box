Fixed

- Ctrl-C during a `SIGHUP` reload stops honk-box once the reload finishes. Before, instances without an `ebpf` inbound ignored it.
