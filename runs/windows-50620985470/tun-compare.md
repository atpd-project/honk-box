### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 811.47 | 702.89 | 1473.25 | 0.156 / 0.216 | 43.08 |
| **sing-box (Go stack)** | 1080.30 | 981.55 | 1072.34 | 0.157 / 0.202 | 69.99 |
| **sing-box (gVisor)** | 1029.45 | 1048.80 | 1112.84 | 0.159 / 0.270 | 70.70 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-24.9%` | 4s DL `-28.4%` | 1s UL `+37.4%` | RTT p50 `-0.6%` | PeakMem `-38.4%`
