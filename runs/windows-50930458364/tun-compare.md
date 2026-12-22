### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 674.64 | 558.95 | 1915.63 | 0.153 / 0.205 | 56.96 |
| **sing-box (Go stack)** | 1143.33 | 1043.36 | 1242.27 | 0.155 / 0.232 | 70.95 |
| **sing-box (gVisor)** | 956.00 | 981.50 | 1192.69 | 0.157 / 0.234 | 69.56 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-41.0%` | 4s DL `-46.4%` | 1s UL `+54.2%` | RTT p50 `-1.3%` | PeakMem `-19.7%`
