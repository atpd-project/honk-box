### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 758.55 | 732.96 | 1424.82 | 0.155 / 0.207 | 46.67 |
| **sing-box (Go stack)** | 988.16 | 1031.43 | 1531.31 | 0.157 / 0.235 | 70.21 |
| **sing-box (gVisor)** | 1031.79 | 945.21 | 1145.98 | 0.163 / 0.277 | 71.42 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-23.2%` | 4s DL `-28.9%` | 1s UL `-7.0%` | RTT p50 `-1.3%` | PeakMem `-33.5%`
