Added

- A TUN inbound accepts `congestion: "bbr3"` (BBRv3 without ECN) for the TCP connections its stack serves; `bbr` stays the default. BBRv3 drops far fewer packets where buffers are shallow and queues less, but on a path that loses about 2 % or more for other reasons it gives up most of the bandwidth, so keep `bbr` there.
