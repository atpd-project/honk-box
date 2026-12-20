### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1805.11 | 1678.82 | 1373.23 | 0.106 / 0.159 | 44.86 |
| **sing-box (Go stack)** | 1750.74 | 1542.74 | 1123.09 | 0.091 / 0.134 | 69.19 |
| **sing-box (gVisor)** | 1557.47 | 1579.85 | 1117.85 | 0.093 / 0.158 | 68.85 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+3.1%` | 4s DL `+8.8%` | 1s UL `+22.3%` | RTT p50 `+16.5%` | PeakMem `-35.2%`
