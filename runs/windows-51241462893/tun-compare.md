### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 677.33 | 707.59 | 1595.17 | 0.153 / 0.200 | 59.47 |
| **sing-box (Go stack)** | 1078.45 | 982.07 | 1624.04 | 0.160 / 0.248 | 69.42 |
| **sing-box (gVisor)** | 971.04 | 967.45 | 1650.29 | 0.153 / 0.258 | 71.27 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-37.2%` | 4s DL `-27.9%` | 1s UL `-1.8%` | RTT p50 `-4.4%` | PeakMem `-14.3%`
