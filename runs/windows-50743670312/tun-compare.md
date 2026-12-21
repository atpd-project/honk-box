### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1816.71 | 1421.63 | 2425.10 | 0.061 / 0.079 | 59.61 |
| **sing-box (Go stack)** | 2166.80 | 1925.87 | 1817.80 | 0.064 / 0.091 | 71.07 |
| **sing-box (gVisor)** | 1833.05 | 1774.65 | 2657.18 | 0.060 / 0.097 | 69.23 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-16.2%` | 4s DL `-26.2%` | 1s UL `+33.4%` | RTT p50 `-4.7%` | PeakMem `-16.1%`
