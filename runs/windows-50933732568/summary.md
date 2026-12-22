## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.22 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **385.2 MB/s (298–463)** | 310.1 MB/s (281–409) | +24.2% | **824.7 MB/s (782–869)** | 564.1 MB/s (538–573) | +46.2% | 1.10 (0.91c) / 2.15 (1.78c) | 2.98 (1.66c) / 2.15 (1.20c) | 1.77 / 1.95 ms |
| `ss-chacha20` | **446.3 MB/s (405–506)** | 298.4 MB/s (232–352) | +49.6% | **715.7 MB/s (698–720)** | 507.5 MB/s (489–529) | +41.0% | 1.34 (0.96c) / 2.05 (1.46c) | 3.61 (1.83c) / 2.08 (1.05c) | 1.76 / 1.92 ms |
| `ss-2022` | **854.5 MB/s (755–1003)** | 571.6 MB/s (512–771) | +49.5% | **1257.2 MB/s (1160–1325)** | 1063.7 MB/s (1028–1150) | +18.2% | 0.71 (0.88c) / 1.32 (1.64c) | 1.44 (1.55c) / 1.34 (1.44c) | 1.89 / 1.89 ms |
| `vless-plain` | **1301.0 MB/s (885–1675)** | 1172.8 MB/s (826–1757) | +10.9% | **2493.1 MB/s (2119–2560)** | 2403.7 MB/s (1837–2449) | +3.7% | 0.41 (0.99c) / 0.68 (1.63c) | 0.59 (1.33c) / 0.66 (1.49c) | 1.68 / 1.93 ms |
| `vless-tls-vision` | **383.3 MB/s (331–492)** | 301.3 MB/s (264–389) | +27.2% | **714.5 MB/s (660–752)** | 611.8 MB/s (579–632) | +16.8% ⚠️ | 1.39 (0.99c) / 1.49 (1.06c) | 2.73 (1.67c) / 2.20 (1.34c) | 5.08 / 3.19 ms |
| `trojan-tls` | **504.9 MB/s (428–667)** | 374.6 MB/s (292–390) | +34.8% | **838.5 MB/s (794–905)** | 618.1 MB/s (606–639) | +35.6% | 1.12 (0.95c) / 1.73 (1.47c) | 2.95 (1.83c) / 2.03 (1.26c) | 6.33 / 3.12 ms |
| `hysteria2` | **118.9 MB/s (112–128)** | 92.1 MB/s (89–93) | +29.2% | **112.9 MB/s (110–122)** | 86.7 MB/s (86–89) | +30.2% | 8.40 (0.96c) / 14.99 (1.72c) | 22.39 (1.95c) / 15.26 (1.33c) | 1.82 / 2.02 ms |
| `snell-v6` | **768.3 MB/s (682–877)** | 267.6 MB/s (230–321) | +187.1% | **975.9 MB/s (954–994)** | 486.2 MB/s (482–495) | +100.7% | 0.93 (0.90c) / 1.49 (1.45c) | 4.13 (2.01c) / 1.81 (0.88c) | 2.10 / 2.68 ms |
| `vmess` | **559.5 MB/s (394–615)** | 311.6 MB/s (282–338) | +79.5% | **840.3 MB/s (793–870)** | 530.1 MB/s (505–539) | +58.5% | 1.15 (0.96c) / 1.98 (1.66c) | 3.39 (1.79c) / 2.08 (1.09c) | 1.81 / 2.12 ms |
| `anytls` | **320.1 MB/s (280–427)** | 495.2 MB/s (447–508) | -35.4% | **744.1 MB/s (683–949)** | 884.8 MB/s (802–909) | -15.9% ⚠️ | 1.17 (0.91c) / 1.90 (1.48c) | 1.76 (1.52c) / 1.98 (1.71c) | 1.56 / 1.68 ms |
| `tuic` | **104.6 MB/s (99–107)** | 93.4 MB/s (88–95) | +11.9% | **108.2 MB/s (107–110)** | 87.2 MB/s (87–88) | +24.0% | 8.77 (0.95c) / 16.04 (1.74c) | 21.53 (1.88c) / 15.31 (1.34c) | 1.72 / 1.89 ms |
| `http` | **1111.6 MB/s (942–2219)** | 1553.4 MB/s (1091–2037) | -28.4% | **2585.2 MB/s (2287–2622)** | 2168.3 MB/s (1700–2410) | +19.2% | 0.37 (0.93c) / 0.61 (1.54c) | 0.49 (1.03c) / 0.51 (1.08c) | 1.79 / 1.82 ms |
| `socks` | **1335.9 MB/s (979–1445)** | 1069.8 MB/s (409–1277) | +24.9% | **2630.6 MB/s (2149–2679)** | 2398.6 MB/s (2097–2515) | +9.7% | 0.34 (0.85c) / 0.83 (2.07c) | 0.44 (1.03c) / 0.64 (1.48c) | 1.75 / 1.90 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.69 / 0.79 ms | 1.77 / 1.95 ms | 11.91 / 13.70 ms |
| `ss-chacha20` | 0.69 / 0.77 ms | 1.76 / 1.92 ms | 11.83 / 2.08 ms |
| `ss-2022` | 0.76 / 0.85 ms | 1.89 / 1.89 ms | 12.13 / 25.02 ms |
| `vless-plain` | 0.66 / 0.82 ms | 1.68 / 1.93 ms | 1.86 / 15.78 ms |
| `vless-tls-vision` | 4.01 / 2.01 ms | 5.08 / 3.19 ms | 15.38 / 22.72 ms |
| `trojan-tls` | 5.09 / 1.98 ms | 6.33 / 3.12 ms | 17.33 / 3.58 ms |
| `hysteria2` | 0.46 / 0.53 ms | 1.82 / 2.02 ms | 12.40 / 21.86 ms |
| `snell-v6` | 0.77 / 0.91 ms | 2.10 / 2.68 ms | 12.80 / 13.52 ms |
| `vmess` | 0.68 / 0.83 ms | 1.81 / 2.12 ms | 12.29 / 15.34 ms |
| `anytls` | 0.43 / 0.50 ms | 1.56 / 1.68 ms | 11.93 / 20.16 ms |
| `tuic` | 0.47 / 0.50 ms | 1.72 / 1.89 ms | 12.19 / 22.23 ms |
| `http` | 0.87 / 0.90 ms | 1.79 / 1.82 ms | 12.24 / 2.02 ms |
| `socks` | 1.13 / 1.28 ms | 1.75 / 1.90 ms | 12.24 / 15.38 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **385.2 MB/s (298–463)** | 626.5 MB/s (410–736) | -38.5% | **824.7 MB/s (782–869)** | 674.0 MB/s (639–680) | +22.4% | 1.10 (0.91c) / 2.15 (1.78c) | 2.42 (1.60c) / 2.59 (1.71c) | 1.77 / 1.94 ms |
| `ss-chacha20` | **446.3 MB/s (405–506)** | 503.4 MB/s (431–711) | -11.3% | **715.7 MB/s (698–720)** | 605.7 MB/s (565–617) | +18.2% ⚠️ | 1.34 (0.96c) / 2.05 (1.46c) | 2.54 (1.51c) / 2.90 (1.73c) | 1.76 / 1.78 ms |
| `ss-2022` | **854.5 MB/s (755–1003)** | 804.6 MB/s (475–983) | +6.2% | **1257.2 MB/s (1160–1325)** | 1273.4 MB/s (1157–1334) | -1.3% | 0.71 (0.88c) / 1.32 (1.64c) | 1.25 (1.57c) / 1.27 (1.60c) | 1.89 / 1.81 ms |
| `vless-plain` | **1301.0 MB/s (885–1675)** | 826.5 MB/s (589–989) | +57.4% | **2493.1 MB/s (2119–2560)** | 1653.3 MB/s (1551–2188) | +50.8% | 0.41 (0.99c) / 0.68 (1.63c) | 0.59 (1.04c) / 0.54 (0.95c) | 1.68 / 1.71 ms |
| `vless-tls-vision` | **383.3 MB/s (331–492)** | 385.1 MB/s (308–711) | -0.5% | **714.5 MB/s (660–752)** | 695.6 MB/s (670–709) | +2.7% ⚠️ | 1.39 (0.99c) / 1.49 (1.06c) | 1.93 (1.34c) / 2.69 (1.86c) | 5.08 / 2.90 ms |
| `trojan-tls` | **504.9 MB/s (428–667)** | 471.7 MB/s (309–552) | +7.1% | **838.5 MB/s (794–905)** | 662.5 MB/s (594–724) | +26.6% | 1.12 (0.95c) / 1.73 (1.47c) | 2.00 (1.33c) / 2.32 (1.54c) | 6.33 / 3.52 ms |
| `hysteria2` | **118.9 MB/s (112–128)** | 65.3 MB/s (58–69) | +82.0% | **112.9 MB/s (110–122)** | 52.2 MB/s (49–53) | +116.3% | 8.40 (0.96c) / 14.99 (1.72c) | 29.96 (1.54c) / 24.54 (1.26c) | 1.82 / 1.90 ms |
| `snell-v6` | **768.3 MB/s (682–877)** | 625.7 MB/s (394–672) | +22.8% | **975.9 MB/s (954–994)** | 946.5 MB/s (861–976) | +3.1% ⚠️ | 0.93 (0.90c) / 1.49 (1.45c) | 1.64 (1.53c) / 2.00 (1.87c) | 2.10 / 2.13 ms |
| `vmess` | **559.5 MB/s (394–615)** | N/A | N/A | **840.3 MB/s (793–870)** | N/A | N/A | 1.15 (0.96c) / 1.98 (1.66c) | N/A | 1.81 / N/A ms |
| `anytls` | **320.1 MB/s (280–427)** | N/A | N/A | **744.1 MB/s (683–949)** | N/A | N/A | 1.17 (0.91c) / 1.90 (1.48c) | N/A | 1.56 / N/A ms |
| `tuic` | **104.6 MB/s (99–107)** | N/A | N/A | **108.2 MB/s (107–110)** | N/A | N/A | 8.77 (0.95c) / 16.04 (1.74c) | N/A | 1.72 / N/A ms |
| `http` | **1111.6 MB/s (942–2219)** | N/A | N/A | **2585.2 MB/s (2287–2622)** | N/A | N/A | 0.37 (0.93c) / 0.61 (1.54c) | N/A | 1.79 / N/A ms |
| `socks` | **1335.9 MB/s (979–1445)** | N/A | N/A | **2630.6 MB/s (2149–2679)** | N/A | N/A | 0.34 (0.85c) / 0.83 (2.07c) | N/A | 1.75 / N/A ms |
