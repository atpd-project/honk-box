### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 955.66 | 1002.21 | 2084.37 | 0.157 / 0.215 | 60.30 |
| **sing-box (Go stack)** | 875.83 | 917.91 | 1264.42 | 0.157 / 0.247 | 69.15 |
| **sing-box (gVisor)** | 992.23 | 864.46 | 976.48 | 0.159 / 0.329 | 70.21 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+9.1%` | 4s DL `+9.2%` | 1s UL `+64.8%` | RTT p50 `+0.0%` | PeakMem `-12.8%`
