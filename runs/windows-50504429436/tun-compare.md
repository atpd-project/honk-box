### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 715.53 | 710.35 | 1531.74 | 0.148 / 0.192 | 42.94 |
| **sing-box (Go stack)** | 1073.77 | 1014.37 | 1154.96 | 0.153 / 0.213 | 69.68 |
| **sing-box (gVisor)** | 1093.62 | 993.51 | 1247.50 | 0.150 / 0.196 | 69.84 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-33.4%` | 4s DL `-30.0%` | 1s UL `+32.6%` | RTT p50 `-3.3%` | PeakMem `-38.4%`
