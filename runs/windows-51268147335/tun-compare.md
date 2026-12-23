### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 634.04 | 587.16 | 2088.60 | 0.150 / 0.179 | 57.00 |
| **sing-box (Go stack)** | 1055.68 | 985.71 | 1077.08 | 0.157 / 0.249 | 72.22 |
| **sing-box (gVisor)** | 920.55 | 909.91 | 1083.74 | 0.156 / 0.247 | 69.89 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-39.9%` | 4s DL `-40.4%` | 1s UL `+93.9%` | RTT p50 `-4.5%` | PeakMem `-21.1%`
