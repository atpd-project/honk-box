### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 9V45 96-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1881.45 | 1806.09 | 4388.91 | 0.065 / 0.096 | 42.69 |
| **sing-box (Go stack)** | 2008.92 | 2127.36 | 3258.02 | 0.064 / 0.103 | 72.40 |
| **sing-box (gVisor)** | 1975.47 | 2077.93 | 3239.59 | 0.065 / 0.106 | 72.50 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -5.8% (-16..+20) | -14.3% (-18..+3) | +33.1% (+21..+65) |
| sing-box (gVisor) | -6.3% (-11..+7) | -13.0% (-18..-8) | +38.8% (+11..+65) |
