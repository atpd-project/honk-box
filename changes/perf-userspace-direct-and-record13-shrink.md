Internal

- Skipped per-connection allocations and redundant timeout wrappers on untracked Linux userspace direct TCP connects, and raised the TLS 1.3 `record13` receive-buffer shrink threshold to avoid mid-stream buffer re-zeroing under multiplexed transfers.
