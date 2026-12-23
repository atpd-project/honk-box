### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2363.24 | 2125.09 | 3120.19 | 0.056 / 0.075 | 61.59 |
| **sing-box (Go stack)** | 2929.64 | 2815.31 | 1844.48 | 0.060 / 0.094 | 67.17 |
| **sing-box (gVisor)** | 2679.35 | 2584.36 | 2572.95 | 0.058 / 0.099 | 70.95 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-19.3%` | 4s DL `-24.5%` | 1s UL `+69.2%` | RTT p50 `-6.7%` | PeakMem `-8.3%`
