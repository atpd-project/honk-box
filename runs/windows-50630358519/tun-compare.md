### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1954.42 | 1886.89 | 3505.29 | 0.054 / 0.071 | 44.92 |
| **sing-box (Go stack)** | 2371.56 | 2033.15 | 1963.90 | 0.062 / 0.076 | 67.96 |
| **sing-box (gVisor)** | 2224.39 | 1978.91 | 2527.99 | 0.061 / 0.081 | 70.00 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-17.6%` | 4s DL `-7.2%` | 1s UL `+78.5%` | RTT p50 `-12.9%` | PeakMem `-33.9%`
