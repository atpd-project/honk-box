### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1622.46 | 1543.40 | 2614.39 | 0.079 / 0.126 | 61.20 |
| **sing-box (Go stack)** | 1496.69 | 1479.88 | 1196.30 | 0.083 / 0.165 | 73.64 |
| **sing-box (gVisor)** | 1596.76 | 1411.70 | 1492.43 | 0.107 / 0.164 | 68.40 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+8.4%` | 4s DL `+4.3%` | 1s UL `+118.5%` | RTT p50 `-4.8%` | PeakMem `-16.9%`
