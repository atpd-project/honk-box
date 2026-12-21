### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1447.40 | 1381.00 | 1332.68 | 0.100 / 0.143 | 62.42 |
| **sing-box (Go stack)** | 1546.60 | 1409.73 | 1494.12 | 0.106 / 0.173 | 70.93 |
| **sing-box (gVisor)** | 1567.83 | 1381.15 | 1472.51 | 0.096 / 0.132 | 70.13 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-6.4%` | 4s DL `-2.0%` | 1s UL `-10.8%` | RTT p50 `-5.7%` | PeakMem `-12.0%`
