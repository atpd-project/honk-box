### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 9V74 80-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1547.11 | 1515.17 | 3036.31 | 0.082 / 0.113 | 46.72 |
| **sing-box (Go stack)** | 1670.20 | 1686.36 | 2459.79 | 0.082 / 0.133 | 72.50 |
| **sing-box (gVisor)** | 1754.09 | 1654.48 | 2461.19 | 0.082 / 0.125 | 72.60 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -7.5% (-16..+13) | -10.2% (-14..+7) | +25.6% (-9..+35) |
| sing-box (gVisor) | -12.0% (-17..-3) | -7.4% (-14..+15) | +21.8% (-13..+58) |
