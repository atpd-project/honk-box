### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1908.78 | 1899.45 | 1708.15 | 0.080 / 0.100 | 34.42 |
| **sing-box (Go stack)** | 1925.18 | 1828.87 | 1423.88 | 0.079 / 0.107 | 72.36 |
| **sing-box (gVisor)** | 1755.42 | 1912.81 | 1425.13 | 0.112 / 0.159 | 68.98 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-0.9%` | 4s DL `+3.9%` | 1s UL `+20.0%` | RTT p50 `+1.3%` | PeakMem `-52.4%`
