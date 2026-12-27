Changed

- Batch Linux TUN reads per readiness check, coalesce multi-queue handoff gathers, eliminate per-I/O readiness mutex locking on the busy queue-reactor fast path, batch epoll drain locking, and avoid remapping the 4 MiB receive buffer while TCP flows remain active.
