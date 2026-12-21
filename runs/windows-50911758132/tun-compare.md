### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2041.18 | 1580.81 | 2550.33 | 0.062 / 0.084 | 60.26 |
| **sing-box (Go stack)** | 2179.95 | 2080.89 | 1740.38 | 0.071 / 0.117 | 69.56 |
| **sing-box (gVisor)** | 2310.41 | 2040.98 | 1792.74 | 0.061 / 0.089 | 70.07 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-6.4%` | 4s DL `-24.0%` | 1s UL `+46.5%` | RTT p50 `-12.7%` | PeakMem `-13.4%`
