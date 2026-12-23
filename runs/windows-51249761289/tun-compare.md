### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1217.04 | 1174.82 | 1362.72 | 0.109 / 0.139 | 61.07 |
| **sing-box (Go stack)** | 1255.15 | 1300.91 | 1446.03 | 0.110 / 0.323 | 69.29 |
| **sing-box (gVisor)** | 1502.02 | 1345.75 | 1295.06 | 0.112 / 0.166 | 69.76 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-3.0%` | 4s DL `-9.7%` | 1s UL `-5.8%` | RTT p50 `-0.9%` | PeakMem `-11.9%`
