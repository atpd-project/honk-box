### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 873.76 | 967.28 | 2077.56 | 0.150 / 0.210 | 45.19 |
| **sing-box (Go stack)** | 897.44 | 827.68 | 1034.94 | 0.153 / 0.231 | 71.00 |
| **sing-box (gVisor)** | 923.94 | 1003.34 | 1055.44 | 0.187 / 0.458 | 69.40 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-2.6%` | 4s DL `+16.9%` | 1s UL `+100.7%` | RTT p50 `-2.0%` | PeakMem `-36.4%`
