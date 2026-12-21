### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1628.68 | 1407.28 | 1914.18 | 0.080 / 0.108 | 60.23 |
| **sing-box (Go stack)** | 1706.69 | 1411.87 | 1491.63 | 0.080 / 0.108 | 70.39 |
| **sing-box (gVisor)** | 1679.69 | 1613.76 | 1609.16 | 0.079 / 0.119 | 69.54 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-4.6%` | 4s DL `-0.3%` | 1s UL `+28.3%` | RTT p50 `+0.0%` | PeakMem `-14.4%`
