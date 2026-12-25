### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 7763 64-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 825.21 | 818.35 | 2147.30 | 0.159 / 0.215 | 41.92 |
| **sing-box (Go stack)** | 970.25 | 1107.12 | 1698.11 | 0.156 / 0.221 | 72.94 |
| **sing-box (gVisor)** | 980.14 | 1123.37 | 1676.49 | 0.157 / 0.228 | 72.50 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -13.8% (-25..+11) | -24.3% (-29..-9) | +28.0% (+21..+48) |
| sing-box (gVisor) | -13.1% (-24..-0) | -23.8% (-32..+0) | +30.6% (+17..+70) |
