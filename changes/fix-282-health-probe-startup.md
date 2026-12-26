Fixed

- An offline start no longer waits about 14 seconds for the health check's DNS lookups before it passes traffic or reacts to SIGTERM. The health checks now look up `tcp_check_url` and `udp_check_dns` in the background.
- A configuration without proxies no longer looks up the `tcp_check_url` host.
- After an offline start, URLTest groups with their own `url` and the QUIC probes of Score groups recover once DNS works again. Before, a failed first lookup lasted until a restart.
