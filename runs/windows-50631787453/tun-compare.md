### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 746.11 | 746.46 | 2025.16 | 0.147 / 0.198 | 43.75 |
| **sing-box (Go stack)** | 987.76 | 978.24 | 1401.18 | 0.150 / 0.205 | 69.45 |
| **sing-box (gVisor)** | 1001.09 | 1002.15 | 1272.61 | 0.153 / 0.268 | 70.25 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-24.5%` | 4s DL `-23.7%` | 1s UL `+44.5%` | RTT p50 `-2.0%` | PeakMem `-37.0%`
