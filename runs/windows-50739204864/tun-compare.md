### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1427.03 | 1306.11 | 1946.82 | 0.083 / 0.114 | 60.74 |
| **sing-box (Go stack)** | 1456.77 | 1339.89 | 1419.66 | 0.083 / 0.150 | 70.74 |
| **sing-box (gVisor)** | 1600.64 | 1286.19 | 1197.77 | 0.092 / 0.228 | 72.13 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-2.0%` | 4s DL `-2.5%` | 1s UL `+37.1%` | RTT p50 `+0.0%` | PeakMem `-14.1%`
