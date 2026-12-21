## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.14 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **441.8 MB/s (376–528)** | 301.7 MB/s (285–322) | +46.4% | **598.1 MB/s (577–603)** | 552.3 MB/s (508–576) | +8.3% | 2.22 (1.31c) / 2.73 (1.62c) | 3.71 (2.02c) / 2.00 (1.09c) | 1.91 / 2.08 ms |
| `ss-chacha20` | **542.0 MB/s (450–611)** | 334.2 MB/s (295–342) | +62.2% | **613.1 MB/s (582–623)** | 511.5 MB/s (456–524) | +19.9% | 2.56 (1.55c) / 2.98 (1.80c) | 3.69 (1.83c) / 2.32 (1.15c) | 1.77 / 1.99 ms |
| `ss-2022` | **812.1 MB/s (574–1014)** | 414.2 MB/s (294–590) | +96.1% | **1236.9 MB/s (1219–1271)** | 1072.6 MB/s (892–1191) | +15.3% | 1.25 (1.55c) / 1.39 (1.73c) | 1.37 (1.43c) / 1.47 (1.53c) | 1.88 / 1.92 ms |
| `vless-plain` | **1008.9 MB/s (797–1447)** | 1039.3 MB/s (850–1556) | -2.9% | **2200.6 MB/s (2031–2619)** | 2303.8 MB/s (1654–2495) | -4.5% | 0.32 (0.72c) / 0.78 (1.76c) | 0.46 (0.97c) / 0.73 (1.54c) | 1.71 / 1.92 ms |
| `vless-tls-vision` | **570.9 MB/s (358–740)** | 355.2 MB/s (329–375) | +60.7% | **698.4 MB/s (676–727)** | 642.9 MB/s (584–652) | +8.6% | 1.98 (1.38c) / 2.15 (1.50c) | 2.56 (1.60c) / 2.15 (1.34c) | 5.22 / 3.22 ms |
| `trojan-tls` | **545.9 MB/s (463–649)** | 380.1 MB/s (338–412) | +43.6% | **730.9 MB/s (713–777)** | 617.4 MB/s (611–654) | +18.4% | 1.71 (1.27c) / 2.56 (1.91c) | 2.78 (1.74c) / 2.25 (1.41c) | 5.16 / 3.22 ms |
| `hysteria2` | **100.8 MB/s (95–103)** | 92.8 MB/s (90–95) | +8.5% | **111.5 MB/s (109–115)** | 88.5 MB/s (88–89) | +25.9% | 8.72 (0.97c) / 16.48 (1.84c) | 21.46 (1.90c) / 15.09 (1.33c) | 1.80 / 1.95 ms |
| `snell-v6` | **711.7 MB/s (551–829)** | 246.6 MB/s (242–319) | +188.6% | **1083.5 MB/s (966–1085)** | 484.3 MB/s (461–504) | +123.7% | 1.29 (1.36c) / 1.71 (1.79c) | 3.96 (1.91c) / 1.95 (0.94c) | 2.05 / 2.39 ms |
| `vmess` | **441.5 MB/s (388–490)** | 302.5 MB/s (273–320) | +46.0% | **579.6 MB/s (514–596)** | 533.2 MB/s (524–546) | +8.7% | 2.59 (1.47c) / 2.71 (1.54c) | 3.10 (1.65c) / 2.32 (1.24c) | 2.12 / 2.04 ms |
| `anytls` | **539.4 MB/s (464–638)** | 497.9 MB/s (369–504) | +8.4% | **710.2 MB/s (689–775)** | 888.3 MB/s (813–903) | -20.0% | 1.56 (1.13c) / 2.64 (1.91c) | 1.39 (1.22c) / 2.10 (1.84c) | 1.57 / 1.75 ms |
| `tuic` | **104.7 MB/s (100–107)** | 95.5 MB/s (88–97) | +9.6% | **111.3 MB/s (110–113)** | 88.8 MB/s (87–89) | +25.3% | 8.69 (0.97c) / 15.97 (1.77c) | 21.83 (1.93c) / 14.72 (1.30c) | 1.81 / 2.01 ms |
| `http` | **958.1 MB/s (696–1566)** | 1307.6 MB/s (489–1991) | -26.7% | **2368.8 MB/s (1931–2602)** | 2407.2 MB/s (1419–2452) | -1.6% | 0.39 (0.89c) / 0.46 (1.05c) | 0.51 (1.02c) / 0.66 (1.31c) | 1.76 / 1.84 ms |
| `socks` | **1336.8 MB/s (972–1489)** | 1634.0 MB/s (1374–2061) | -18.2% | **2373.6 MB/s (2126–2684)** | 2276.1 MB/s (1887–2413) | +4.3% | 0.32 (0.75c) / 0.78 (1.85c) | 0.46 (1.03c) / 0.54 (1.19c) | 1.71 / 1.90 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.73 / 0.81 ms | 1.91 / 2.08 ms | 12.88 / 25.26 ms |
| `ss-chacha20` | 0.69 / 0.80 ms | 1.77 / 1.99 ms | 2.34 / 23.93 ms |
| `ss-2022` | 0.75 / 0.86 ms | 1.88 / 1.92 ms | 12.26 / 24.22 ms |
| `vless-plain` | 0.67 / 0.80 ms | 1.71 / 1.92 ms | 12.00 / 17.52 ms |
| `vless-tls-vision` | 4.10 / 2.07 ms | 5.22 / 3.22 ms | 15.97 / 27.95 ms |
| `trojan-tls` | 4.12 / 2.02 ms | 5.16 / 3.22 ms | 16.31 / 24.33 ms |
| `hysteria2` | 0.44 / 0.52 ms | 1.80 / 1.95 ms | 12.01 / 17.30 ms |
| `snell-v6` | 0.74 / 0.85 ms | 2.05 / 2.39 ms | 12.05 / 13.22 ms |
| `vmess` | 0.79 / 0.79 ms | 2.12 / 2.04 ms | 2.35 / 18.85 ms |
| `anytls` | 0.42 / 0.52 ms | 1.57 / 1.75 ms | 1.62 / 22.09 ms |
| `tuic` | 0.53 / 0.52 ms | 1.81 / 2.01 ms | 12.58 / 23.76 ms |
| `http` | 0.83 / 0.92 ms | 1.76 / 1.84 ms | 12.72 / 16.94 ms |
| `socks` | 1.13 / 1.30 ms | 1.71 / 1.90 ms | 11.85 / 22.76 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **441.8 MB/s (376–528)** | 564.2 MB/s (465–646) | -21.7% | **598.1 MB/s (577–603)** | 686.3 MB/s (637–698) | -12.8% | 2.22 (1.31c) / 2.73 (1.62c) | 2.76 (1.87c) / 2.22 (1.50c) | 1.91 / 2.02 ms |
| `ss-chacha20` | **542.0 MB/s (450–611)** | 414.6 MB/s (322–665) | +30.7% | **613.1 MB/s (582–623)** | 622.7 MB/s (573–627) | -1.6% | 2.56 (1.55c) / 2.98 (1.80c) | 2.73 (1.67c) / 2.69 (1.64c) | 1.77 / 1.88 ms |
| `ss-2022` | **812.1 MB/s (574–1014)** | 680.8 MB/s (583–1038) | +19.3% | **1236.9 MB/s (1219–1271)** | 1272.5 MB/s (1129–1288) | -2.8% | 1.25 (1.55c) / 1.39 (1.73c) | 1.34 (1.66c) / 1.17 (1.45c) | 1.88 / 1.90 ms |
| `vless-plain` | **1008.9 MB/s (797–1447)** | 712.8 MB/s (530–1460) | +41.5% | **2200.6 MB/s (2031–2619)** | 2157.1 MB/s (1632–2388) | +2.0% | 0.32 (0.72c) / 0.78 (1.76c) | 0.59 (1.22c) / 0.34 (0.71c) | 1.71 / 1.70 ms |
| `vless-tls-vision` | **570.9 MB/s (358–740)** | 416.2 MB/s (270–582) | +37.2% | **698.4 MB/s (676–727)** | 713.7 MB/s (677–729) | -2.1% | 1.98 (1.38c) / 2.15 (1.50c) | 2.39 (1.69c) / 2.34 (1.65c) | 5.22 / 2.85 ms |
| `trojan-tls` | **545.9 MB/s (463–649)** | 441.5 MB/s (393–530) | +23.7% | **730.9 MB/s (713–777)** | 686.1 MB/s (641–737) | +6.5% | 1.71 (1.27c) / 2.56 (1.91c) | 2.25 (1.55c) / 1.83 (1.27c) | 5.16 / 2.77 ms |
| `hysteria2` | **100.8 MB/s (95–103)** | 72.0 MB/s (62–73) | +40.0% | **111.5 MB/s (109–115)** | 53.1 MB/s (51–55) | +109.8% | 8.72 (0.97c) / 16.48 (1.84c) | 27.00 (1.43c) / 24.85 (1.32c) | 1.80 / 1.76 ms |
| `snell-v6` | **711.7 MB/s (551–829)** | 534.3 MB/s (335–639) | +33.2% | **1083.5 MB/s (966–1085)** | 931.5 MB/s (841–959) | +16.3% | 1.29 (1.36c) / 1.71 (1.79c) | 1.64 (1.49c) / 1.64 (1.49c) | 2.05 / 2.01 ms |
| `vmess` | **441.5 MB/s (388–490)** | N/A | N/A | **579.6 MB/s (514–596)** | N/A | N/A | 2.59 (1.47c) / 2.71 (1.54c) | N/A | 2.12 / N/A ms |
| `anytls` | **539.4 MB/s (464–638)** | N/A | N/A | **710.2 MB/s (689–775)** | N/A | N/A | 1.56 (1.13c) / 2.64 (1.91c) | N/A | 1.57 / N/A ms |
| `tuic` | **104.7 MB/s (100–107)** | N/A | N/A | **111.3 MB/s (110–113)** | N/A | N/A | 8.69 (0.97c) / 15.97 (1.77c) | N/A | 1.81 / N/A ms |
| `http` | **958.1 MB/s (696–1566)** | N/A | N/A | **2368.8 MB/s (1931–2602)** | N/A | N/A | 0.39 (0.89c) / 0.46 (1.05c) | N/A | 1.76 / N/A ms |
| `socks` | **1336.8 MB/s (972–1489)** | N/A | N/A | **2373.6 MB/s (2126–2684)** | N/A | N/A | 0.32 (0.75c) / 0.78 (1.85c) | N/A | 1.71 / N/A ms |
