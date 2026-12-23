### Windows TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 676.98 | 672.64 | 1649.34 | 0.159 / 0.209 | 60.55 |
| **sing-box (Go stack)** | 936.35 | 951.87 | 1642.39 | 0.164 / 0.230 | 70.45 |
| **sing-box (gVisor)** | 990.72 | 933.91 | 1199.31 | 0.158 / 0.244 | 72.15 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `-27.7%` | 4s DL `-29.3%` | 1s UL `+0.4%` | RTT p50 `-3.0%` | PeakMem `-14.1%`
