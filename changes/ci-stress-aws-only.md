Internal

- Skip redundant `build` jobs on `stress-compare.yml` AWS runner retries by passing `binaries_run_id` and downloading the already-built `honk-core`/`honk-server` artifacts from the first attempt.
