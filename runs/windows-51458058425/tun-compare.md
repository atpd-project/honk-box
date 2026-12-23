### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 704.07 | 690.25 | 2045.55 | 0.154 / 0.203 | 60.48 |
| **sing-box (Go stack)** | 1062.20 | 1013.38 | 1190.99 | 0.156 / 0.226 | 71.67 |
| **sing-box (gVisor)** | 1070.10 | 981.38 | 1246.34 | 0.161 / 0.249 | 72.16 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-33.7%` | 4s DL `-31.9%` | 1s UL `+71.8%` | RTT p50 `-1.3%` | PeakMem `-15.6%`
