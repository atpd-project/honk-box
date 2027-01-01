Added

- Tsubasa `CAP_ALONG` (bit 17): sliding-window FEC on client and server, with a per-path `came` bitmap in reports.
- Tsubasa lossy-WAN benchmark (`ci/tsubasa-bench-wan.py`) and an on-demand `bench_wan` workflow job.
- Tsubasa paths find their rate from one-way delay and delivery rate. A short, slower stretch of sending tells loss of the path itself from loss caused by sending too fast; moderate jitter, route changes and quiet times do not slow the sender for long.
- Tsubasa sends bulk data in stripes of up to 48 packets, and repairs are built when they are sent, so they do not pile up.
- Tsubasa resends `ServerHello` under loss, keeps TCP frames that arrive before their `Open`, and ends a finished stream on a `SEEN` report too.
