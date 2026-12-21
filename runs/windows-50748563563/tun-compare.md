### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 755.58 | 657.10 | 1910.98 | 0.151 / 0.197 | 59.63 |
| **sing-box (Go stack)** | 1019.39 | 1033.58 | 1539.25 | 0.157 / 0.223 | 70.76 |
| **sing-box (gVisor)** | 1026.50 | 895.45 | 1107.83 | 0.154 / 0.226 | 69.68 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-25.9%` | 4s DL `-36.4%` | 1s UL `+24.2%` | RTT p50 `-3.8%` | PeakMem `-15.7%`
