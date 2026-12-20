### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1465.16 | 1420.65 | 2992.57 | 0.082 / 0.121 | 46.00 |
| **sing-box (Go stack)** | 1628.32 | 1516.98 | 1343.60 | 0.084 / 0.135 | 70.89 |
| **sing-box (gVisor)** | 1567.69 | 1485.73 | 2030.02 | 0.084 / 0.128 | 71.36 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-10.0%` | 4s DL `-6.4%` | 1s UL `+122.7%` | RTT p50 `-2.4%` | PeakMem `-35.1%`
