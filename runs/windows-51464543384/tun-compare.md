### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 732.95 | 704.07 | 1190.74 | 0.154 / 0.214 | 60.56 |
| **sing-box (Go stack)** | 1024.75 | 974.17 | 1392.77 | 0.157 / 0.295 | 69.98 |
| **sing-box (gVisor)** | 1002.57 | 952.78 | 1325.80 | 0.155 / 0.217 | 69.89 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-28.5%` | 4s DL `-27.7%` | 1s UL `-14.5%` | RTT p50 `-1.9%` | PeakMem `-13.5%`
