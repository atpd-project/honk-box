Security

- WireGuard endpoints apply `allowed_ips` in both directions: a packet from a source outside its peer's networks is dropped, and an outgoing packet goes only to the peer whose networks contain the destination, instead of falling back to another one. A single peer without `allowed_ips` still carries everything; with several peers, one without `allowed_ips` carries nothing and is reported at startup.
- WireGuard endpoints limit handshake floods with cookies.
- The DERP service checks that a client holds the private key of the node key it presents. Earlier it accepted any key, so a client could take over the packets of another. Its ping and pong frame numbers now match the protocol.
- The `resolved` service answers only loopback, private, link-local and Tailscale source addresses, and at most 256 queries at once.
- ACME account and certificate keys are created readable by their owner only, instead of being restricted after the write.
- Closing the DERP, `ssmapi`, `resolved` and HTTP-01 services ends their open connections. DERP handshakes and `ssmapi` and HTTP-01 requests time out, and running out of file descriptors no longer stops or spins a listener.
- UDP sessions of userspace endpoints stay within 2048 and reopen after they were closed.
