### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 574.82 | 709.44 | 1894.95 | 0.148 / 0.211 | 69.41 |
| **sing-box (Go stack)** | 1022.80 | 1036.86 | 1391.55 | 0.160 / 0.211 | 69.32 |
| **sing-box (gVisor)** | 1014.04 | 1021.94 | 1202.78 | 0.159 / 0.224 | 73.38 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-43.8%` | 4s DL `-31.6%` | 1s UL `+36.2%` | RTT p50 `-7.5%` | PeakMem `+0.1%`
