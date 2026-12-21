### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1363.16 | 1157.12 | 1714.46 | 0.093 / 0.133 | 62.34 |
| **sing-box (Go stack)** | 1380.17 | 1239.17 | 1666.56 | 0.096 / 0.142 | 71.93 |
| **sing-box (gVisor)** | 1502.27 | 1402.17 | 1410.29 | 0.091 / 0.190 | 70.30 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-1.2%` | 4s DL `-6.6%` | 1s UL `+2.9%` | RTT p50 `-3.1%` | PeakMem `-13.3%`
