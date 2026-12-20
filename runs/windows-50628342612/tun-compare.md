### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1586.16 | 1426.15 | 2005.70 | 0.079 / 0.109 | 43.41 |
| **sing-box (Go stack)** | 1706.64 | 1617.57 | 1639.45 | 0.079 / 0.119 | 70.70 |
| **sing-box (gVisor)** | 1621.31 | 1647.34 | 1540.00 | 0.081 / 0.121 | 71.88 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-7.1%` | 4s DL `-11.8%` | 1s UL `+22.3%` | RTT p50 `+0.0%` | PeakMem `-38.6%`
