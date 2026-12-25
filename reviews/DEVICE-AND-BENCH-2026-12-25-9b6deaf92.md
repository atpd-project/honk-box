# Real-Device Verification & Benchmark Review — `2026-12-25` (`testing @ 533346448` / `9b6deaf92`)

- **Date**: 2026-12-25
- **Tracked Issues**: [#156](https://github.com/atpd-project/honk-box/issues/156), [#236](https://github.com/atpd-project/honk-box/issues/236)
- **Baseline Anchor**: Diamond Baseline [`36cb9d1b8`](BASELINE-2026-12-24-36cb9d1b8.md)
- **Target Commits Verified**:
  - `testing @ 4be69bd1c` / PR `#235` (`7b52dccbc`) — Linux netns TUN, Windows TUN (Parts A/B/C/E + real HTTP/3 + `pktmon` 0-leak), Android arm64 Y700 sandbox
  - `testing @ 35dfa6bab` (`51761215306`) — Windows Non-TUN Pass 2 (`18/21`), `#245` sniff, `#249` cross-border TTFB, `route_only` 3/3, Phase 4/5/6 extras
  - `testing @ 533346448` (`51782090156`) — Windows Non-TUN Final (**21 / 21 PASS**), unmodified `sing-box` 1.15 config check (`0` unknown fields), `honk-box version` (`#259` + `#260`)
  - `testing @ 9b6deaf92` (`51788475196`) — Full Linux + Windows 24-Protocol & Windows TUN `bench.yml` compare

---

## 1. Local Real-Device Functional & Security Verification (`#156` Phases 3–6)

### 1.1 Windows Non-TUN Autonomous Suite Progression (21 Cases, `127.0.0.1` isolated)

| Build | Commit | Score | Key Milestones / Bugs Caught |
|---|---|---:|---|
| `51714008578` | PR `#235` (`7b52dccbc`) | `4 / 21` | Baseline before `#234`–`#260`; caught **#245** (`mixed`/`socks`/`http` inbounds ignored `action: "sniff"`) |
| `51761215306` | `testing @ 35dfa6bab` | `18 / 21` | Verified `#234`, `#237`, `#238`, `#242`/`#244`, `#243`, `#245`/`#246`, `#248`, `#251`; caught **#253** (Windows `/var/lib/honk\rule_sets` + HTTPS root CA) & **#254** (Security: provider 302 `Referer` query token leak) |
| `51782090156` | `testing @ 533346448` | **`21 / 21 PASS`** | Verified `#253` (`P4.2` HTTP `.srs` & `P4.3` GitHub HTTPS `.srs`), `#254` (`P6.3` `referer=''`, 0 leak), `#255`, `#258`, `#259`, `#260`; unmodified production `sing-box` 1.15 config had **0 unknown fields** |

### 1.2 Additional Real-Device Proofs

- **Linux isolated `ip netns` TUN (`4be69bd1c`, build `51705691821`)**: Part A1–A4 + 10/10 repeat + 0-leak on uplink `veth`, B1 (SSH) / B2 (real ECH via `curl 8.24.0`) / B3 (rule order) 3/3 PASS, C1/C2 2/2 PASS, D (10% bidirectional `netem` loss: 50/50 ok, 0 `LAST-ACK`/`CLOSING`) 2/2 PASS, E (`SIGINT` restore) PASS.
- **Windows TUN (`4be69bd1c` & `#235` `7b52dccbc`)**: Part A **6/6 PASS** incl. real HTTP/3 QUIC sniffing + 10/10 repeat + `pktmon --comp nics` **0 leaked packets**; Part B1 (SSH) & B3 (rule order) PASS; embedded `wintun.dll` 4/4 PASS with no external DLL; Part E clean route/DNS/adapter restore PASS.
- **`action: "resolve"` behavioral matrix (`51761215306`, `35dfa6bab`)**: **3 / 3 PASS** — `route_only: true` and `match_only: true` matched `ip_cidr` while outbound dialed `CONNECT routeonly-probe.invalid:80`; `route_only: false` dialed `CONNECT 223.5.5.5:80`.
- **Phase 4 / 5 / 6 Extra Controls (`35dfa6bab` & Linux `ad6d8fa5`)**:
  - `interrupt_exist_connections: true`: active SOCKS5 TCP echo stream immediately closed/reset on `PUT /proxies/proxy {"name":"block"}` (`204`).
  - Authoritative DNS short TTL (`2s`): cache hit at `t=0.5s`, re-queried upstream at `t=3.5s` (no 600s pinning).
  - Linux & Windows Clash API (`401` unauth vs `200` auth, `204` group switch, Windows Zashboard UI `GET /ui/` -> `200`) + Native API (anonymous `403` on writes, Bearer `401` unauth, **`429 Too Many Requests`** brute-force rate limit at attempt `#21`).

---

## 2. Local Windows Non-TUN First-Packet & Cross-Border TTFB (`honk-box` vs `sing-box`)

Measured on Windows 11 x86_64 (`127.0.0.1:27890` vs `127.0.0.1:27894`, alternating cold connections, zero TUN changes).

### 2.1 Direct External HTTPS (`https://223.5.5.5/`, 15 cold runs each, `socks5h`)

| Path | Success | TCP Connect P50 | TLS P50 | TTFB P50 | TTFB P95 | TTFB Avg |
|---|---:|---:|---:|---:|---:|---:|
| Direct baseline | 15/15 | 1.0 ms | 23.4 ms | 32.4 ms | 36.9 ms | 33.0 ms |
| `honk-box` (`socks5h`) | 15/15 | 0.6 ms | 24.5 ms | 33.6 ms | **47.0 ms** (+4.7) | 35.3 ms |
| `sing-box` (`socks5h`) | 15/15 | 0.6 ms | 25.8 ms | 34.8 ms | 42.3 ms | 35.3 ms |

### 2.2 Cross-Border Interleaved Cold TTFB (`https://cp.cloudflare.com/generate_204`, 10 alternating runs/node)

- **Pre-#249 (`#235` build, no bootstrap DNS TTL cache)**: P95 trailed by **+193 to +328 ms** on 3/4 nodes (filed as **#247**, fixed in **PR #249**).
- **Post-#249 (`testing @ 35dfa6bab`, `51761215306`)**:

| Node | Engine | Success | TLS P50 | TTFB P50 | TTFB P95 | TTFB Avg |
|---|---|---:|---:|---:|---:|---:|
| HK VLESS | `honk-box` | 10/10 | 337.8 ms | 448.3 ms (-95.0) | 648.6 ms (-309.2) | 520.6 ms (-180.1) |
| | `sing-box` | 10/10 | 346.8 ms | 543.3 ms | 957.8 ms | 700.7 ms |
| US VLESS | `honk-box` | 10/10 | 772.8 ms (-3.6) | 1019.4 ms (-10.6) | **1183.4 ms** (+18.3) | 1067.3 ms (-19.1) |
| | `sing-box` | 10/10 | 776.4 ms | 1030.0 ms | 1165.1 ms | 1086.4 ms |
| JP VLESS | `honk-box` | 10/10 | **525.1 ms** | **727.6 ms** (+43.6) | **999.9 ms** (+299.2) | **804.3 ms** (+120.8) |
| | `sing-box` | 10/10 | 517.8 ms | 684.0 ms | 700.7 ms | 683.5 ms |
| US Trojan | `honk-box` | 10/10 | **1029.8 ms** | **1406.0 ms** (+119.0) | **1687.7 ms** (+126.6) | **1469.4 ms** (+91.9) |
| | `sing-box` | 10/10 | 1024.0 ms | 1287.0 ms | 1561.1 ms | 1377.5 ms |

---

## 3. Full `bench.yml #51788475196` (`9b6deaf92`) vs Diamond Baseline (`36cb9d1b8`)

- **Linux (`AMD EPYC 7763`, `fast`)**: **38/38 E2E**, vs `sing-box` **22/22 4s sweep** & **22/22 p50 sweep**, vs `shoes` **18/18 sweep**, vs official `trusttunnel_endpoint v1.3.1` `+138.4% / +200.6%` (5x lower server CPU), vs `concord` **9/9 4s sweep**.
- **Windows (`AMD EPYC 9V45`, `fast`)**: **27/27 E2E**, vs `sing-box 1.15.0-beta.6-reF1nd` **22/22 1s sweep & 22/22 4s sweep**, vs `concord` **9/9 4s sweep**; binary `22.96 MiB` (`+1.06 MiB` vs Diamond Baseline `21.90 MiB` after adding `clash_api` + `native_api` + `tailscale`).
- **Windows TUN (`MTU 9000`, 12 rotated rounds)**: 1s UL `4388.91 MB/s` (`+33.1% / +38.8%`), Peak Working Set `42.69 MiB` (`-41%` vs `sing-box` `72.40 MiB`, `+0.77 MiB` vs `51706547377`); DL gap narrowed by 7–11 pt vs `51706547377` (`-5.8% / -14.3%` vs Go stack, `-6.3% / -13.0%` vs gVisor).
- **Trailing-metrics audit**: Every trailing metric in `51788475196` (4-vCPU CI TUN DL, Windows 1s `vless-plain` `-22.1%` vs `concord`, Linux 1s `http` `-1.5%`, Linux 1s `hysteria2` `-2.3%`, BoringSSL vs rustls 3–4 ms p50 vs `concord`, Windows 10–12 ms bimodal loopback timer quantization) matches pre-existing documented behavior in [`TRAILING-2026-12-23.md`](TRAILING-2026-12-23.md) and [`BASELINE-2026-12-24-36cb9d1b8.md`](BASELINE-2026-12-24-36cb9d1b8.md) — **zero new regressions from `#234`–`#261`**.
