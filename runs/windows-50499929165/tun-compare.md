### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 702.37 | 726.76 | 1860.85 | 0.149 / 0.242 | 33.38 |
| **sing-box (Go stack)** | 1133.45 | 1035.15 | 1111.99 | 0.154 / 0.277 | 70.09 |
| **sing-box (gVisor)** | 959.11 | 1026.46 | 1649.96 | 0.152 / 0.215 | 70.56 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-38.0%` | 4s DL `-29.8%` | 1s UL `+67.3%` | RTT p50 `-3.2%` | PeakMem `-52.4%`
