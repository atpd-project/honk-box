### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1524.49 | 1552.78 | 2837.63 | 0.041 / 0.124 | 70.75 |
| **sing-box (Go stack)** | 1551.77 | 1298.35 | 1738.47 | 0.086 / 0.132 | 71.90 |
| **sing-box (gVisor)** | 1538.85 | 1354.33 | 1805.45 | 0.086 / 0.133 | 69.31 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-1.8%` | 4s DL `+19.6%` | 1s UL `+63.2%` | RTT p50 `-52.3%` | PeakMem `-1.6%`
