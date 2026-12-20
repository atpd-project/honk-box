### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1991.39 | 1723.26 | 4745.59 | 0.055 / 0.078 | 44.70 |
| **sing-box (Go stack)** | 2415.35 | 2268.41 | 1993.82 | 0.058 / 0.073 | 70.56 |
| **sing-box (gVisor)** | 2329.24 | 2251.59 | 3648.24 | 0.058 / 0.076 | 68.62 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-17.6%` | 4s DL `-24.0%` | 1s UL `+138.0%` | RTT p50 `-5.2%` | PeakMem `-36.6%`
