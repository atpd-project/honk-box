### Windows TUN Performance (MTU 9000)

Runner: `INTEL(R) XEON(R) PLATINUM 8573C`, 4 vCPU. Median of 12 rounds, engine order rotated.

| Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| **honk-box (honk-netstack)** | 1857.34 | 1847.63 | 2049.96 | 0.108 / 0.159 | 42.90 |
