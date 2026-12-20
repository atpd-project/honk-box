### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 753.95 | 1079.38 | 1847.39 | 0.151 / 0.221 | 45.27 |
| **sing-box (Go stack)** | 841.41 | 925.67 | 1100.71 | 0.157 / 0.204 | 70.58 |
| **sing-box (gVisor)** | 745.25 | 743.90 | 1192.36 | 0.153 / 0.243 | 70.48 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-10.4%` | 4s DL `+16.6%` | 1s UL `+67.8%` | RTT p50 `-3.8%` | PeakMem `-35.9%`
