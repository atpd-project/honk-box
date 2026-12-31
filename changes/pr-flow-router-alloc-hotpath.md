Changed

- Eliminate per-connection heap allocations, empty `ReverseMapping` mutex/clock overhead, non-Global mode node scans, and redundant outer `tokio::time::timeout` registration on the direct IP `FlowRouter` hot path.
