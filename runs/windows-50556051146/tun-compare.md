### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1864.38 | 1798.16 | 1750.30 | 0.092 / 0.126 | 45.65 |
| **sing-box (Go stack)** | 1813.17 | 1606.03 | 1436.27 | 0.093 / 0.193 | 69.92 |
| **sing-box (gVisor)** | 1661.45 | 1564.17 | 1604.81 | 0.112 / 0.185 | 70.25 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+2.8%` | 4s DL `+12.0%` | 1s UL `+21.9%` | RTT p50 `-1.1%` | PeakMem `-34.7%`
