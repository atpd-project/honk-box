### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1593.42 | 1471.41 | 1488.13 | 0.099 / 0.276 | 70.25 |
| **sing-box (Go stack)** | 1437.37 | 894.49 | 1425.09 | 0.098 / 0.160 | 68.54 |
| **sing-box (gVisor)** | 1684.38 | 1365.33 | 1552.09 | 0.092 / 0.126 | 70.54 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+10.9%` | 4s DL `+64.5%` | 1s UL `+4.4%` | RTT p50 `+1.0%` | PeakMem `+2.5%`
