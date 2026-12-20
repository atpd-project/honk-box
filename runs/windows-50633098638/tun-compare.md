### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1412.97 | 1278.89 | 1316.13 | 0.105 / 0.137 | 44.68 |
| **sing-box (Go stack)** | 1290.56 | 1247.73 | 1371.63 | 0.112 / 0.244 | 71.42 |
| **sing-box (gVisor)** | 1399.23 | 1207.87 | 1280.16 | 0.107 / 0.224 | 69.91 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+9.5%` | 4s DL `+2.5%` | 1s UL `-4.0%` | RTT p50 `-6.3%` | PeakMem `-37.4%`
