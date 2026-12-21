### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1505.85 | 1434.29 | 1635.12 | 0.094 / 0.138 | 62.27 |
| **sing-box (Go stack)** | 1512.50 | 1378.29 | 1390.10 | 0.092 / 0.151 | 70.79 |
| **sing-box (gVisor)** | 1739.82 | 1613.14 | 1742.95 | 0.094 / 0.137 | 67.61 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-0.4%` | 4s DL `+4.1%` | 1s UL `+17.6%` | RTT p50 `+2.2%` | PeakMem `-12.0%`
