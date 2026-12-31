Added

- Tsubasa `CAP_ALONG` (bit 17) sliding-window FEC runtime wiring with per-path 128-bit `came` bitmap feedback across client and server sessions.
- Tsubasa multipath rate control and FEC upgrades: 10-round `PeakRate` max-filter, differential `RateLoss` congestion classifier, `min_rtt`-based `reverse_flight` cwnd, CC-budgeted pacing, 4 MiB UDP buffers, three-tier binomial FEC (`0.55` / `0.97` / `0.995`), pre-`Open` TCP frame buffering, and `ServerHello` retransmit under loss.
- Tsubasa M2 lossy-WAN bidirectional benchmark harness (`ci/tsubasa-bench-wan.py`) and on-demand `bench_wan` workflow job.
