### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1564.59 | 1467.89 | 2301.16 | 0.080 / 0.119 | 60.44 |
| **sing-box (Go stack)** | 1796.75 | 1625.45 | 1547.81 | 0.081 / 0.129 | 68.84 |
| **sing-box (gVisor)** | 1762.14 | 1728.60 | 1642.50 | 0.085 / 0.136 | 69.43 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-12.9%` | 4s DL `-9.7%` | 1s UL `+48.7%` | RTT p50 `-1.2%` | PeakMem `-12.2%`
