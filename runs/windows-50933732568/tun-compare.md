### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 895.03 | 863.22 | 1927.67 | 0.169 / 0.255 | 60.65 |
| **sing-box (Go stack)** | 925.68 | 884.87 | 1254.41 | 0.154 / 0.273 | 71.84 |
| **sing-box (gVisor)** | 971.16 | 757.54 | 783.36 | 0.166 / 0.293 | 71.87 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-3.3%` | 4s DL `-2.4%` | 1s UL `+53.7%` | RTT p50 `+9.7%` | PeakMem `-15.6%`
