### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 698.54 | 717.04 | 1885.92 | 0.156 / 0.208 | 44.07 |
| **sing-box (Go stack)** | 997.38 | 1034.57 | 1220.41 | 0.160 / 0.236 | 69.97 |
| **sing-box (gVisor)** | 1019.52 | 968.98 | 1187.96 | 0.159 / 0.230 | 70.65 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-30.0%` | 4s DL `-30.7%` | 1s UL `+54.5%` | RTT p50 `-2.5%` | PeakMem `-37.0%`
