### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 710.00 | 749.30 | 1566.56 | 0.149 / 0.191 | 59.61 |
| **sing-box (Go stack)** | 977.63 | 947.03 | 1521.14 | 0.154 / 0.226 | 69.87 |
| **sing-box (gVisor)** | 1006.86 | 960.13 | 921.12 | 0.177 / 0.272 | 71.84 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-27.4%` | 4s DL `-20.9%` | 1s UL `+3.0%` | RTT p50 `-3.2%` | PeakMem `-14.7%`
