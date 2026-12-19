### Windows Wintun TUN Performance (`honk-box` vs `sing-box` Go stack, MTU 9000)

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1586.14 | 1539.72 | 1294.68 | 0.100 / 0.152 | 34.68 |
| **sing-box (Go stack)** | 1436.07 | 1491.23 | 1396.91 | 0.097 / 0.167 | 71.59 |
| **sing-box (gVisor)** | 1337.80 | 1478.70 | 1294.91 | 0.095 / 0.151 | 66.91 |

**Delta (`honk` vs `sing-box` Go stack)**: 1s DL `+10.5%` | 4s DL `+3.3%` | 1s UL `-7.3%` | RTT p50 `+3.1%` | PeakMem `-51.6%`
