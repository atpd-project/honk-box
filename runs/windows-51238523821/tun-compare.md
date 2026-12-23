### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1652.09 | 1893.40 | 4078.20 | 0.065 / 0.082 | 61.19 |
| **sing-box (Go stack)** | 2149.90 | 2245.98 | 3358.12 | 0.061 / 0.607 | 69.73 |
| **sing-box (gVisor)** | 2321.48 | 2145.05 | 2411.92 | 0.058 / 0.100 | 67.96 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-23.2%` | 4s DL `-15.7%` | 1s UL `+21.4%` | RTT p50 `+6.6%` | PeakMem `-12.2%`
