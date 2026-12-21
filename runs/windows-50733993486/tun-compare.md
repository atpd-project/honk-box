### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1699.58 | 1465.93 | 3612.00 | 0.059 / 0.080 | 61.70 |
| **sing-box (Go stack)** | 2262.94 | 1800.92 | 1871.49 | 0.058 / 0.075 | 70.22 |
| **sing-box (gVisor)** | 2082.97 | 1988.82 | 1925.99 | 0.058 / 0.078 | 71.48 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-24.9%` | 4s DL `-18.6%` | 1s UL `+93.0%` | RTT p50 `+1.7%` | PeakMem `-12.1%`
