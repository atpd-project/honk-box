### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2715.53 | 2156.60 | 2399.76 | 0.061 / 0.091 | 62.17 |
| **sing-box (Go stack)** | 3118.73 | 2707.72 | 3634.94 | 0.056 / 0.076 | 68.59 |
| **sing-box (gVisor)** | 2740.95 | 2747.46 | 1942.38 | 0.061 / 0.090 | 67.24 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-12.9%` | 4s DL `-20.4%` | 1s UL `-34.0%` | RTT p50 `+8.9%` | PeakMem `-9.4%`
