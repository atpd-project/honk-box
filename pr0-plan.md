# Single-Engine (`BoxRuntime`) Unification Design & 4-PR Convergence Spec (Rev 3)

- **Baseline:** `testing` @ `dcb203ad6` / `ef6b470c8` (`origin/main` @ `0b632da7a`). Canonical root copy: `SINGLE-ENGINE-SINGBOX-PLAN.md` (Rev 3, closing all 8 P1 blockers B1–B8 and P2 notes from Claude Code's audit on PR #345).
- **Governance:** `sing-box` single-`BoxRuntime` + cross-platform `EngineCore`/`FlowRouter` + Unix `EbpfInboundComponent` architecture approved; `v3` retired. **PR 1 approved for Subagent-driven execution**; **PR 2 gated on all 9 Pre-Dispatch Deepening items** in `SINGLE-ENGINE-SINGBOX-PLAN.md` §2.2.
- **LOC Budget Gate (`ci/check-arch-limits.py`):** Baseline `honk-core` prod LOC = `51,916` (`inbound.rs` = `740` prod / `1,183` total; `userspace.rs` = `1,463` prod). Task 3 enforces `honk-core prod LOC <= 51,916` explicitly (since `--strict-files` only fails at `55,000`) and `0` files `> 1,500` prod lines (`#[cfg(test)] mod tests;` placed on the final line of `flow_router/mod.rs`). Crossing `<= 50,000` lands in PR 2.

See `SINGLE-ENGINE-SINGBOX-PLAN.md` §0–§3 for the authoritative 4-PR roadmap, 9-item PR 2 Pre-Dispatch Deepening Gate, and Rev 3 PR 1 contracts.
