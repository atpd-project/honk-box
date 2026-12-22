### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1154.47 | 1181.28 | 2621.93 | 0.079 / 0.103 | 60.68 |
| **sing-box (Go stack)** | 1556.70 | 1551.90 | 1439.65 | 0.080 / 0.109 | 69.65 |
| **sing-box (gVisor)** | 1685.95 | 1589.13 | 2359.89 | 0.079 / 0.108 | 67.83 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-25.8%` | 4s DL `-23.9%` | 1s UL `+82.1%` | RTT p50 `-1.3%` | PeakMem `-12.9%`
