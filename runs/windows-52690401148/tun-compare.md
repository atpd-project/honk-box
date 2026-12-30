### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 7763 64-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 860.53 | 861.42 | 2284.92 | 0.159 / 0.214 | 46.05 |
| **sing-box (Go stack)** | 997.42 | 1105.38 | 1723.21 | 0.156 / 0.227 | 72.77 |
| **sing-box (gVisor)** | 1001.34 | 1118.57 | 1750.17 | 0.156 / 0.222 | 72.78 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -14.1% (-20..-4) | -22.2% (-29..-17) | +30.8% (+15..+58) |
| sing-box (gVisor) | -14.2% (-25..-4) | -22.1% (-27..-19) | +31.6% (+15..+45) |
