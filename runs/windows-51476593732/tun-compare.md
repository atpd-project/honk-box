### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1448.88 | 1416.22 | 1858.13 | 0.096 / 0.129 | 59.24 |
| **sing-box (Go stack)** | 1458.81 | 1352.19 | 1568.24 | 0.097 / 0.165 | 71.31 |
| **sing-box (gVisor)** | 1585.72 | 1511.87 | 1544.57 | 0.111 / 0.170 | 71.24 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-0.7%` | 4s DL `+4.7%` | 1s UL `+18.5%` | RTT p50 `-1.0%` | PeakMem `-16.9%`
