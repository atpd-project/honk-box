Internal

- Split full all-protocol `stress-compare.yml` runs into 3 parallel protocol shards (`direct`, `tcp-core`, `tls-quic`) with `completed_shards` carry-over across AWS runner retries, and add `--merge-reports` to `ci/stress-compare.py` to produce one unified report and chart.
