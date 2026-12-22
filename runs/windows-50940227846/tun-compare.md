### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1513.14 | 1358.43 | 1823.32 | 0.080 / 0.110 | 60.16 |
| **sing-box (Go stack)** | 1719.64 | 1646.76 | 1510.17 | 0.080 / 0.107 | 72.90 |
| **sing-box (gVisor)** | 1680.77 | 1591.75 | 1464.93 | 0.078 / 0.118 | 67.29 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-12.0%` | 4s DL `-17.5%` | 1s UL `+20.7%` | RTT p50 `+0.0%` | PeakMem `-17.5%`
