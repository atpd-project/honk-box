### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1917.60 | 1950.46 | 1807.74 | 0.085 / 0.124 | 61.08 |
| **sing-box (Go stack)** | 1808.77 | 1716.37 | 1176.06 | 0.087 / 0.121 | 68.85 |
| **sing-box (gVisor)** | 2016.52 | 1935.86 | 1328.04 | 0.085 / 0.153 | 69.97 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+6.0%` | 4s DL `+13.6%` | 1s UL `+53.7%` | RTT p50 `-2.3%` | PeakMem `-11.3%`
