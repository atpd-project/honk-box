### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1508.48 | 1352.48 | 2121.86 | 0.079 / 0.102 | 60.88 |
| **sing-box (Go stack)** | 1643.24 | 1599.86 | 1542.49 | 0.080 / 0.102 | 70.14 |
| **sing-box (gVisor)** | 1738.53 | 1493.92 | 1588.78 | 0.078 / 0.118 | 71.77 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-8.2%` | 4s DL `-15.5%` | 1s UL `+37.6%` | RTT p50 `-1.3%` | PeakMem `-13.2%`
