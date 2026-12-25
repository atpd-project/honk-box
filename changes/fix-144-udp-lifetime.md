Fixed

- A UDP flow ends after two minutes without a reply the client received. Packets from an unexpected sender no longer keep it open, and a blocked reply gives up after five seconds.
- An oversized UDP packet is dropped without ending its flow.
- Without the eBPF gateway, reloading the configuration keeps the nodes fetched from subscriptions, and the next subscription refresh no longer brings back the configuration from startup. The log names the changed sections that need a restart.
- Without the eBPF gateway, SIGTERM shuts down cleanly. Shutdown waits until listeners and services have stopped and reports what did not close.
- Traffic totals include plain TCP connections relayed on Windows, and count each connection once when tracking is turned off.
- The temporary file that holds a configuration merged from several files is deleted on exit.
