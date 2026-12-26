### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 7763 64-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 807.06 | 823.09 | 2242.10 | 0.160 / 0.225 | 41.82 |
| **sing-box (Go stack)** | 994.51 | 1098.75 | 1749.57 | 0.160 / 0.242 | 72.64 |
| **sing-box (gVisor)** | 995.78 | 1074.45 | 1740.47 | 0.160 / 0.228 | 72.75 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -17.2% (-27..-8) | -25.5% (-32..-18) | +29.1% (+8..+39) |
| sing-box (gVisor) | -17.7% (-26..-13) | -23.0% (-33..-19) | +27.3% (+20..+42) |
