### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 660.16 | 658.46 | 1543.89 | 0.152 / 0.208 | 59.73 |
| **sing-box (Go stack)** | 1018.23 | 1031.21 | 1393.31 | 0.162 / 0.248 | 69.43 |
| **sing-box (gVisor)** | 1001.43 | 1024.73 | 1175.67 | 0.159 / 0.249 | 70.25 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-35.2%` | 4s DL `-36.1%` | 1s UL `+10.8%` | RTT p50 `-6.2%` | PeakMem `-14.0%`
