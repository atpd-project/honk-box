Fixed

- A TUN inbound starts again by itself after the system takes its device away. Before, it stayed down until honk was restarted.
- Closing a TUN inbound waits up to 10 seconds until its device, routes and rules are gone, so they are not left behind when honk exits.
- UDP packets from WireGuard and MASQUE peers to loopback, link-local and multicast addresses are dropped, as TCP already was.
