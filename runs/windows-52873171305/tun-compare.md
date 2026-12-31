### Windows TUN Performance (MTU 9000)

Runner: `AMD EPYC 7763 64-Core Processor`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 812.21 | 830.19 | 2267.42 | 0.161 / 0.224 | 47.97 |
| **sing-box (Go stack)** | 1020.85 | 1101.26 | 1778.47 | 0.160 / 0.242 | 72.43 |
| **sing-box (gVisor)** | 986.43 | 1073.00 | 1757.60 | 0.161 / 0.260 | 72.57 |

`honk-box (honk-netstack)` against each engine, paired by round: median (min..max).

| Against | 1-Stream DL | 4-Stream DL | 1-Stream UL |
| --- | ---: | ---: | ---: |
| sing-box (Go stack) | -21.5% (-28..-3) | -24.9% (-30..-11) | +28.8% (+11..+57) |
| sing-box (gVisor) | -18.4% (-25..-5) | -22.4% (-28..-13) | +26.6% (+10..+57) |
