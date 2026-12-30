# Benchmark Reviews Archive

- [BENCH-2026-12-30-7a5492b3f.md](BENCH-2026-12-30-7a5492b3f.md) — **Post-Refactor 3-Pillar Audit** (`7a5492b3f` / `1a17021ac`: Linux `52655779859` 38/38, Windows `52658575751` 27/27, AWS 20G `52662381089` 56/56 & 33/33 sweep vs `sing-box` eBPF; **HOLD** Diamond upgrade pending AWS `trojan`/`ss_aead`/`anytls` TCP 8s & Windows shared-sb `hysteria2¹` check).
- **Current Diamond Baseline (`v0.1.0-beta.21`, 2026-12-27)** — AWS 20G [`runs/52126517774/`](../runs/52126517774/summary.md) (`ef6b470c8`, 56 scenarios, 0 err/0% loss) + Linux/Windows 65/65 E2E [`runs/server-52088929751/`](../runs/server-52088929751/summary.md) & [`runs/windows-52088929751/`](../runs/windows-52088929751/summary.md) (`c6e5506f`).
- [DEVICE-AND-BENCH-2026-12-25-9b6deaf92.md](DEVICE-AND-BENCH-2026-12-25-9b6deaf92.md) — 2026-12-25 real-device verification (`533346448` 21/21 non-TUN PASS, Linux/Windows TUN, cross-border TTFB) & `bench.yml #51788475196` (`9b6deaf92`) audit vs previous Diamond Baseline `36cb9d1b8`.
- [BASELINE-2026-12-24-36cb9d1b8.md](BASELINE-2026-12-24-36cb9d1b8.md) — Previous Diamond Baseline (`36cb9d1b8`, Blacksmith CI `51512672641`, Full 16/16 CI `51458052498`, AWS 35-scenario `51442927086`, Bare-Metal Windows TUN 2×12 rounds `eebf403ec`; Architecture `9.6+/10`).
- [BASELINE-2026-12-24-63ee805c2.md](BASELINE-2026-12-24-63ee805c2.md) — Previous Diamond Baseline (`63ee805c2`, 16/16 Full CI `51366479315`, Linux `51362067445`, Windows `51366486882`, AWS 35-scenario `51362395200`; Architecture `9.6/10`).
- [BASELINE-2026-12-23-51260628941.md](BASELINE-2026-12-23-51260628941.md) — Previous Golden Baseline `51260628941` (`0a465df59`, post-#91/#110/#111/#112).
- [TRAILING-2026-12-23.md](TRAILING-2026-12-23.md) — Updated trailing metrics tracker for `51260628941` (`0a465df59`).
- [BASELINE-2026-12-22-51031197513.md](BASELINE-2026-12-22-51031197513.md) — Previous Golden Baseline `51031197513` (`2bd831c20`), replacing `50978531870` (`656a90d3f`).
- [BASELINE-2026-12-22.md](BASELINE-2026-12-22.md) — Earlier Golden Baseline `50978531870` (`656a90d3f`), replacing `50726021612` (`v0.1.0-beta.20`).
- [`REVIEW-2026-12-17.md`](REVIEW-2026-12-17.md) — 2026-12-17 data review and `bench` branch governance recommendations (Issue #37).
- [INVALID-SERVER-RUNS-2026-12-19.md](INVALID-SERVER-RUNS-2026-12-19.md) — `server-50283532488` / `server-50317919933` invalidated (`par4_cores_server == 0.0`, fixed in `269db01c` / `6c245bb6`).
