### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2573.85 | 2216.25 | 3829.10 | 0.057 / 0.071 | 59.68 |
| **sing-box (Go stack)** | 2828.14 | 2604.81 | 2678.26 | 0.057 / 0.081 | 68.45 |
| **sing-box (gVisor)** | 2629.09 | 1765.04 | 1793.07 | 0.061 / 0.087 | 71.07 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-9.0%` | 4s DL `-14.9%` | 1s UL `+43.0%` | RTT p50 `+0.0%` | PeakMem `-12.8%`
