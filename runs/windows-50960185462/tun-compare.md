### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1526.51 | 1371.35 | 2781.65 | 0.079 / 0.117 | 60.78 |
| **sing-box (Go stack)** | 1665.17 | 1621.73 | 1695.02 | 0.080 / 0.101 | 69.79 |
| **sing-box (gVisor)** | 1613.93 | 1722.82 | 2765.18 | 0.078 / 0.113 | 69.10 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-8.3%` | 4s DL `-15.4%` | 1s UL `+64.1%` | RTT p50 `-1.3%` | PeakMem `-12.9%`
