Changed

- Memory telemetry in the native API reads its procfs and cgroup files in one blocking task instead of up to eight at once.
