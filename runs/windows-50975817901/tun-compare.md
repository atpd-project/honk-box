### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1132.34 | 1071.14 | 1460.04 | 0.160 / 0.302 | 61.32 |
| **sing-box (Go stack)** | 1063.47 | 950.58 | 1572.50 | 0.160 / 0.245 | 72.52 |
| **sing-box (gVisor)** | 952.23 | 982.28 | 1388.18 | 0.170 / 0.247 | 70.16 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+6.5%` | 4s DL `+12.7%` | 1s UL `-7.2%` | RTT p50 `+0.0%` | PeakMem `-15.4%`
