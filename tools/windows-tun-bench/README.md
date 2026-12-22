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
