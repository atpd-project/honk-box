### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1285.03 | 1209.47 | 1270.37 | 0.116 / 0.250 | 45.22 |
| **sing-box (Go stack)** | 1141.44 | 998.62 | 1138.00 | 0.120 / 0.239 | 69.14 |
| **sing-box (gVisor)** | 1392.28 | 1280.38 | 1318.32 | 0.106 / 0.145 | 70.86 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+12.6%` | 4s DL `+21.1%` | 1s UL `+11.6%` | RTT p50 `-3.3%` | PeakMem `-34.6%`
