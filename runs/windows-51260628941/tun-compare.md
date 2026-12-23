### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1090.80 | 993.71 | 1685.12 | 0.115 / 0.184 | 58.25 |
| **sing-box (Go stack)** | 1224.63 | 1104.29 | 1344.65 | 0.125 / 0.399 | 68.38 |
| **sing-box (gVisor)** | 1140.43 | 1027.46 | 1306.77 | 0.126 / 0.194 | 70.04 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-10.9%` | 4s DL `-10.0%` | 1s UL `+25.3%` | RTT p50 `-8.0%` | PeakMem `-14.8%`
