### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1513.17 | 1432.15 | 3271.58 | 0.067 / 0.111 | 61.40 |
| **sing-box (Go stack)** | 1966.53 | 1755.71 | 3234.19 | 0.062 / 0.099 | 73.20 |
| **sing-box (gVisor)** | 1805.20 | 1677.37 | 1817.74 | 0.065 / 0.104 | 72.38 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-23.1%` | 4s DL `-18.4%` | 1s UL `+1.2%` | RTT p50 `+8.1%` | PeakMem `-16.1%`
