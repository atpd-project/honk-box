### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1134.22 | 1026.72 | 1654.97 | 0.095 / 0.127 | 59.98 |
| **sing-box (Go stack)** | 1235.38 | 1041.49 | 1496.96 | 0.096 / 0.164 | 71.57 |
| **sing-box (gVisor)** | 1215.45 | 1237.99 | 1322.25 | 0.092 / 0.189 | 68.73 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-8.2%` | 4s DL `-1.4%` | 1s UL `+10.6%` | RTT p50 `-1.0%` | PeakMem `-16.2%`
