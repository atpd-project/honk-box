### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1481.39 | 1424.59 | 1856.80 | 0.101 / 0.142 | 71.59 |
| **sing-box (Go stack)** | 1480.35 | 1554.15 | 1562.74 | 0.087 / 0.150 | 69.00 |
| **sing-box (gVisor)** | 1444.20 | 1480.26 | 1723.63 | 0.088 / 0.134 | 71.70 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+0.1%` | 4s DL `-8.3%` | 1s UL `+18.8%` | RTT p50 `+16.1%` | PeakMem `+3.8%`
