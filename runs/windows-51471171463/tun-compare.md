### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1498.02 | 1416.30 | 2131.37 | 0.094 / 0.131 | 59.04 |
| **sing-box (Go stack)** | 1486.81 | 1246.85 | 1719.67 | 0.111 / 0.196 | 70.07 |
| **sing-box (gVisor)** | 1521.23 | 1425.55 | 1692.15 | 0.093 / 0.148 | 67.52 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+0.8%` | 4s DL `+13.6%` | 1s UL `+23.9%` | RTT p50 `-15.3%` | PeakMem `-15.7%`
