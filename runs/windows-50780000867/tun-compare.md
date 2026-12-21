### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1926.82 | 1841.08 | 1542.18 | 0.085 / 0.111 | 61.91 |
| **sing-box (Go stack)** | 1991.48 | 1631.88 | 1378.36 | 0.092 / 0.119 | 69.71 |
| **sing-box (gVisor)** | 1776.38 | 1830.16 | 1810.09 | 0.085 / 0.167 | 67.99 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-3.2%` | 4s DL `+12.8%` | 1s UL `+11.9%` | RTT p50 `-7.6%` | PeakMem `-11.2%`
