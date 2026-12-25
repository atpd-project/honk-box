Fixed

- TLS 1.3 connections keep their receive buffer during a bulk transfer. They had started to free it whenever it was drained and to clear 260 KiB again for the next large record. A connection that goes idle right after a bulk transfer keeps the buffer, as in earlier releases.
- Without an API or an interrupting group, a gateway TCP connection no longer allocates a close signal or enters a global table. A reload still closes the same connections; each closed TCP connection is now logged at `debug` level instead of being counted in the summary line.
- An idle check for a requested close or a reload no longer takes a lock each time a relay runs.
- Sniffing on `tun`, `tproxy` and `redirect` inbounds reads a request that has arrived at once, without reserving 16 KiB for it. Rules without a domain, `protocol` or `domain_is_ech` condition skip the sniffing decision altogether.
