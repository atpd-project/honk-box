### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 700.26 | 736.06 | 2079.31 | 0.150 / 0.196 | 59.74 |
| **sing-box (Go stack)** | 1038.17 | 980.86 | 1230.26 | 0.152 / 0.231 | 68.39 |
| **sing-box (gVisor)** | 995.79 | 966.64 | 1227.58 | 0.164 / 0.279 | 69.21 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-32.5%` | 4s DL `-25.0%` | 1s UL `+69.0%` | RTT p50 `-1.3%` | PeakMem `-12.6%`
