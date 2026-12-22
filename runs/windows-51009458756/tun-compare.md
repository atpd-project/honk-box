### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1587.37 | 1448.67 | 1694.65 | 0.097 / 0.143 | 68.32 |
| **sing-box (Go stack)** | 1465.92 | 1505.75 | 1182.57 | 0.108 / 0.168 | 68.97 |
| **sing-box (gVisor)** | 1633.40 | 1534.68 | 1153.85 | 0.109 / 0.170 | 70.27 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+8.3%` | 4s DL `-3.8%` | 1s UL `+43.3%` | RTT p50 `-10.2%` | PeakMem `-0.9%`
