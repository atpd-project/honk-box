### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 597.32 | 716.36 | 1277.00 | 0.070 / 5.808 | 69.80 |
| **sing-box (Go stack)** | 854.34 | 772.31 | 1095.78 | 0.155 / 0.264 | 72.86 |
| **sing-box (gVisor)** | 857.10 | 860.49 | 1353.17 | 0.154 / 0.277 | 72.16 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-30.1%` | 4s DL `-7.2%` | 1s UL `+16.5%` | RTT p50 `-54.8%` | PeakMem `-4.2%`
