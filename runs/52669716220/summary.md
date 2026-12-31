# Stress Compare run 52669716220 (no bench data — non-AWS re-dispatch)

- **Workflow**: `Stress Compare (AWS 20G Soft-Router)`
- **Branch / commit**: `testing` / `7a5492b3f5697a6e5fa0abe32923b1997cd99d00`
- **Created / updated (UTC)**: `2026-12-30T03:17:30Z` / `2026-12-30T03:43:43Z`
- **Conclusion**: `success`
- **Bench data**: none. The stress job landed on a non-AWS runner and re-dispatched (`require_aws`); no `bench-router` artifact was produced. Archived 2026-12-31 before run deletion so the run id and metadata remain traceable.
- **Artifact**: `stress-honk-binaries-52669716220` (24854061 bytes) contained only the `honk-box` binary (56910208 bytes, sha256 `c2c852ea4a4d3b7fed411fb18f6d94c55b89da00f486352a7a0fc6eaa07a8af1`); binaries are not archived in git.

## Jobs

| Job | Conclusion | Started (UTC) | Completed (UTC) |
|---|---|---|---|
| Build honk binaries (off AWS runner) | success | 2026-12-30T03:17:35Z | 2026-12-30T03:42:57Z |
| honk vs sing-box / concord stress comparison | success | 2026-12-30T03:43:00Z | 2026-12-30T03:43:42Z |
