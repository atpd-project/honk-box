### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1100.78 | 1029.83 | 1989.51 | 0.099 / 0.131 | 60.63 |
| **sing-box (Go stack)** | 1325.98 | 1261.73 | 1353.02 | 0.101 / 0.140 | 70.54 |
| **sing-box (gVisor)** | 1257.16 | 1199.66 | 1768.42 | 0.101 / 0.154 | 72.35 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-17.0%` | 4s DL `-18.4%` | 1s UL `+47.0%` | RTT p50 `-2.0%` | PeakMem `-14.0%`
