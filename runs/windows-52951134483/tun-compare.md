### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 9V45 96-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 2068.73 | 2019.24 | 4672.46 | 0.062 / 0.078 | 46.78 |
| **sing-box (Go stack)** | 2171.19 | 2346.36 | 3477.57 | 0.060 / 0.080 | 72.54 |
| **sing-box (gVisor)** | 2058.06 | 2350.36 | 3489.60 | 0.060 / 0.084 | 72.80 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -5.4% (-13..+22) | -12.6% (-20..-3) | +29.6% (+14..+67) |
| sing-box (gVisor) | -1.0% (-10..+23) | -14.9% (-20..-11) | +32.9% (+11..+62) |
