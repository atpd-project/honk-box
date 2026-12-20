### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 699.70 | 773.82 | 1454.00 | 0.155 / 0.216 | 44.39 |
| **sing-box (Go stack)** | 1052.05 | 997.97 | 1197.71 | 0.158 / 0.209 | 72.86 |
| **sing-box (gVisor)** | 1113.27 | 1013.48 | 1196.89 | 0.155 / 0.204 | 71.65 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-33.5%` | 4s DL `-22.5%` | 1s UL `+21.4%` | RTT p50 `-1.9%` | PeakMem `-39.1%`
