### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1752.64 | 1533.78 | 2706.50 | 0.059 / 1.128 | 45.61 |
| **sing-box (Go stack)** | 2055.48 | 2119.51 | 1852.63 | 0.061 / 0.092 | 67.33 |
| **sing-box (gVisor)** | 2032.60 | 1913.86 | 2935.01 | 0.061 / 0.088 | 69.65 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-14.7%` | 4s DL `-27.6%` | 1s UL `+46.1%` | RTT p50 `-3.3%` | PeakMem `-32.3%`
