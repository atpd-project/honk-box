### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1826.18 | 1858.55 | 1814.61 | 0.096 / 0.137 | 45.58 |
| **sing-box (Go stack)** | 1819.34 | 1424.41 | 1293.47 | 0.099 / 0.224 | 68.37 |
| **sing-box (gVisor)** | 1694.82 | 1463.33 | 1325.57 | 0.096 / 0.374 | 71.25 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+0.4%` | 4s DL `+30.5%` | 1s UL `+40.3%` | RTT p50 `-3.0%` | PeakMem `-33.3%`
