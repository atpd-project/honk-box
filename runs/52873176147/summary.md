# Stress Compare run 52873176147 (no bench data — non-AWS re-dispatch)

- **Workflow**: `Stress Compare (AWS 20G Soft-Router)`
- **Branch / commit**: `testing` / `a90303618537e4297a931643e14129075962e8c3`
- **Created / updated (UTC)**: `2026-12-31T00:46:17Z` / `2026-12-31T01:07:57Z`
- **Conclusion**: `success`
- **Bench data**: none. The stress job landed on a non-AWS runner and re-dispatched (`require_aws`); no `bench-router` artifact was produced. Archived 2026-12-31 before run deletion so the run id and metadata remain traceable.
- **Artifact**: `stress-honk-binaries-52873176147` (21297395 bytes) contained only the `honk-box` binary (48035328 bytes, sha256 `925ab0219066356f706b85c358b1a974cd45c23d2f0beac79a09839933ea60f5`); binaries are not archived in git.

## Jobs

| Job | Conclusion | Started (UTC) | Completed (UTC) |
|---|---|---|---|
| Build honk binaries (off AWS runner) | success | 2026-12-31T00:46:21Z | 2026-12-31T01:06:59Z |
| honk vs sing-box / concord stress comparison | success | 2026-12-31T01:07:08Z | 2026-12-31T01:07:56Z |
