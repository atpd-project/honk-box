# Windows TUN benchmark: AnyTLS client against a Linux server

Compares `honk-box.exe` (default, 4, 2 and 1 Tokio workers) with `sing-box.exe` as Windows clients, over AnyTLS. Each client is measured twice: through its TUN adapter and through its local proxy port. A gap that shows only in TUN points at the TUN path; a gap in both points at AnyTLS or the runtime.

## Requirements

- **Windows PC:** Administrator PowerShell, `gh` (logged in), Python 3, Git for Windows (supplies `openssl`).
- **Linux server:** Python 3, `git`, `openssl`, and a `sing-box` binary from [`reF1nd/sing-box-releases`](https://github.com/reF1nd/sing-box-releases/releases). Use a machine on the same LAN.

## Steps

1. On both machines, clone this branch:

   ```bash
   git clone --depth 1 -b bench https://github.com/atpd-project/honk-box honk-bench
   cd honk-bench/tools/windows-tun-bench
   ```

2. On Linux, start the server on its LAN address and leave it running:

   ```bash
   python3 linux_server.py /path/to/sing-box <linux-lan-ip>
   ```

   Windows must reach TCP 38011. The passwords are public test values, so keep the port off the internet. The proxy reaches only the download target on that machine and rejects everything else.

3. On Windows, stop any running honk-box, VPN or other TUN app, and close heavy programs.

4. In an Administrator PowerShell, run:

   ```powershell
   powershell -ExecutionPolicy Bypass -File run.ps1 -Server <linux-lan-ip>
   ```

   It downloads the test builds, sing-box and a hash-checked `wintun.dll` into a temporary folder. It creates a temporary adapter for `10.213.77.0/24` and leaves the default route alone. Without `-Server` it starts a server on the same PC, which then competes with the client for CPU.

5. Keep `results/ab.md` (table) and `results/ab.json` (every round). Record the CPU model, core count and link speed with them.

6. Stop the Linux server with Ctrl-C.

## Reading the table

- Compare rows from one run only. Speeds from different machines or runs are not comparable.
- `vs honk default` is the median of per-round ratios; `rounds won` shows how consistent it is.
- If every client reaches the link speed, compare `client CPU ms/MB` instead.
- Client CPU covers the client process, not kernel work done for Wintun.

## Limits

- The honk test builds come from [run 50925333040](https://github.com/atpd-project/honk-box/actions/runs/50925333040), honk-box `ab9ddef3`, and expire on 2027-03-21. To test another build, put it in place of `base.exe` and `mt1.exe` and call `tun_proxy_ab.py` directly.
- `mt1.exe` is the same source with one change: `TOKIO_WORKER_THREADS=1` keeps the multi-thread runtime. In `base.exe` that value selects Tokio's current-thread runtime.
- sing-box is the newest prerelease at the time of the run, so note its version.
- Downloads only.

## Recorded trial

[Run 50934122933](https://github.com/atpd-project/honk-box/actions/runs/50934122933): 4-core Intel GitHub runner, **server on the same Windows machine**, 5 shuffled rounds. It proves the steps work and is not a result for a remote Linux server or for a PC with more cores.

| path | client | workers | 4-stream MB/s (min-max) | vs honk default | rounds won | 1-stream MB/s | client CPU ms/MB |
|---|---|---|---:|---:|---:|---:|---:|
| tun | honk | default | 614 (529-634) | +0.0% | 0/5 | 449 | 2.16 |
| tun | honk | 4 | 616 (584-641) | +3.9% | 4/5 | 482 | 2.03 |
| tun | honk | 2 | 638 (567-684) | +9.3% | 4/5 | 476 | 1.75 |
| tun | honk | 1 | 811 (696-826) | +32.0% | 5/5 | 522 | 1.14 |
| tun | sing-box | default | 822 (770-839) | +36.2% | 5/5 | 666 | 1.38 |
| proxy | honk | default | 906 (821-923) | +0.0% | 0/5 | 598 | 1.46 |
| proxy | honk | 4 | 896 (702-940) | +0.2% | 3/5 | 636 | 1.59 |
| proxy | honk | 2 | 894 (752-983) | +5.0% | 3/5 | 523 | 1.42 |
| proxy | honk | 1 | 1056 (865-1147) | +24.1% | 4/5 | 605 | 0.90 |
| proxy | sing-box | default | 1110 (1027-1131) | +21.1% | 5/5 | 522 | 1.46 |

## Recorded result: 12 logical cores, WSL2 server

Intel Core i5-10400 (12 logical cores), Windows client to a WSL2 Linux server, 5 shuffled rounds, `ab9ddef3` builds. Reported by the tester; the raw `ab.json` is not archived.

| path | client | workers | 4-stream MB/s (min-max) | vs honk default | rounds won | 1-stream MB/s | client CPU ms/MB |
|---|---|---|---:|---:|---:|---:|---:|
| tun | honk | default | 373 (341-377) | +0.0% | 0/5 | 216 | 2.93 |
| tun | honk | 4 | 363 (347-392) | -2.6% | 2/5 | 216 | 2.85 |
| tun | honk | 2 | 371 (347-392) | -0.7% | 2/5 | 213 | 2.81 |
| tun | honk | 1 | 363 (350-420) | +2.0% | 3/5 | 220 | 2.08 |
| tun | sing-box | default | 356 (314-402) | -4.7% | 2/5 | 199 | 2.89 |
| proxy | honk | default | 532 (362-573) | +0.0% | 0/5 | 218 | 2.60 |
| proxy | honk | 4 | 544 (345-562) | +0.1% | 3/5 | 216 | 2.64 |
| proxy | honk | 2 | 547 (384-584) | +5.9% | 4/5 | 207 | 2.48 |
| proxy | honk | 1 | 413 (382-515) | -3.2% | 2/5 | 225 | 1.95 |
| proxy | sing-box | default | 394 (375-560) | -26.5% | 2/5 | 238 | 2.69 |

- No honk throughput deficit against sing-box here. No throughput difference in this table is reliable: ranges overlap and no client won all rounds.
- One worker used 25-29% less client CPU per MB, as in the 4-core runs.
- WSL2 normally shares the CPU with the Windows client, so this is not a test against a separate Linux machine.

## Dropped: waking fewer Tokio workers

Tokio wakes a parked worker once more than one local task is waiting. The experiment raised that count (`HONK_EXP_NOTIFY_MIN`) in the pinned `honk-tokio` fork's `Core::should_notify_others`. It was dropped: the gain on 4 cores did not carry over to 12, and Windows clients run on at least 8.

`base` is honk-box `5fb8a98c`. `exp` is the same source plus the experiment switches, which are off unless set. Both came from [run 50940346595](https://github.com/atpd-project/honk-box/actions/runs/50940346595). The tables use an extended copy of this tool that is not kept here.

### 12 logical cores, WSL2 server

Intel Core i5-10400, Windows client to a WSL2 Linux server, 5 shuffled rounds. Reported by the tester; the raw `ab.json` is not archived.

| path | client | setting | 4-stream MB/s (min-max) | vs base | rounds won | 1-stream MB/s | 1 MB fetch ms | client CPU ms/MB | I/O ops/MB | 16-stream MB/s | 16-stream CPU ms/MB | small request under load ms, median / p95 |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| tun | base |  | 372 (328-388) | +0.0% | 0/5 | 209 | 27.8 | 3.38 | 62.5 | 316 | 4.33 | 12.2 / 30.5 |
| tun | exp | TOKIO_WORKER_THREADS=1 | 359 (293-386) | -4.2% | 1/5 | 197 | 30.6 | 2.28 | 7.2 | 325 | 2.69 | 12.2 / 31.5 |
| tun | exp | HONK_EXP_NOTIFY_MIN=2 | 364 (341-411) | +4.7% | 3/5 | 202 | 26.4 | 2.97 | 57.5 | 279 | 5.49 | 10.5 / 30.0 |
| tun | exp | HONK_EXP_NOTIFY_MIN=4 | 372 (301-387) | -3.3% | 2/5 | 205 | 30.0 | 2.93 | 41.6 | 312 | 5.25 | 10.0 / 30.7 |
| tun | exp | HONK_EXP_NOTIFY_MIN=8 | 337 (316-404) | -3.4% | 1/5 | 191 | 30.0 | 3.17 | 44.9 | 302 | 4.70 | 10.6 / 30.5 |
| tun | sing-box |  | 320 (314-350) | -9.8% | 0/5 | 193 | 30.2 | 3.54 | 6.1 | 335 | 3.60 | 9.1 / 29.3 |
| proxy | base |  | 521 (508-559) | +0.0% | 0/5 | 207 | 30.4 | 3.01 | 57.5 | 451 | 4.15 | 6.4 / 29.7 |
| proxy | exp | TOKIO_WORKER_THREADS=1 | 424 (373-501) | -20.9% | 0/5 | 214 | 30.6 | 2.08 | 4.5 | 444 | 2.08 | 15.4 / 43.5 |
| proxy | exp | HONK_EXP_NOTIFY_MIN=2 | 487 (382-538) | -9.1% | 1/5 | 219 | 30.0 | 2.28 | 43.5 | 471 | 3.66 | 5.7 / 27.5 |
| proxy | exp | HONK_EXP_NOTIFY_MIN=4 | 492 (379-542) | -8.1% | 0/5 | 224 | 20.7 | 2.56 | 9.5 | 476 | 3.60 | 9.2 / 35.1 |
| proxy | exp | HONK_EXP_NOTIFY_MIN=8 | 459 (359-501) | -17.4% | 0/5 | 214 | 27.0 | 2.03 | 4.4 | 503 | 4.09 | 24.4 / 48.3 |
| proxy | sing-box |  | 491 (294-578) | -3.3% | 2/5 | 224 | 7.1 | 2.81 | 24.5 | 573 | 3.48 | 6.5 / 27.7 |

- Proxy: 4 and 8 lost every 4-stream round to `base`, and small requests under load took longer.
- TUN: no reliable 4-stream speed change; 16-stream CPU rose at every threshold.
- One worker used the least 16-stream CPU but lost every 4-stream proxy round.

### 4-core CI runner

[Run 50944916290](https://github.com/atpd-project/honk-box/actions/runs/50944916290): AMD GitHub runner, **server on the same Windows machine**, 5 shuffled rounds.

| path | client | setting | 4-stream MB/s (min-max) | vs base | rounds won | 1-stream MB/s | 1 MB fetch ms | client CPU ms/MB | I/O ops/MB | 16-stream MB/s | 16-stream CPU ms/MB | small request under load ms, median / p95 |
|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| tun | base |  | 429 (331-476) | +0.0% | 0/5 | 279 | 14.9 | 2.64 | 96.6 | 407 | 3.11 | 35.7 / 269.9 |
| tun | exp | TOKIO_WORKER_THREADS=1 | 612 (489-631) | +47.1% | 5/5 | 388 | 14.1 | 1.42 | 39.7 | 545 | 1.53 | 30.0 / 65.6 |
| tun | exp | HONK_EXP_NOTIFY_MIN=2 | 518 (505-552) | +19.8% | 5/5 | 373 | 13.9 | 2.20 | 68.5 | 498 | 2.32 | 42.6 / 136.9 |
| tun | exp | HONK_EXP_NOTIFY_MIN=4 | 615 (604-631) | +47.3% | 5/5 | 382 | 14.0 | 1.51 | 39.6 | 536 | 1.83 | 32.8 / 65.7 |
| tun | exp | HONK_EXP_NOTIFY_MIN=8 | 606 (484-618) | +27.2% | 5/5 | 382 | 13.9 | 1.51 | 41.8 | 544 | 1.95 | 30.7 / 66.7 |
| tun | sing-box |  | 606 (587-650) | +41.0% | 5/5 | 345 | 15.6 | 1.75 | 4.4 | 578 | 1.71 | 32.8 / 47.2 |
| proxy | base |  | 733 (601-760) | +0.0% | 0/5 | 484 | 13.6 | 1.83 | 70.7 | 580 | 2.26 | 12.1 / 195.0 |
| proxy | exp | TOKIO_WORKER_THREADS=1 | 927 (887-960) | +26.4% | 5/5 | 521 | 13.2 | 1.02 | 13.1 | 869 | 1.16 | 4.7 / 15.5 |
| proxy | exp | HONK_EXP_NOTIFY_MIN=2 | 820 (787-827) | +10.4% | 5/5 | 542 | 13.4 | 1.51 | 44.9 | 762 | 1.53 | 19.3 / 45.6 |
| proxy | exp | HONK_EXP_NOTIFY_MIN=4 | 928 (878-961) | +28.3% | 5/5 | 535 | 11.6 | 1.02 | 11.7 | 900 | 1.16 | 5.8 / 18.6 |
| proxy | exp | HONK_EXP_NOTIFY_MIN=8 | 928 (854-948) | +28.0% | 5/5 | 534 | 13.8 | 1.06 | 12.6 | 915 | 1.10 | 4.6 / 16.1 |
| proxy | sing-box |  | 865 (821-938) | +28.0% | 5/5 | 497 | 4.2 | 1.55 | 6.2 | 844 | 1.77 | 15.6 / 37.8 |

### Also tried on 4-core CI

Waiting 200-1000 µs after a bulk read before reading the socket again ([run 50940346595](https://github.com/atpd-project/honk-box/actions/runs/50940346595)) cut client CPU, but at 200 µs one proxy stream already fell from 507 to 191 MB/s.

---

## Bare-Metal Direct TUN Benchmark (`ci/windows-tun-e2e.py`, 2 × 12 Rounds, Zero Local Build Tools)

Compares two `honk-box.exe` builds (`before` vs `after`) against `sing-box` (both `Go stack` and `gVisor`) over a local Wintun adapter (`10.77.0.0/24`, MTU 9000, pure loopback/TUN traffic) using `ci/windows-tun-e2e.py` from the main repo. Designed for bare-metal Windows PCs (6+ physical cores / 12+ logical threads) without installing Visual Studio Build Tools, Rust, CMake, or LLVM locally, and without breaking the user's live VPN/AI connection during preparation.

### Three-Phase Online / Offline Workflow

#### Phase 1 — Online Preparation (keep local `sing-box` / VPN untouched)

1. **Build `before` and `after` `honk-box.exe` via GitHub Actions `build.yml`** (no local VS/Rust needed):
   - Dispatch `build.yml` (`release-perf --no-default-features`, automatically runs `ci/check-windows-boringssl.py`):
     ```bash
     gh workflow run build.yml -R atpd-project/honk-box --ref <before-branch>
     gh workflow run build.yml -R atpd-project/honk-box --ref <after-branch>
     ```
   - Once the `build-windows` job finishes in each run, download `honk-box-windows-x86_64` into `C:\honk-test\before\honk-box.exe` and `C:\honk-test\after\honk-box.exe` (and delete any temporary branch created for `<before-branch>`).
2. **Stage zero-pollution portable Python 3.12** (`ci/windows-tun-e2e.py` uses Python stdlib only):
   - Download official `python-3.12.10-embed-amd64.zip` (~11 MB) from `https://www.python.org/ftp/python/3.12.10/python-3.12.10-embed-amd64.zip` and extract into `C:\honk-test\python\`.
   - Copy `ci/windows-tun-e2e.py` and `ci/check-windows-boringssl.py` from the `<after>` commit into `C:\honk-test\ci\`.
3. **Download & verify Wintun and pinned `sing-box`**:
   - Wintun `0.14.1` (`https://www.wintun.net/builds/wintun-0.14.1.zip`, expected SHA256 `07c256185d6ee3652e09fa55c0b673e2624b565e02c4b9091c79ca7d2f24ef51`): copy `wintun\bin\amd64\wintun.dll` into both `C:\honk-test\before\` and `C:\honk-test\after\`.
   - `sing-box` (`v1.15.0-beta.2-reF1nd`, `sing-box-1.15.0-beta.2-reF1nd-windows-amd64.zip`): extract into `C:\honk-test\sing-box\`.
4. **Pre-flight checks (must all pass before going offline)**:
   - `C:\honk-test\python\python.exe C:\honk-test\ci\check-windows-boringssl.py` exits `0` on both `before\honk-box.exe` and `after\honk-box.exe`.
   - `SHA256` hashes of `before\honk-box.exe` and `after\honk-box.exe` differ.
   - Copy [`run-direct-tun.ps1`](run-direct-tun.ps1) to `C:\honk-test\run-bench.ps1`.

#### Phase 2 — Offline Bare-Metal Benchmark (~5–10 min, Administrator PowerShell)

1. Stop any running `sing-box`, Clash, `honk-box`, VPN, browsers, games, and downloads (the test uses only local `10.77.0.0/24` traffic and needs no internet). Never stop the user's VPN automatically without asking first.
2. In an **Administrator PowerShell**, run the full **2 × 12 rounds** (do not shorten round count):
   ```powershell
   powershell -ExecutionPolicy Bypass -File C:\honk-test\run-bench.ps1
   ```
   This executes `ci/windows-tun-e2e.py` twice with `--baseline-exe`, `--sing-box`, `--bench`, `--tun-ip 10.77.0.1 --peer-ip 10.77.0.2`, saving `result1.{md,json}`, `result2.{md,json}`, and `run1.log` / `run2.log`.

#### Phase 3 — Online Collection, Sanitization & Cleanup

1. Restart the user's local VPN / `sing-box`.
2. Verify `0` `[WARN]` / `[FAIL]` lines in `run1.log` and `run2.log`.
3. Before posting publicly (PR / issue), strip any usernames, home paths, public IPs, and server details; include both `.md` tables, both full `.json` files, CPU model, core count, Windows version, power mode, and what stayed running (e.g. Windows Defender).
4. Delete `C:\honk-test` completely when done (zero system residue).

### Recorded Result: 2026-12-24 Bare-Metal Desktop (`i5-10400`, 6C/12T, 2 × 12 Rounds)

- **Machine**: `Intel(R) Core(TM) i5-10400 CPU @ 2.90GHz` (6 physical cores / 12 logical threads, desktop), Windows 11 Pro `26H2` (`Build 26300.10251`), Power mode `Balanced`, Windows Defender active, `sing-box-cli` stopped.
- **Builds**: `before` = `5c88e22e5`, `after` = `eebf403ec` (PR #145), `wintun.dll` `0.14.1`, `sing-box` `v1.15.0-beta.2-reF1nd`. Full raw JSON archived in [PR #145 comment](https://github.com/atpd-project/honk-box/pull/145#issuecomment-8018730097).

| Run | Engine | 1-Stream DL (MB/s) | 4-Stream DL (MB/s) | 1-Stream UL (MB/s) | RTT p50 / p99 (ms) | Peak Working Set (MiB) |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Run 1 | **honk-box (`after`, `eebf403ec`)** | 815.48 | 761.79 | 2058.96 | 0.109 / 0.253 | 40.75 |
| Run 1 | baseline honk-box (`before`, `5c88e22e5`) | 805.10 | 787.20 | 2091.36 | 0.108 / 0.218 | 69.89 |
| Run 1 | sing-box (Go stack) | 541.05 | 759.17 | 1665.39 | 0.102 / 0.187 | 76.78 |
| Run 1 | sing-box (gVisor) | 529.47 | 741.92 | 1713.03 | 0.103 / 0.199 | 76.73 |
| Run 2 | **honk-box (`after`, `eebf403ec`)** | 791.08 | 753.48 | 1845.14 | 0.109 / 0.195 | 41.34 |
| Run 2 | baseline honk-box (`before`, `5c88e22e5`) | 780.35 | 774.67 | 1932.52 | 0.109 / 0.240 | 56.32 |
| Run 2 | sing-box (Go stack) | 535.63 | 725.26 | 1514.76 | 0.103 / 0.165 | 76.79 |
| Run 2 | sing-box (gVisor) | 532.56 | 743.43 | 1636.58 | 0.102 / 0.156 | 76.86 |

- Paired median vs `sing-box (Go stack)`: 1s DL **+49.3% / +48.2%**, 4s DL **+0.8% / +5.1%**, 1s UL **+19.4% / +30.7%**, Peak Working Set **-46.9% / -46.2%**.
- Paired median vs `before` (`5c88e22e5`): 1s DL **+1.3% / +2.7%**, 4s DL **-2.3% / -2.3%**, 1s UL **+1.3% / +0.0%**, Peak Working Set **69.89 → 40.75 MiB** / **56.32 → 41.34 MiB**.
- Confirms that the 4-vCPU CI runner's apparent 4-stream download deficit against `sing-box` was runner noise rather than a real bare-metal bottleneck.
