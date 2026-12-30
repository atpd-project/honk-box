### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 9V45 96-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1979.11 | 1950.49 | 4277.66 | 0.063 / 0.083 | 46.41 |
| **sing-box (Go stack)** | 2063.87 | 2094.86 | 3330.61 | 0.062 / 0.096 | 72.90 |
| **sing-box (gVisor)** | 2072.04 | 2237.34 | 3222.03 | 0.061 / 0.090 | 72.56 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -2.8% (-16..+16) | -8.9% (-18..+4) | +31.7% (+17..+70) |
| sing-box (gVisor) | -5.7% (-11..+8) | -13.7% (-23..-6) | +37.5% (+15..+83) |
