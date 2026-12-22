### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 742.28 | 703.41 | 1496.90 | 0.157 / 0.221 | 60.09 |
| **sing-box (Go stack)** | 934.55 | 1034.42 | 1160.55 | 0.162 / 0.207 | 71.41 |
| **sing-box (gVisor)** | 1007.05 | 988.48 | 1709.39 | 0.161 / 0.305 | 70.41 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-20.6%` | 4s DL `-32.0%` | 1s UL `+29.0%` | RTT p50 `-3.1%` | PeakMem `-15.9%`
