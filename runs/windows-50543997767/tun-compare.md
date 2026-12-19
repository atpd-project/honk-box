### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 728.28 | 755.36 | 1934.04 | 0.149 / 0.246 | 45.32 |
| **sing-box (Go stack)** | 1002.95 | 959.94 | 1202.44 | 0.157 / 0.217 | 69.60 |
| **sing-box (gVisor)** | 1032.26 | 1025.52 | 1107.68 | 0.151 / 0.311 | 69.53 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-27.4%` | 4s DL `-21.3%` | 1s UL `+60.8%` | RTT p50 `-5.1%` | PeakMem `-34.9%`
