### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1426.27 | 1408.62 | 3978.86 | 0.057 / 0.073 | 59.05 |
| **sing-box (Go stack)** | 1961.13 | 1878.12 | 1859.27 | 0.067 / 0.108 | 68.49 |
| **sing-box (gVisor)** | 1855.88 | 1820.09 | 1831.68 | 0.062 / 0.079 | 68.31 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-27.3%` | 4s DL `-25.0%` | 1s UL `+114.0%` | RTT p50 `-14.9%` | PeakMem `-13.8%`
