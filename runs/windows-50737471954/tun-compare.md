### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1787.72 | 1647.81 | 1629.27 | 0.095 / 0.131 | 62.05 |
| **sing-box (Go stack)** | 1756.67 | 1613.77 | 1161.54 | 0.111 / 0.157 | 69.19 |
| **sing-box (gVisor)** | 1580.49 | 1578.88 | 1545.14 | 0.108 / 0.168 | 68.34 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+1.8%` | 4s DL `+2.1%` | 1s UL `+40.3%` | RTT p50 `-14.4%` | PeakMem `-10.3%`
