# Stress Compare run 52121286840 (no bench data — non-AWS re-dispatch)

- **Workflow**: `Stress Compare (AWS 20G Soft-Router)`
- **Branch / commit**: `testing` / `ef6b470c83e170822f67ba99b22601f7a6717a8a`
- **Created / updated (UTC)**: `2026-12-27T14:15:42Z` / `2026-12-27T14:55:38Z`
- **Conclusion**: `success`
- **Bench data**: none. The stress job landed on a non-AWS runner and re-dispatched (`require_aws`); no `bench-router` artifact was produced. Archived 2026-12-31 before run deletion so the run id and metadata remain traceable.
- **Artifact**: none.

## Jobs

| Job | Conclusion | Started (UTC) | Completed (UTC) |
|---|---|---|---|
| Build honk binaries (off AWS runner) | success | 2026-12-27T14:15:47Z | 2026-12-27T14:54:41Z |
| honk vs sing-box / concord stress comparison | success | 2026-12-27T14:54:44Z | 2026-12-27T14:55:38Z |
