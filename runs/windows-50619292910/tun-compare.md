### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 853.94 | 897.21 | 1430.63 | 0.152 / 0.217 | 45.23 |
| **sing-box (Go stack)** | 1165.02 | 1001.81 | 1066.21 | 0.156 / 0.221 | 69.16 |
| **sing-box (gVisor)** | 1061.24 | 960.94 | 1108.71 | 0.151 / 0.210 | 69.17 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-26.7%` | 4s DL `-10.4%` | 1s UL `+34.2%` | RTT p50 `-2.6%` | PeakMem `-34.6%`
