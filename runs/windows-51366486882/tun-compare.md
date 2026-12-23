### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1472.94 | 1266.19 | 1900.61 | 0.083 / 0.110 | 60.68 |
| **sing-box (Go stack)** | 1438.67 | 1538.68 | 1374.41 | 0.081 / 0.128 | 70.20 |
| **sing-box (gVisor)** | 1435.28 | 1520.98 | 1507.08 | 0.080 / 0.106 | 68.58 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+2.4%` | 4s DL `-17.7%` | 1s UL `+38.3%` | RTT p50 `+2.5%` | PeakMem `-13.6%`
