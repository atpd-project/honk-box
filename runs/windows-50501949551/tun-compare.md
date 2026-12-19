### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 689.13 | 769.52 | 1204.69 | 0.152 / 0.206 | 44.16 |
| **sing-box (Go stack)** | 1000.09 | 997.81 | 1534.83 | 0.152 / 0.205 | 70.08 |
| **sing-box (gVisor)** | 1065.63 | 933.19 | 1315.37 | 0.164 / 0.258 | 70.28 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-31.1%` | 4s DL `-22.9%` | 1s UL `-21.5%` | RTT p50 `+0.0%` | PeakMem `-37.0%`
