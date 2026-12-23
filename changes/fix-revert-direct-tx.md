Fixed

- On Windows, TUN downloads no longer risk stalls and repeated data when the `tun` inbound sets `congestion` to `cubic` or `reno`. An experimental shortcut that sent TCP data past the normal send path is removed. The default, `bbr`, never used the shortcut.
