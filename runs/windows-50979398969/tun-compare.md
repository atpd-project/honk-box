### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2754.77 | 2420.47 | 2735.08 | 0.056 / 0.070 | 60.70 |
| **sing-box (Go stack)** | 3251.47 | 2875.17 | 2337.93 | 0.056 / 0.094 | 67.29 |
| **sing-box (gVisor)** | 3264.39 | 2968.83 | 1948.34 | 0.056 / 0.073 | 70.43 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-15.3%` | 4s DL `-15.8%` | 1s UL `+17.0%` | RTT p50 `+0.0%` | PeakMem `-9.8%`
