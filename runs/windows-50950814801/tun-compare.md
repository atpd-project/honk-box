### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1503.24 | 1344.93 | 2824.88 | 0.079 / 0.096 | 61.35 |
| **sing-box (Go stack)** | 1733.58 | 1591.12 | 2462.82 | 0.078 / 0.112 | 70.13 |
| **sing-box (gVisor)** | 1962.00 | 1580.38 | 1547.00 | 0.078 / 0.107 | 68.79 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-13.3%` | 4s DL `-15.5%` | 1s UL `+14.7%` | RTT p50 `+1.3%` | PeakMem `-12.5%`
