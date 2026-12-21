### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 691.50 | 642.03 | 1573.86 | 0.152 / 0.206 | 59.88 |
| **sing-box (Go stack)** | 1101.49 | 1015.17 | 1074.85 | 0.156 / 0.268 | 69.68 |
| **sing-box (gVisor)** | 1021.44 | 986.00 | 1100.00 | 0.154 / 0.302 | 68.05 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-37.2%` | 4s DL `-36.8%` | 1s UL `+46.4%` | RTT p50 `-2.6%` | PeakMem `-14.1%`
