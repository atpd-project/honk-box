### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 7763 64-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 841.88 | 840.94 | 2175.44 | 0.161 / 0.225 | 46.50 |
| **sing-box (Go stack)** | 1023.82 | 1106.58 | 1712.19 | 0.157 / 0.235 | 73.04 |
| **sing-box (gVisor)** | 1007.09 | 1098.05 | 1648.27 | 0.159 / 0.221 | 72.36 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -17.3% (-23..-7) | -23.7% (-28..-16) | +30.1% (+12..+50) |
| sing-box (gVisor) | -17.0% (-25..-9) | -23.4% (-29..-18) | +30.9% (+17..+49) |
