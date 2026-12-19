### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1555.84 | 1616.79 | 1998.95 | 0.081 / 0.110 | 32.48 |
| **sing-box (Go stack)** | 1600.09 | 1654.11 | 1787.19 | 0.082 / 0.137 | 68.13 |
| **sing-box (gVisor)** | 1734.26 | 1617.63 | 2506.14 | 0.081 / 0.129 | 70.61 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-2.8%` | 4s DL `-2.3%` | 1s UL `+11.8%` | RTT p50 `-1.2%` | PeakMem `-52.3%`
