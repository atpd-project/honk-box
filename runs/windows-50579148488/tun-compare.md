### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1878.98 | 1799.21 | 2077.74 | 0.080 / 0.098 | 46.54 |
| **sing-box (Go stack)** | 1723.01 | 1720.43 | 1224.62 | 0.092 / 0.141 | 70.20 |
| **sing-box (gVisor)** | 1749.37 | 1773.39 | 1788.43 | 0.078 / 0.152 | 69.46 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+9.1%` | 4s DL `+4.6%` | 1s UL `+69.7%` | RTT p50 `-13.0%` | PeakMem `-33.7%`
