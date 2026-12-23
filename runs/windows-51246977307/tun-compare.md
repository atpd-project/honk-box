### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 704.36 | 646.05 | 1549.13 | 0.151 / 0.197 | 59.35 |
| **sing-box (Go stack)** | 999.01 | 932.51 | 1564.62 | 0.154 / 0.224 | 70.33 |
| **sing-box (gVisor)** | 1119.89 | 987.66 | 1285.24 | 0.153 / 0.213 | 72.37 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-29.5%` | 4s DL `-30.7%` | 1s UL `-1.0%` | RTT p50 `-1.9%` | PeakMem `-15.6%`
