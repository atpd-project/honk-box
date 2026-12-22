### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 713.86 | 701.81 | 1932.85 | 0.149 / 0.209 | 60.47 |
| **sing-box (Go stack)** | 952.04 | 1017.95 | 1162.98 | 0.157 / 0.276 | 70.62 |
| **sing-box (gVisor)** | 1027.45 | 931.52 | 1192.38 | 0.155 / 0.256 | 71.55 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-25.0%` | 4s DL `-31.1%` | 1s UL `+66.2%` | RTT p50 `-5.1%` | PeakMem `-14.4%`
