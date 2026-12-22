### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1638.65 | 1540.23 | 1761.76 | 0.104 / 0.162 | 70.69 |
| **sing-box (Go stack)** | 1665.86 | 1367.88 | 1649.56 | 0.091 / 0.137 | 69.50 |
| **sing-box (gVisor)** | 1715.84 | 1559.78 | 1214.69 | 0.099 / 0.154 | 68.61 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-1.6%` | 4s DL `+12.6%` | 1s UL `+6.8%` | RTT p50 `+14.3%` | PeakMem `+1.7%`
