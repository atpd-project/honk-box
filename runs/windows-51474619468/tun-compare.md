### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1439.91 | 1304.29 | 1827.94 | 0.082 / 0.122 | 57.66 |
| **sing-box (Go stack)** | 1479.82 | 1466.35 | 1557.87 | 0.086 / 0.152 | 68.31 |
| **sing-box (gVisor)** | 1583.39 | 1585.54 | 1421.82 | 0.080 / 0.122 | 70.00 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-2.7%` | 4s DL `-11.1%` | 1s UL `+17.3%` | RTT p50 `-4.7%` | PeakMem `-15.6%`
