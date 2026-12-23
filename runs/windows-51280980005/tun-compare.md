### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 881.82 | 797.52 | 1513.66 | 0.156 / 0.207 | 60.86 |
| **sing-box (Go stack)** | 1042.76 | 985.78 | 1203.26 | 0.152 / 0.213 | 68.90 |
| **sing-box (gVisor)** | 1018.00 | 955.92 | 1180.39 | 0.160 / 0.225 | 73.07 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-15.4%` | 4s DL `-19.1%` | 1s UL `+25.8%` | RTT p50 `+2.6%` | PeakMem `-11.7%`
