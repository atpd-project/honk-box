### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1575.02 | 1490.56 | 4236.17 | 0.055 / 0.075 | 61.73 |
| **sing-box (Go stack)** | 2358.30 | 2155.47 | 1721.15 | 0.057 / 0.099 | 67.88 |
| **sing-box (gVisor)** | 2232.82 | 1895.66 | 1876.05 | 0.059 / 0.085 | 71.02 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-33.2%` | 4s DL `-30.8%` | 1s UL `+146.1%` | RTT p50 `-3.5%` | PeakMem `-9.1%`
