### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1430.27 | 1329.06 | 1662.43 | 0.081 / 0.126 | 60.79 |
| **sing-box (Go stack)** | 1686.90 | 1575.18 | 1476.92 | 0.079 / 0.106 | 70.20 |
| **sing-box (gVisor)** | 1639.12 | 1664.92 | 2530.34 | 0.077 / 0.106 | 69.09 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-15.2%` | 4s DL `-15.6%` | 1s UL `+12.6%` | RTT p50 `+2.5%` | PeakMem `-13.4%`
