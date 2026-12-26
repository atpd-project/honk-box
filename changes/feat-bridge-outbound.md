Added

- A `bridge` outbound keeps its own tag and accepts `interface`, which picks the network interface its connections leave by. Rules, groups, downloads and DNS servers can name it. It still connects directly instead of forwarding packets.
- `bind_interface` of an outbound works on Windows. It used to be ignored there.
