### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1434.57 | 1383.05 | 1611.25 | 0.110 / 0.152 | 60.38 |
| **sing-box (Go stack)** | 1520.72 | 1464.14 | 1538.98 | 0.100 / 0.186 | 70.80 |
| **sing-box (gVisor)** | 1495.06 | 1310.42 | 1318.21 | 0.096 / 0.137 | 72.30 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-5.7%` | 4s DL `-5.5%` | 1s UL `+4.7%` | RTT p50 `+10.0%` | PeakMem `-14.7%`
