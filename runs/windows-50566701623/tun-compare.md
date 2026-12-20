### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 766.98 | 766.30 | 1500.70 | 0.149 / 0.210 | 44.34 |
| **sing-box (Go stack)** | 1040.16 | 1015.94 | 1182.83 | 0.148 / 0.221 | 71.71 |
| **sing-box (gVisor)** | 1106.97 | 957.60 | 1226.56 | 0.157 / 0.231 | 70.91 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-26.3%` | 4s DL `-24.6%` | 1s UL `+26.9%` | RTT p50 `+0.7%` | PeakMem `-38.2%`
