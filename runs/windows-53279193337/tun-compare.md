### Windows TUN Performance (MTU 9000)

Runner: `INTEL(R) XEON(R) PLATINUM 8573C`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1939.81 | 1917.93 | 2236.06 | 0.107 / 0.157 | 47.19 |
| **sing-box (Go stack)** | 1702.27 | 1778.95 | 1730.33 | 0.104 / 0.171 | 72.42 |
| **sing-box (gVisor)** | 1787.46 | 1744.64 | 1767.27 | 0.106 / 0.190 | 72.55 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | +13.7% (-1..+20) | +7.8% (+2..+14) | +28.1% (+8..+60) |
| sing-box (gVisor) | +9.7% (+4..+22) | +12.1% (+2..+24) | +25.2% (+5..+36) |
