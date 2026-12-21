### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1268.90 | 1100.88 | 1391.78 | 0.107 / 0.146 | 60.97 |
| **sing-box (Go stack)** | 1419.69 | 1296.66 | 1321.42 | 0.112 / 0.194 | 70.18 |
| **sing-box (gVisor)** | 1340.58 | 1264.24 | 1251.91 | 0.112 / 0.191 | 70.85 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-10.6%` | 4s DL `-15.1%` | 1s UL `+5.3%` | RTT p50 `-4.5%` | PeakMem `-13.1%`
