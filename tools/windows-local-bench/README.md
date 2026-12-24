# Windows Local Real-Machine Benchmark Toolkit (`tools/windows-local-bench`)

> **Policy (effective 2026-12-22):** Automatic Windows client benchmarking in GitHub Actions (`bench-server.yml`) is **disabled**. All Windows client throughput/CPU benchmarks run locally on real hardware using this toolkit (while `workflow_dispatch -f platform=windows` remains available only as a manual fallback).

## Why Move Windows Client Benchmarking Off CI?

1. **Same-host 4-vCPU contention on CI:** Running both client and `sing-box` server on the same 4-vCPU Windows runner starves the server on QUIC protocols (`hysteria2`, `tuic`), producing false regressions (`-6%` to `-13%`). On a 12-core real machine with the server decoupled to WSL2 Linux, `honk-box.exe` beats `sing-box.exe` on every row (`hysteria2` `+21.9% / +11.7%`, `tuic` `+26.9% / +24.5%`).
2. **Runner tier variance:** Shared Windows CI runners drift by more than 2×–3× (`sing-box` Wintun 1s DL ranged from `854` to `3251 MB/s` across identical commits).
3. **Accurate server CPU isolation:** Running the `sing-box` server inside WSL2 Linux lets us measure exact server CPU cost (`ms/MB` and busy cores) via `/proc/<pid>/stat`, completely independent of the Windows client process.

## Architecture

```text
Windows host (12+ cores)                      WSL2 Linux
┌──────────────────────────────────┐          ┌──────────────────────────────┐
│ curl.exe --socks5-hostname       │          │ /usr/bin/sing-box server     │
│   127.0.0.1:<free_port>          │  QUIC /  │   (listens on WSL2 eth0 IP)  │
│        │                         │  TCP     │        │                     │
│        ▼                         │ ───────► │        ▼                     │
│ honk-box.exe (-c ... --outbound  │          │ Python HTTP target :18080    │
│   proxy)  OR  sing-box.exe run   │          │   (streams 32 MiB blobs)     │
└──────────────────────────────────┘          └──────────────────────────────┘
```

- **Firewall-proof:** Downloads are driven by Windows built-in `curl.exe` over Windows loopback (`127.0.0.1`), so WSL2 NAT firewall rules never block the SOCKS5 proxy port.
- **Fail-closed bypass guard:** The script verifies `srv CPU > 0 ms/MB` on every row; if a client accidentally bypasses the proxy (e.g. direct routing), the script marks the row `INVALID (direct bypass?)` instead of silently reporting bogus high throughput.
- **Clean lifecycle:** Every child process is terminated and temporary configs are removed automatically on exit.

## Prerequisites

- **Windows 10/11 + WSL2** (no Rust toolchain needed — uses prebuilt binaries)
- **Windows side:**
  - `honk-box.exe` (download from [GitHub Releases](https://github.com/atpd-project/honk-box/releases) or CI artifacts)
  - Optional: `sing-box.exe` control group (e.g. `C:\Users\<user>\AppData\Local\sing-box-windows\sing-box\sing-box.exe`)
  - Built-in `curl.exe` (ships with Windows 10/11)
- **WSL2 Linux side:**
  - `python3`, `openssl`, and `/usr/bin/sing-box`

## Prebuilt Binary Download URLs (Verified 2026-12-22)

AI agents can run `./download_bins.sh` directly, or fetch any individual artifact from the canonical URLs below:

| Binary | Source | Latest / Artifact | URL / Command |
| --- | --- | --- | --- |
| `honk-box.exe` (Windows x86_64, **`wintun.dll` embedded**) | **CI `build.yml` artifact** *(default)* | `honk-box-windows-x86_64` (`release-perf`, 7-day retention) | `gh run download <run_id> -R atpd-project/honk-box -n honk-box-windows-x86_64` *(trigger: `gh workflow run build.yml -R atpd-project/honk-box --ref <branch>`)* |
| `honk-box.exe` *(optional release fallback)* | GitHub Release | `v0.1.0-beta.20` | https://github.com/atpd-project/honk-box/releases/download/v0.1.0-beta.20/honk-box-windows-x86_64.zip |
| `sing-box.exe` (client) | Windows amd64 | `v1.15.0-beta.2-reF1nd` | https://github.com/reF1nd/sing-box-releases/releases/download/v1.15.0-beta.2-reF1nd/sing-box-1.15.0-beta.2-reF1nd-windows-amd64.zip |
| `sing-box` (WSL2 server) | Linux amd64 glibc | `v1.15.0-beta.2-reF1nd` | https://github.com/reF1nd/sing-box-releases/releases/download/v1.15.0-beta.2-reF1nd/sing-box-1.15.0-beta.2-reF1nd-linux-amd64-glibc.tar.gz |
| `concord.exe` (client) | Windows x86_64 | `v0.1.1+3` | https://github.com/concord-net/concord/releases/download/v0.1.1%2B3/concord-v0.1.1.3-x86_64-pc-windows-msvc.exe |

*(Note: `wintun.dll` is already embedded inside `honk-box.exe` — do not download it separately.)*

Dynamic latest-run / latest-tag resolution (preferred for automated agents):

```bash
# Latest successful Windows build.yml run for a branch (default: testing)
gh run list -R atpd-project/honk-box --workflow build.yml --branch testing --status success --limit 1 --json databaseId,headSha,url
gh api repos/reF1nd/sing-box-releases/releases --jq '[.[] | select(.prerelease == true)][0].tag_name'
gh api repos/concord-net/concord/releases --jq '.[0].tag_name'
```

## Quick Start (One Command in WSL2)

```bash
cd /path/to/bench/tools/windows-local-bench

# 1. Fetch honk-box.exe from latest successful CI build.yml on `testing` (or pass HONK_RUN_ID=<id> / HONK_BRANCH=<branch>)
./download_bins.sh ./bins
# Example pinning a specific CI run:
# HONK_RUN_ID=<build_yml_run_id> ./download_bins.sh ./bins

# 2. Minimal QUIC verification (hysteria2 + tuic)
python3 run_bench.py \
  --honk-exe ./bins/honk-box.exe \
  --sing-box-win ./bins/sing-box.exe \
  --sing-box-linux ./bins/sing-box \
  --protocols hysteria2,tuic \
  --bytes-mb 32 --rounds 3 \
  --md-out results/quic.md --json-out results/quic.json

# 3. Full proxy protocol sweep
python3 run_bench.py \
  --honk-exe ./bins/honk-box.exe \
  --sing-box-win ./bins/sing-box.exe \
  --sing-box-linux ./bins/sing-box \
  --md-out results/full.md --json-out results/full.json
```

### Options

| Flag | Default | Description |
| --- | --- | --- |
| `--honk-exe` | *(required)* | Path to Windows `honk-box.exe` (WSL path `/mnt/c/...` or `/tmp/...`) |
| `--sing-box-win` | `""` | Optional Windows `sing-box.exe` control group |
| `--sing-box-linux` | `/usr/bin/sing-box` | Linux `sing-box` server binary inside WSL2 |
| `--protocols` | all supported | Comma-separated subset (`hysteria2,tuic,ss-aes256,ss-chacha20,ss-2022,ss-2022-multi,vless-plain,trojan-tls,vmess,anytls,http,socks`) |
| `--bytes-mb` | `32` | Payload size per stream in MiB |
| `--rounds` | `3` | Measured rounds per `(protocol, engine, streams)` |
| `--streams` | `1,4` | Comma-separated concurrency levels |
| `--wsl-ip` | auto (`hostname -I`) | Explicit WSL2 IPv4 address reachable from Windows |
| `--stage-dir` | `/mnt/c/Temp/honk-local-bench` | Windows staging directory for copied exe + JSON configs |
| `--md-out` | `""` | Optional Markdown report output path |
| `--json-out` | `""` | Optional JSON report output path |

## Reference Result (2026-12-22, 12-Core Windows + WSL2 Server)

Verified with `honk-box.exe` (`v0.1.0-beta.20`) vs `sing-box.exe` (`1.11.5`) against WSL2 Linux `/usr/bin/sing-box`, `32 MiB × 3 rounds`:

| Protocol | Streams | `honk` (Win) | `sing-box` (Win) | Δ | WSL2 `srv CPU` (`honk` / `sb`) |
| :--- | :---: | ---: | ---: | ---: | ---: |
| `hysteria2` | 1s | **110.4 MB/s** | 90.6 MB/s | **+21.9%** | `8.75 (0.95c)` / `8.75 (0.79c)` ms/MB |
| `hysteria2` | 4s | **137.0 MB/s** | 122.6 MB/s | **+11.7%** | `8.52 (1.16c)` / `8.36 (1.03c)` ms/MB |
| `tuic` | 1s | **117.8 MB/s** | 92.8 MB/s | **+26.9%** | `8.75 (1.03c)` / `8.44 (0.77c)` ms/MB |
| `tuic` | 4s | **145.5 MB/s** | 116.9 MB/s | **+24.5%** | `8.36 (1.22c)` / `8.83 (1.02c)` ms/MB |

Both clients incur identical server CPU cost (`~8.4–8.8 ms/MB`), proving the 4-vCPU CI deficit was purely same-host server CPU contention.

## Archiving Results

For Windows TUN (`Wintun`) A/B benchmarks — both AnyTLS client-vs-Linux-server and the zero-build-tools bare-metal direct-TUN (`ci/windows-tun-e2e.py`, 2 × 12 rounds) workflow — see [`../windows-tun-bench/README.md`](../windows-tun-bench/README.md).
To archive a completed report onto `bench`, save `summary.md` and `report.json` under `runs/windows-local-<YYYYMMDD>/` and run:

```bash
python3 tools/generate_index.py
```
