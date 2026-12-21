### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1755.98 | 1598.13 | 1554.81 | 0.095 / 0.139 | 61.68 |
| **sing-box (Go stack)** | 1751.88 | 1561.10 | 1313.08 | 0.095 / 0.167 | 71.47 |
| **sing-box (gVisor)** | 1165.34 | 1517.80 | 1531.92 | 0.097 / 0.153 | 68.66 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+0.2%` | 4s DL `+2.4%` | 1s UL `+18.4%` | RTT p50 `+0.0%` | PeakMem `-13.7%`
