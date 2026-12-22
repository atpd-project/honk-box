### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 826.43 | 706.97 | 1629.40 | 0.156 / 0.219 | 60.78 |
| **sing-box (Go stack)** | 1072.49 | 987.98 | 1645.85 | 0.157 / 0.259 | 71.94 |
| **sing-box (gVisor)** | 1042.31 | 991.35 | 1251.45 | 0.158 / 0.240 | 71.23 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-22.9%` | 4s DL `-28.4%` | 1s UL `-1.0%` | RTT p50 `-0.6%` | PeakMem `-15.5%`
