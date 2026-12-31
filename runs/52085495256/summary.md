# Stress Compare run 52085495256 (no bench data — non-AWS re-dispatch)

- **Workflow**: `Stress Compare (AWS 20G Soft-Router)`
- **Branch / commit**: `testing` / `b9e5bc5ab46af8bfe723c093e657ddf18705fbcd`
- **Created / updated (UTC)**: `2026-12-27T09:05:07Z` / `2026-12-27T09:38:10Z`
- **Conclusion**: `success`
- **Bench data**: none. The stress job landed on a non-AWS runner and re-dispatched (`require_aws`); no `bench-router` artifact was produced. Archived 2026-12-31 before run deletion so the run id and metadata remain traceable.
- **Artifact**: none.

## Jobs

| Job | Conclusion | Started (UTC) | Completed (UTC) |
|---|---|---|---|
| Build honk binaries (off AWS runner) | success | 2026-12-27T09:05:11Z | 2026-12-27T09:37:17Z |
| honk vs sing-box / concord stress comparison | success | 2026-12-27T09:37:19Z | 2026-12-27T09:38:09Z |
