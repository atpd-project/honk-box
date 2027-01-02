### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 9V45 96-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2690.82 | 2700.68 | 5048.32 | 0.063 / 0.103 | 46.74 |
| **sing-box (Go stack)** | 3094.15 | 2935.10 | 3272.30 | 0.061 / 0.110 | 72.71 |
| **sing-box (gVisor)** | 3035.85 | 2970.10 | 3332.97 | 0.062 / 0.108 | 72.53 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -13.0% (-17..+2) | -7.6% (-15..+6) | +40.9% (+29..+68) |
| sing-box (gVisor) | -11.0% (-17..-1) | -10.4% (-13..+1) | +46.8% (+16..+75) |
