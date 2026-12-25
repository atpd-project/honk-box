### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 9V45 96-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2504.33 | 2349.12 | 4427.76 | 0.063 / 0.084 | 43.23 |
| **sing-box (Go stack)** | 2907.64 | 2563.06 | 2955.87 | 0.062 / 0.102 | 72.96 |
| **sing-box (gVisor)** | 2930.09 | 2614.18 | 2860.72 | 0.061 / 0.094 | 72.79 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -13.7% (-18..+13) | -7.1% (-16..+35) | +44.3% (+24..+92) |
| sing-box (gVisor) | -14.6% (-21..-6) | -11.0% (-18..+2) | +54.6% (+36..+91) |
