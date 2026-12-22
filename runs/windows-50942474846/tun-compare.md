### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1208.43 | 1214.52 | 1477.79 | 0.107 / 0.137 | 60.55 |
| **sing-box (Go stack)** | 1284.65 | 1313.13 | 1139.82 | 0.112 / 0.166 | 70.66 |
| **sing-box (gVisor)** | 1166.76 | 1304.45 | 1432.35 | 0.113 / 0.210 | 69.86 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-5.9%` | 4s DL `-7.5%` | 1s UL `+29.7%` | RTT p50 `-4.5%` | PeakMem `-14.3%`
