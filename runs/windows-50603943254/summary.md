## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.97 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **299.3 MB/s (280–354)** | 327.7 MB/s (310–368) | -8.7% | **408.5 MB/s (387–442)** | 537.9 MB/s (519–546) | -24.1% | 2.59 (1.06c) / 2.76 (1.13c) | 3.27 (1.74c) / 2.22 (1.18c) | 2.35 / 2.10 ms |
| `ss-chacha20` | **394.1 MB/s (362–406)** | 338.3 MB/s (260–345) | +16.5% | **365.6 MB/s (338–391)** | 505.4 MB/s (482–523) | -27.7% ⚠️ | 3.15 (1.15c) / 3.08 (1.13c) | 3.71 (1.88c) / 2.54 (1.28c) | 2.07 / 2.17 ms |
| `ss-2022` | **584.0 MB/s (523–683)** | 474.6 MB/s (295–742) | +23.1% | **802.5 MB/s (620–856)** | 1045.5 MB/s (921–1144) | -23.2% ⚠️ | 1.29 (0.98c) / 1.49 (1.13c) | 1.59 (1.64c) / 1.25 (1.29c) | 2.16 / 2.13 ms |
| `vless-plain` | **1171.2 MB/s (880–1289)** | 1269.3 MB/s (1164–1502) | -7.7% | **1659.8 MB/s (1343–1685)** | 2308.4 MB/s (2244–2323) | -28.1% | 0.46 (0.73c) / 0.68 (1.08c) | 0.49 (1.12c) / 0.49 (1.12c) | 2.43 / 1.86 ms |
| `vless-tls-vision` | **390.2 MB/s (276–402)** | 323.4 MB/s (293–376) | +20.6% | **431.6 MB/s (395–480)** | 617.2 MB/s (598–643) | -30.1% | 2.34 (1.03c) / 2.66 (1.17c) | 2.76 (1.72c) / 1.81 (1.12c) | 6.22 / 3.77 ms |
| `trojan-tls` | **362.1 MB/s (238–412)** | 359.7 MB/s (308–385) | +0.7% | **464.6 MB/s (253–468)** | 643.3 MB/s (585–654) | -27.8% ⚠️ | 2.47 (0.97c) / 2.47 (0.97c) | 2.56 (1.62c) / 2.10 (1.32c) | 8.73 / 3.64 ms |
| `hysteria2` | **55.5 MB/s (33–88)** | 92.2 MB/s (90–98) | -39.7% | **93.8 MB/s (87–106)** | 87.6 MB/s (85–88) | +7.1% ⚠️ | 9.42 (0.89c) / 14.26 (1.35c) | 21.14 (1.84c) / 14.82 (1.29c) | 11.96 / 2.07 ms |
| `snell-v6` | **553.5 MB/s (492–632)** | 258.5 MB/s (245–301) | +114.1% | **745.0 MB/s (675–817)** | 488.3 MB/s (459–499) | +52.6% | 1.39 (1.04c) / 1.76 (1.31c) | 4.35 (2.09c) / 1.78 (0.86c) | 2.44 / 2.66 ms |
| `vmess` | **328.4 MB/s (292–427)** | 273.4 MB/s (248–322) | +20.1% | **391.1 MB/s (348–444)** | 544.3 MB/s (514–555) | -28.1% | 2.64 (1.04c) / 3.05 (1.20c) | 3.27 (1.76c) / 2.15 (1.15c) | 2.46 / 2.00 ms |
| `anytls` | **399.0 MB/s (311–467)** | 481.1 MB/s (423–508) | -17.1% | **487.7 MB/s (476–525)** | 859.9 MB/s (733–899) | -43.3% | 2.10 (1.03c) / 2.73 (1.35c) | 1.64 (1.37c) / 1.98 (1.65c) | 2.10 / 7.18 ms |
| `tuic` | **107.0 MB/s (99–110)** | 92.9 MB/s (91–94) | +15.2% | **111.3 MB/s (107–112)** | 88.6 MB/s (88–89) | +25.6% | 8.91 (0.98c) / 15.85 (1.75c) | 21.46 (1.90c) / 14.60 (1.29c) | 2.18 / 1.86 ms |
| `http` | **1231.9 MB/s (760–1804)** | 955.3 MB/s (548–2266) | +29.0% | **2567.1 MB/s (2503–2600)** | 2326.3 MB/s (2291–2370) | +10.3% | 0.37 (0.94c) / 0.64 (1.62c) | 0.51 (1.19c) / 0.46 (1.08c) | 2.07 / 2.01 ms |
| `socks` | **1475.5 MB/s (1201–2231)** | 1260.6 MB/s (597–1793) | +17.0% | **2630.6 MB/s (2315–2702)** | 2109.0 MB/s (1718–2406) | +24.7% | 0.41 (1.06c) / 0.64 (1.62c) | 0.61 (1.27c) / 0.44 (0.92c) | 2.01 / 1.86 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.89 / 0.83 ms | 2.35 / 2.10 ms | 12.64 / 16.01 ms |
| `ss-chacha20` | 0.87 / 0.86 ms | 2.07 / 2.17 ms | 12.19 / 26.98 ms |
| `ss-2022` | 0.84 / 0.95 ms | 2.16 / 2.13 ms | 12.19 / 26.80 ms |
| `vless-plain` | 0.91 / 0.79 ms | 2.43 / 1.86 ms | 14.18 / 1.94 ms |
| `vless-tls-vision` | 4.87 / 2.30 ms | 6.22 / 3.77 ms | 16.80 / 28.10 ms |
| `trojan-tls` | 6.71 / 2.31 ms | 8.73 / 3.64 ms | 24.55 / 20.34 ms |
| `hysteria2` | 10.25 / 0.55 ms | 11.96 / 2.07 ms | 13.25 / 22.38 ms |
| `snell-v6` | 0.85 / 0.94 ms | 2.44 / 2.66 ms | 13.42 / 26.92 ms |
| `vmess` | 0.95 / 0.79 ms | 2.46 / 2.00 ms | 12.98 / 17.71 ms |
| `anytls` | 0.62 / 5.98 ms | 2.10 / 7.18 ms | 13.11 / 16.53 ms |
| `tuic` | 0.61 / 0.50 ms | 2.18 / 1.86 ms | 12.80 / 1.99 ms |
| `http` | 0.98 / 1.03 ms | 2.07 / 2.01 ms | 13.03 / 23.18 ms |
| `socks` | 1.27 / 1.28 ms | 2.01 / 1.86 ms | 12.94 / 17.21 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **299.3 MB/s (280–354)** | 698.4 MB/s (555–767) | -57.1% | **408.5 MB/s (387–442)** | 670.1 MB/s (604–705) | -39.0% ⚠️ | 2.59 (1.06c) / 2.76 (1.13c) | 2.59 (1.69c) / 2.44 (1.60c) | 2.35 / 2.06 ms |
| `ss-chacha20` | **394.1 MB/s (362–406)** | 580.2 MB/s (492–648) | -32.1% | **365.6 MB/s (338–391)** | 611.3 MB/s (580–621) | -40.2% ⚠️ | 3.15 (1.15c) / 3.08 (1.13c) | 2.49 (1.50c) / 2.56 (1.54c) | 2.07 / 2.15 ms |
| `ss-2022` | **584.0 MB/s (523–683)** | 714.8 MB/s (562–953) | -18.3% | **802.5 MB/s (620–856)** | 1253.5 MB/s (1134–1287) | -36.0% ⚠️ | 1.29 (0.98c) / 1.49 (1.13c) | 1.10 (1.36c) / 1.32 (1.63c) | 2.16 / 7.71 ms |
| `vless-plain` | **1171.2 MB/s (880–1289)** | 677.8 MB/s (596–917) | +72.8% | **1659.8 MB/s (1343–1685)** | 2186.0 MB/s (1207–2334) | -24.1% | 0.46 (0.73c) / 0.68 (1.08c) | 0.56 (1.07c) / 0.51 (0.97c) | 2.43 / 1.77 ms |
| `vless-tls-vision` | **390.2 MB/s (276–402)** | 608.2 MB/s (451–745) | -35.8% | **431.6 MB/s (395–480)** | 687.1 MB/s (661–717) | -37.2% ⚠️ | 2.34 (1.03c) / 2.66 (1.17c) | 2.49 (1.71c) / 2.08 (1.43c) | 6.22 / 2.81 ms |
| `trojan-tls` | **362.1 MB/s (238–412)** | 658.9 MB/s (465–717) | -45.0% | **464.6 MB/s (253–468)** | 716.8 MB/s (678–738) | -35.2% ⚠️ | 2.47 (0.97c) / 2.47 (0.97c) | 1.98 (1.41c) / 2.64 (1.88c) | 8.73 / 2.62 ms |
| `hysteria2` | **55.5 MB/s (33–88)** | 69.1 MB/s (63–70) | -19.6% | **93.8 MB/s (87–106)** | 51.8 MB/s (48–53) | +81.1% | 9.42 (0.89c) / 14.26 (1.35c) | 28.69 (1.47c) / 24.54 (1.26c) | 11.96 / 2.12 ms |
| `snell-v6` | **553.5 MB/s (492–632)** | 510.5 MB/s (472–676) | +8.4% | **745.0 MB/s (675–817)** | 939.1 MB/s (858–963) | -20.7% ⚠️ | 1.39 (1.04c) / 1.76 (1.31c) | 1.56 (1.43c) / 1.98 (1.81c) | 2.44 / 2.16 ms |
| `vmess` | **328.4 MB/s (292–427)** | N/A | N/A | **391.1 MB/s (348–444)** | N/A | N/A | 2.64 (1.04c) / 3.05 (1.20c) | N/A | 2.46 / N/A ms |
| `anytls` | **399.0 MB/s (311–467)** | N/A | N/A | **487.7 MB/s (476–525)** | N/A | N/A | 2.10 (1.03c) / 2.73 (1.35c) | N/A | 2.10 / N/A ms |
| `tuic` | **107.0 MB/s (99–110)** | N/A | N/A | **111.3 MB/s (107–112)** | N/A | N/A | 8.91 (0.98c) / 15.85 (1.75c) | N/A | 2.18 / N/A ms |
| `http` | **1231.9 MB/s (760–1804)** | N/A | N/A | **2567.1 MB/s (2503–2600)** | N/A | N/A | 0.37 (0.94c) / 0.64 (1.62c) | N/A | 2.07 / N/A ms |
| `socks` | **1475.5 MB/s (1201–2231)** | N/A | N/A | **2630.6 MB/s (2315–2702)** | N/A | N/A | 0.41 (1.06c) / 0.64 (1.62c) | N/A | 2.01 / N/A ms |
