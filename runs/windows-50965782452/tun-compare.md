### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1113.17 | 1024.21 | 1641.20 | 0.174 / 0.260 | 61.20 |
| **sing-box (Go stack)** | 814.54 | 698.76 | 814.55 | 0.127 / 0.256 | 73.51 |
| **sing-box (gVisor)** | 712.28 | 1007.19 | 1466.47 | 0.161 / 0.257 | 71.30 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+36.7%` | 4s DL `+46.6%` | 1s UL `+101.5%` | RTT p50 `+37.0%` | PeakMem `-16.7%`
