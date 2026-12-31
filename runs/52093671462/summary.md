# Stress Compare run 52093671462 (no bench data — non-AWS re-dispatch)

- **Workflow**: `Stress Compare (AWS 20G Soft-Router)`
- **Branch / commit**: `testing` / `be2102ab49431bc85434a43d5e0a68d866dbd21f`
- **Created / updated (UTC)**: `2026-12-27T10:17:08Z` / `2026-12-27T10:48:39Z`
- **Conclusion**: `success`
- **Bench data**: none. The stress job landed on a non-AWS runner and re-dispatched (`require_aws`); no `bench-router` artifact was produced. Archived 2026-12-31 before run deletion so the run id and metadata remain traceable.
- **Artifact**: none.

## Jobs

| Job | Conclusion | Started (UTC) | Completed (UTC) |
|---|---|---|---|
| Build honk binaries (off AWS runner) | success | 2026-12-27T10:17:12Z | 2026-12-27T10:47:50Z |
| honk vs sing-box / concord stress comparison | success | 2026-12-27T10:47:52Z | 2026-12-27T10:48:38Z |
