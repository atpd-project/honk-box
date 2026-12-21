### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1780.80 | 1548.36 | 2468.02 | 0.060 / 0.081 | 61.28 |
| **sing-box (Go stack)** | 2116.16 | 2113.35 | 2565.34 | 0.062 / 0.077 | 69.28 |
| **sing-box (gVisor)** | 2114.07 | 2052.13 | 1849.25 | 0.060 / 0.087 | 70.84 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-15.8%` | 4s DL `-26.7%` | 1s UL `-3.8%` | RTT p50 `-3.2%` | PeakMem `-11.5%`
