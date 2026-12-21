### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1539.70 | 1302.33 | 2046.89 | 0.082 / 0.110 | 60.79 |
| **sing-box (Go stack)** | 1637.21 | 1459.08 | 2410.57 | 0.085 / 0.147 | 71.80 |
| **sing-box (gVisor)** | 1701.29 | 1670.95 | 1620.71 | 0.082 / 0.137 | 68.88 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-6.0%` | 4s DL `-10.7%` | 1s UL `-15.1%` | RTT p50 `-3.5%` | PeakMem `-15.3%`
