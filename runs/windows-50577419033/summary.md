## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.95 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `slow`

### 1. Functional E2E Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `ss-aes256` | **PASS** | 64 KiB SHA-256 verified |
| `routing-block` | **PASS** | blocked.invalid rejected |
| `ss-chacha20` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `vless-plain` | **PASS** | 64 KiB SHA-256 verified |
| `vless-tls-vision` | **PASS** | 64 KiB SHA-256 verified |
| `trojan-tls` | **PASS** | 64 KiB SHA-256 verified |
| `hysteria2` | **PASS** | 64 KiB SHA-256 verified |
| `snell-v6` | **PASS** | 64 KiB SHA-256 verified |
| `vmess` | **PASS** | 64 KiB SHA-256 verified |
| `anytls` | **PASS** | 64 KiB SHA-256 verified |
| `tuic` | **PASS** | 64 KiB SHA-256 verified |
| `http` | **PASS** | 64 KiB SHA-256 verified |
| `socks` | **PASS** | 64 KiB SHA-256 verified |

### 2. Windows Client Speed Comparison (`honk.exe` vs `sing-box.exe` client, `shared sing-box backend`)

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **482.6 MB/s (401–556)** | 232.9 MB/s (208–256) | +107.2% | **612.6 MB/s (542–664)** | 363.6 MB/s (351–375) | +68.5% ⚠️ | 2.49 (1.52c) / 2.42 (1.47c) | 3.44 (1.25c) / 2.27 (0.82c) | 2.03 / 2.35 ms |
| `ss-chacha20` | **449.8 MB/s (343–526)** | 232.5 MB/s (191–266) | +93.5% | **570.5 MB/s (399–583)** | 343.8 MB/s (318–387) | +65.9% ⚠️ | 2.86 (1.43c) / 2.81 (1.41c) | 3.91 (1.35c) / 2.22 (0.77c) | 2.08 / 2.37 ms |
| `ss-2022` | **660.8 MB/s (424–765)** | 456.7 MB/s (310–529) | +44.7% | **1089.7 MB/s (811–1152)** | 780.4 MB/s (758–815) | +39.6% | 0.88 (0.85c) / 1.34 (1.31c) | 1.47 (1.15c) / 1.20 (0.94c) | 1.91 / 2.21 ms |
| `vless-plain` | **1236.8 MB/s (908–1417)** | 458.9 MB/s (401–626) | +169.5% | **2441.1 MB/s (1886–2624)** | 1552.0 MB/s (1192–1879) | +57.3% | 0.27 (0.62c) / 0.68 (1.58c) | 0.59 (0.85c) / 0.56 (0.82c) | 1.71 / 2.14 ms |
| `vless-tls-vision` | **445.0 MB/s (373–557)** | 362.9 MB/s (302–404) | +22.6% | **615.6 MB/s (546–691)** | 444.4 MB/s (410–474) | +38.5% | 1.88 (1.16c) / 2.20 (1.35c) | 2.95 (1.30c) / 2.05 (0.90c) | 5.42 / 3.73 ms |
| `trojan-tls` | **477.6 MB/s (331–506)** | 350.1 MB/s (299–403) | +36.4% | **507.0 MB/s (359–553)** | 443.8 MB/s (407–478) | +14.2% | 2.00 (0.95c) / 2.32 (1.10c) | 3.20 (1.41c) / 1.66 (0.73c) | 7.43 / 3.52 ms |
| `hysteria2` | **68.9 MB/s (64–80)** | 97.2 MB/s (96–105) | -29.1% | **111.9 MB/s (96–119)** | 87.3 MB/s (82–91) | +28.1% | 8.69 (0.95c) / 13.21 (1.44c) | 13.45 (1.17c) / 11.69 (1.02c) | 4.15 / 2.28 ms |
| `snell-v6` | **558.8 MB/s (494–632)** | 201.3 MB/s (192–228) | +177.7% | **840.5 MB/s (733–885)** | 309.8 MB/s (307–334) | +171.3% | 1.22 (0.99c) / 1.47 (1.18c) | 4.71 (1.48c) / 1.76 (0.55c) | 2.27 / 2.81 ms |
| `vmess` | **427.4 MB/s (388–493)** | 240.1 MB/s (214–253) | +78.0% | **424.3 MB/s (387–481)** | 352.6 MB/s (343–401) | +20.3% | 2.34 (1.01c) / 3.32 (1.43c) | 3.39 (1.22c) / 2.34 (0.84c) | 2.01 / 2.59 ms |
| `anytls` | **431.3 MB/s (368–497)** | 472.8 MB/s (341–484) | -8.8% | **502.1 MB/s (329–552)** | 612.4 MB/s (525–671) | -18.0% | 2.22 (1.01c) / 2.59 (1.18c) | 1.71 (1.03c) / 1.93 (1.16c) | 2.12 / 1.95 ms |
| `tuic` | **85.5 MB/s (60–111)** | 99.5 MB/s (94–103) | -14.1% | **83.9 MB/s (56–106)** | 88.0 MB/s (87–89) | -4.7% | 10.72 (0.86c) / 13.82 (1.11c) | 15.31 (1.35c) / 11.87 (1.04c) | 1.75 / 2.25 ms |
| `http` | **1077.7 MB/s (764–1344)** | 457.1 MB/s (401–601) | +135.7% | **1616.5 MB/s (1488–1740)** | 1716.0 MB/s (1302–1800) | -5.8% | 0.39 (0.63c) / 0.71 (1.13c) | 0.44 (0.69c) / 0.59 (0.91c) | 2.07 / 2.12 ms |
| `socks` | **1224.5 MB/s (1007–1302)** | 1018.5 MB/s (339–1520) | +20.2% | **1752.8 MB/s (1686–1784)** | 1721.2 MB/s (1576–1794) | +1.8% | 0.32 (0.55c) / 0.59 (1.02c) | 0.51 (0.88c) / 0.59 (1.00c) | 2.23 / 2.09 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.79 / 0.96 ms | 2.03 / 2.35 ms | 12.25 / 22.06 ms |
| `ss-chacha20` | 0.81 / 0.97 ms | 2.08 / 2.37 ms | 12.23 / 24.69 ms |
| `ss-2022` | 0.74 / 0.97 ms | 1.91 / 2.21 ms | 12.22 / 13.16 ms |
| `vless-plain` | 0.66 / 0.92 ms | 1.71 / 2.14 ms | 11.81 / 22.60 ms |
| `vless-tls-vision` | 4.22 / 2.43 ms | 5.42 / 3.73 ms | 16.48 / 28.41 ms |
| `trojan-tls` | 6.17 / 2.28 ms | 7.43 / 3.52 ms | 8.21 / 18.72 ms |
| `hysteria2` | 0.92 / 0.64 ms | 4.15 / 2.28 ms | 12.79 / 17.02 ms |
| `snell-v6` | 0.80 / 0.96 ms | 2.27 / 2.81 ms | 12.78 / 15.81 ms |
| `vmess` | 0.79 / 0.96 ms | 2.01 / 2.59 ms | 12.27 / 23.81 ms |
| `anytls` | 0.58 / 0.62 ms | 2.12 / 1.95 ms | 12.33 / 15.09 ms |
| `tuic` | 0.48 / 0.64 ms | 1.75 / 2.25 ms | 12.36 / 23.00 ms |
| `http` | 1.01 / 1.08 ms | 2.07 / 2.12 ms | 12.24 / 25.14 ms |
| `socks` | 1.49 / 1.40 ms | 2.23 / 2.09 ms | 12.91 / 17.39 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **482.6 MB/s (401–556)** | 343.0 MB/s (212–516) | +40.7% | **612.6 MB/s (542–664)** | 434.5 MB/s (417–451) | +41.0% | 2.49 (1.52c) / 2.42 (1.47c) | 2.71 (1.18c) / 2.95 (1.29c) | 2.03 / 13.61 ms |
| `ss-chacha20` | **449.8 MB/s (343–526)** | 435.5 MB/s (368–585) | +3.3% | **570.5 MB/s (399–583)** | 578.2 MB/s (549–624) | -1.3% | 2.86 (1.43c) / 2.81 (1.41c) | 2.69 (1.58c) / 2.81 (1.65c) | 2.08 / 1.76 ms |
| `ss-2022` | **660.8 MB/s (424–765)** | 656.0 MB/s (598–1033) | +0.7% | **1089.7 MB/s (811–1152)** | 1248.0 MB/s (1149–1334) | -12.7% | 0.88 (0.85c) / 1.34 (1.31c) | 1.02 (1.27c) / 1.29 (1.61c) | 1.91 / 1.81 ms |
| `vless-plain` | **1236.8 MB/s (908–1417)** | 623.3 MB/s (475–1361) | +98.4% | **2441.1 MB/s (1886–2624)** | 2169.5 MB/s (1676–2469) | +12.5% | 0.27 (0.62c) / 0.68 (1.58c) | 0.46 (0.96c) / 0.64 (1.31c) | 1.71 / 1.72 ms |
| `vless-tls-vision` | **445.0 MB/s (373–557)** | 514.3 MB/s (413–583) | -13.5% | **615.6 MB/s (546–691)** | 686.2 MB/s (623–716) | -10.3% | 1.88 (1.16c) / 2.20 (1.35c) | 2.15 (1.46c) / 2.17 (1.48c) | 5.42 / 2.98 ms |
| `trojan-tls` | **477.6 MB/s (331–506)** | 560.2 MB/s (406–586) | -14.8% | **507.0 MB/s (359–553)** | 667.6 MB/s (599–683) | -24.1% ⚠️ | 2.00 (0.95c) / 2.32 (1.10c) | 2.34 (1.54c) / 2.12 (1.39c) | 7.43 / 2.57 ms |
| `hysteria2` | **68.9 MB/s (64–80)** | 68.2 MB/s (65–73) | +1.0% | **111.9 MB/s (96–119)** | 51.2 MB/s (50–52) | +118.5% | 8.69 (0.95c) / 13.21 (1.44c) | 28.81 (1.48c) / 25.88 (1.33c) | 4.15 / 1.73 ms |
| `snell-v6` | **558.8 MB/s (494–632)** | 589.9 MB/s (337–671) | -5.3% | **840.5 MB/s (733–885)** | 917.1 MB/s (806–971) | -8.3% ⚠️ | 1.22 (0.99c) / 1.47 (1.18c) | 1.85 (1.68c) / 1.44 (1.31c) | 2.27 / 2.03 ms |
| `vmess` | **427.4 MB/s (388–493)** | N/A | N/A | **424.3 MB/s (387–481)** | N/A | N/A | 2.34 (1.01c) / 3.32 (1.43c) | N/A | 2.01 / N/A ms |
| `anytls` | **431.3 MB/s (368–497)** | N/A | N/A | **502.1 MB/s (329–552)** | N/A | N/A | 2.22 (1.01c) / 2.59 (1.18c) | N/A | 2.12 / N/A ms |
| `tuic` | **85.5 MB/s (60–111)** | N/A | N/A | **83.9 MB/s (56–106)** | N/A | N/A | 10.72 (0.86c) / 13.82 (1.11c) | N/A | 1.75 / N/A ms |
| `http` | **1077.7 MB/s (764–1344)** | N/A | N/A | **1616.5 MB/s (1488–1740)** | N/A | N/A | 0.39 (0.63c) / 0.71 (1.13c) | N/A | 2.07 / N/A ms |
| `socks` | **1224.5 MB/s (1007–1302)** | N/A | N/A | **1752.8 MB/s (1686–1784)** | N/A | N/A | 0.32 (0.55c) / 0.59 (1.02c) | N/A | 2.23 / N/A ms |
