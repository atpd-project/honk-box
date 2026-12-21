### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1619.20 | 1558.90 | 1095.18 | 0.107 / 0.156 | 61.73 |
| **sing-box (Go stack)** | 1543.45 | 1544.80 | 1202.57 | 0.093 / 0.217 | 70.07 |
| **sing-box (gVisor)** | 1339.99 | 1190.98 | 1183.25 | 0.111 / 0.219 | 69.10 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+4.9%` | 4s DL `+0.9%` | 1s UL `-8.9%` | RTT p50 `+15.1%` | PeakMem `-11.9%`
