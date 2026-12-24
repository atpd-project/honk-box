### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1185.62 | 1354.68 | 1142.89 | 0.130 / 0.227 | 58.32 |
| **sing-box (Go stack)** | 1337.52 | 1099.21 | 1164.06 | 0.127 / 0.247 | 71.22 |
| **sing-box (gVisor)** | 1125.36 | 1059.77 | 1024.40 | 0.121 / 0.208 | 70.89 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-11.4%` | 4s DL `+23.2%` | 1s UL `-1.8%` | RTT p50 `+2.4%` | PeakMem `-18.1%`
