### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1457.42 | 1286.12 | 2585.30 | 0.078 / 0.103 | 58.89 |
| **sing-box (Go stack)** | 1629.15 | 1559.34 | 1521.72 | 0.078 / 0.107 | 69.52 |
| **sing-box (gVisor)** | 1619.25 | 1614.75 | 2222.03 | 0.077 / 0.109 | 68.73 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-10.5%` | 4s DL `-17.5%` | 1s UL `+69.9%` | RTT p50 `+0.0%` | PeakMem `-15.3%`
