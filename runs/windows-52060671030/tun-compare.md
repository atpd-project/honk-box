### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 7763 64-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 835.13 | 844.86 | 2335.93 | 0.157 / 0.218 | 44.28 |
| **sing-box (Go stack)** | 1040.06 | 1129.51 | 1789.36 | 0.159 / 0.234 | 72.41 |
| **sing-box (gVisor)** | 1031.40 | 1134.67 | 1825.08 | 0.159 / 0.237 | 72.70 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -18.0% (-28..-1) | -24.2% (-33..-17) | +30.4% (+21..+51) |
| sing-box (gVisor) | -18.8% (-26..+1) | -25.6% (-31..-14) | +29.0% (+14..+55) |
