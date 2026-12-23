### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1631.94 | 1475.91 | 2372.67 | 0.063 / 0.148 | 60.65 |
| **sing-box (Go stack)** | 2100.67 | 2089.54 | 1863.13 | 0.062 / 0.086 | 71.64 |
| **sing-box (gVisor)** | 2197.80 | 1945.05 | 1786.27 | 0.062 / 0.085 | 70.39 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-22.3%` | 4s DL `-29.4%` | 1s UL `+27.3%` | RTT p50 `+1.6%` | PeakMem `-15.3%`
