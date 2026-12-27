### Windows TUN Performance (MTU 9000)

Runner: `Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1234.68 | 1177.43 | 1677.62 | 0.126 / 0.195 | 43.37 |
| **sing-box (Go stack)** | 1198.20 | 1207.62 | 1345.57 | 0.125 / 0.184 | 73.07 |
| **sing-box (gVisor)** | 1223.34 | 1223.50 | 1382.17 | 0.127 / 0.227 | 72.59 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | +2.5% (-4..+7) | -1.7% (-9..+3) | +27.7% (+13..+52) |
| sing-box (gVisor) | +1.1% (-6..+23) | -3.5% (-6..+0) | +21.4% (+17..+41) |
