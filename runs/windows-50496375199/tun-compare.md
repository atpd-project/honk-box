### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 718.36 | 726.30 | 1989.46 | 0.151 / 0.210 | 31.98 |
| **sing-box (Go stack)** | 1030.91 | 989.64 | 1458.67 | 0.157 / 0.234 | 72.78 |
| **sing-box (gVisor)** | 1127.95 | 1001.22 | 1174.30 | 0.160 / 0.268 | 72.21 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-30.3%` | 4s DL `-26.6%` | 1s UL `+36.4%` | RTT p50 `-3.8%` | PeakMem `-56.1%`
