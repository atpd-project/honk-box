Changed

- Batch Linux TUN reads per readiness check, coalesce multi-queue handoff gathers, eliminate per-I/O readiness mutex locking on the busy queue-reactor fast path, and batch epoll drain locking.
