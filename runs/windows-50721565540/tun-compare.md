### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2828.40 | 2569.50 | 4698.08 | 0.054 / 0.074 | 61.72 |
| **sing-box (Go stack)** | 3118.15 | 2729.43 | 1987.23 | 0.057 / 0.079 | 66.18 |
| **sing-box (gVisor)** | 3294.32 | 2948.66 | 2014.33 | 0.057 / 0.078 | 72.11 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-9.3%` | 4s DL `-5.9%` | 1s UL `+136.4%` | RTT p50 `-5.3%` | PeakMem `-6.7%`
