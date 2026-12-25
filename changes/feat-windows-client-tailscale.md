Added

- The Windows client includes Tailscale. Rules, groups, DNS servers of type `tailscale` and `preferred_by` reach a tailnet there and in every other build without the `core` feature.
- With a TUN that takes the default route on Windows, Tailscale's UDP sockets use the physical network adapter and follow it when the host changes networks.
