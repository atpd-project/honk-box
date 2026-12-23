### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1304.06 | 1278.73 | 1876.83 | 0.084 / 0.106 | 60.21 |
| **sing-box (Go stack)** | 1647.99 | 1519.91 | 1499.62 | 0.082 / 0.127 | 68.04 |
| **sing-box (gVisor)** | 1685.60 | 1636.29 | 2305.26 | 0.083 / 0.112 | 70.15 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-20.9%` | 4s DL `-15.9%` | 1s UL `+25.2%` | RTT p50 `+2.4%` | PeakMem `-11.5%`
