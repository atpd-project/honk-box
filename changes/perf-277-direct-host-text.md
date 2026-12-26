Changed

- Direct connections through `tun`, `tproxy`, `redirect` and server inbounds format the destination address once less, which lowers the CPU cost of each new connection a little.
