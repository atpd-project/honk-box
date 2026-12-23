Internal

- The real-kernel routing tests use an impossible IP version as the condition that never matches, because the router now refuses the `icmp` network they used.
- CI runs the real-kernel tests when the router or the kernel routing tests change.
