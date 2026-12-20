### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 725.87 | 816.02 | 1526.85 | 0.153 / 0.228 | 45.44 |
| **sing-box (Go stack)** | 981.34 | 996.76 | 1214.73 | 0.158 / 0.248 | 70.28 |
| **sing-box (gVisor)** | 934.09 | 928.61 | 1185.67 | 0.151 / 0.259 | 71.39 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-26.0%` | 4s DL `-18.1%` | 1s UL `+25.7%` | RTT p50 `-3.2%` | PeakMem `-35.3%`
