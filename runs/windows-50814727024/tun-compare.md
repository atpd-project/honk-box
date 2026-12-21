### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1497.08 | 1407.34 | 2375.30 | 0.059 / 0.077 | 59.96 |
| **sing-box (Go stack)** | 1932.95 | 1847.40 | 2188.14 | 0.064 / 0.097 | 71.98 |
| **sing-box (gVisor)** | 1903.66 | 1920.27 | 1770.75 | 0.066 / 0.206 | 69.27 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-22.5%` | 4s DL `-23.8%` | 1s UL `+8.6%` | RTT p50 `-7.8%` | PeakMem `-16.7%`
