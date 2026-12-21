## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.14 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `slow`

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
| `ss-aes256` | **598.9 MB/s (547–682)** | 295.2 MB/s (229–328) | +102.9% | **766.0 MB/s (676–787)** | 437.6 MB/s (390–449) | +75.0% ⚠️ | 1.71 (1.28c) / 2.32 (1.74c) | 3.22 (1.37c) / 1.69 (0.72c) | 1.63 / 2.05 ms |
| `ss-chacha20` | **481.9 MB/s (400–532)** | 274.4 MB/s (221–287) | +75.6% | **582.5 MB/s (556–616)** | 384.4 MB/s (376–399) | +51.6% | 2.08 (1.21c) / 2.20 (1.28c) | 3.42 (1.32c) / 2.25 (0.87c) | 1.80 / 3.02 ms |
| `ss-2022` | **661.6 MB/s (358–955)** | 469.7 MB/s (430–496) | +40.8% | **1190.1 MB/s (970–1219)** | 836.9 MB/s (761–896) | +42.2% | 0.88 (1.00c) / 1.42 (1.61c) | 1.47 (1.20c) / 1.12 (0.92c) | 2.12 / 2.02 ms |
| `vless-plain` | **1193.8 MB/s (996–1575)** | 795.0 MB/s (329–1085) | +50.2% | **1979.9 MB/s (1543–2081)** | 1655.2 MB/s (1116–1913) | +19.6% | 0.34 (0.64c) / 0.59 (1.10c) | 0.46 (0.71c) / 0.46 (0.71c) | 1.64 / 2.02 ms |
| `vless-tls-vision` | **516.9 MB/s (453–609)** | 343.0 MB/s (303–388) | +50.7% | **749.1 MB/s (602–757)** | 476.2 MB/s (405–487) | +57.3% ⚠️ | 1.95 (1.37c) / 2.17 (1.53c) | 2.29 (1.05c) / 1.64 (0.75c) | 4.78 / 3.64 ms |
| `trojan-tls` | **544.7 MB/s (509–626)** | 417.6 MB/s (348–424) | +30.4% | **711.4 MB/s (607–793)** | 503.5 MB/s (477–568) | +41.3% | 1.93 (1.37c) / 2.03 (1.44c) | 2.32 (1.18c) / 2.12 (1.08c) | 5.22 / 3.20 ms |
| `hysteria2` | **109.2 MB/s (101–112)** | 116.2 MB/s (111–122) | -6.0% | **94.8 MB/s (70–107)** | 108.4 MB/s (107–110) | -12.6% | 10.16 (0.90c) / 12.74 (1.13c) | 12.23 (1.33c) / 9.60 (1.04c) | 2.02 / 1.97 ms |
| `snell-v6` | **594.0 MB/s (493–607)** | 269.8 MB/s (220–291) | +120.2% | **758.9 MB/s (703–882)** | 530.3 MB/s (423–552) | +43.1% | 1.25 (0.96c) / 1.54 (1.18c) | 3.64 (1.78c) / 1.90 (0.93c) | 2.10 / 2.23 ms |
| `vmess` | **393.0 MB/s (292–459)** | 275.2 MB/s (245–285) | +42.8% | **450.2 MB/s (448–455)** | 620.3 MB/s (567–631) | -27.4% ⚠️ | 2.20 (0.99c) / 2.56 (1.16c) | 2.73 (1.66c) / 2.32 (1.41c) | 2.44 / 1.94 ms |
| `anytls` | **479.7 MB/s (473–521)** | 570.0 MB/s (464–581) | -15.8% | **541.5 MB/s (501–615)** | 947.6 MB/s (901–981) | -42.9% ⚠️ | 1.90 (1.05c) / 2.20 (1.21c) | 1.37 (1.29c) / 1.93 (1.83c) | 1.74 / 1.52 ms |
| `tuic` | **118.6 MB/s (101–127)** | 89.7 MB/s (87–95) | +32.2% | **112.2 MB/s (104–117)** | 108.6 MB/s (107–110) | +3.3% ⚠️ | 8.32 (0.92c) / 12.94 (1.43c) | 17.48 (1.90c) / 12.21 (1.32c) | 1.81 / 1.67 ms |
| `http` | **1151.7 MB/s (1000–1562)** | 1245.5 MB/s (493–2110) | -7.5% | **1938.0 MB/s (1589–2053)** | 2150.5 MB/s (1934–2650) | -9.9% ⚠️ | 0.27 (0.51c) / 0.64 (1.20c) | 0.51 (1.14c) / 0.61 (1.36c) | 1.86 / 1.71 ms |
| `socks` | **1285.1 MB/s (840–2042)** | 1163.9 MB/s (833–2580) | +10.4% | **1916.0 MB/s (1809–1972)** | 2119.8 MB/s (1998–2601) | -9.6% | 0.27 (0.51c) / 0.46 (0.88c) | 0.39 (0.85c) / 0.54 (1.17c) | 2.04 / 1.73 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.63 / 0.88 ms | 1.63 / 2.05 ms | 1.79 / 23.23 ms |
| `ss-chacha20` | 0.70 / 1.11 ms | 1.80 / 3.02 ms | 12.43 / 26.74 ms |
| `ss-2022` | 0.78 / 0.92 ms | 2.12 / 2.02 ms | 12.43 / 25.92 ms |
| `vless-plain` | 0.65 / 0.83 ms | 1.64 / 2.02 ms | 11.99 / 23.80 ms |
| `vless-tls-vision` | 3.84 / 2.41 ms | 4.78 / 3.64 ms | 5.05 / 21.60 ms |
| `trojan-tls` | 4.15 / 2.10 ms | 5.22 / 3.20 ms | 7.39 / 15.98 ms |
| `hysteria2` | 0.50 / 0.53 ms | 2.02 / 1.97 ms | 11.67 / 14.95 ms |
| `snell-v6` | 0.75 / 0.73 ms | 2.10 / 2.23 ms | 12.78 / 2.39 ms |
| `vmess` | 0.93 / 0.77 ms | 2.44 / 1.94 ms | 12.74 / 26.65 ms |
| `anytls` | 0.49 / 0.46 ms | 1.74 / 1.52 ms | 11.89 / 15.90 ms |
| `tuic` | 0.48 / 0.47 ms | 1.81 / 1.67 ms | 12.14 / 1.85 ms |
| `http` | 0.88 / 0.85 ms | 1.86 / 1.71 ms | 12.22 / 25.92 ms |
| `socks` | 1.26 / 1.19 ms | 2.04 / 1.73 ms | 12.02 / 16.03 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **598.9 MB/s (547–682)** | 471.3 MB/s (326–673) | +27.1% | **766.0 MB/s (676–787)** | 745.5 MB/s (698–766) | +2.8% | 1.71 (1.28c) / 2.32 (1.74c) | 2.22 (1.64c) / 2.25 (1.66c) | 1.63 / 1.81 ms |
| `ss-chacha20` | **481.9 MB/s (400–532)** | 359.3 MB/s (255–539) | +34.1% | **582.5 MB/s (556–616)** | 575.2 MB/s (453–610) | +1.3% | 2.08 (1.21c) / 2.20 (1.28c) | 2.39 (1.30c) / 2.47 (1.34c) | 1.80 / 1.79 ms |
| `ss-2022` | **661.6 MB/s (358–955)** | 1029.2 MB/s (646–1049) | -35.7% | **1190.1 MB/s (970–1219)** | 1246.6 MB/s (1154–1353) | -4.5% | 0.88 (1.00c) / 1.42 (1.61c) | 1.00 (1.24c) / 0.98 (1.21c) | 2.12 / 1.67 ms |
| `vless-plain` | **1193.8 MB/s (996–1575)** | 780.6 MB/s (580–1403) | +52.9% | **1979.9 MB/s (1543–2081)** | 2539.9 MB/s (1963–2629) | -22.0% | 0.34 (0.64c) / 0.59 (1.10c) | 0.41 (0.96c) / 0.59 (1.35c) | 1.64 / 1.54 ms |
| `vless-tls-vision` | **516.9 MB/s (453–609)** | 551.8 MB/s (457–770) | -6.3% | **749.1 MB/s (602–757)** | 785.4 MB/s (710–792) | -4.6% | 1.95 (1.37c) / 2.17 (1.53c) | 2.05 (1.58c) / 2.08 (1.60c) | 4.78 / 2.63 ms |
| `trojan-tls` | **544.7 MB/s (509–626)** | 673.1 MB/s (467–714) | -19.1% | **711.4 MB/s (607–793)** | 792.0 MB/s (734–799) | -10.2% | 1.93 (1.37c) / 2.03 (1.44c) | 1.93 (1.49c) / 2.03 (1.56c) | 5.22 / 2.56 ms |
| `hysteria2` | **109.2 MB/s (101–112)** | 87.2 MB/s (68–97) | +25.2% | **94.8 MB/s (70–107)** | 62.1 MB/s (56–65) | +52.5% | 10.16 (0.90c) / 12.74 (1.13c) | 22.80 (1.40c) / 20.70 (1.27c) | 2.02 / 1.59 ms |
| `snell-v6` | **594.0 MB/s (493–607)** | 718.8 MB/s (597–789) | -17.4% | **758.9 MB/s (703–882)** | 1028.3 MB/s (921–1063) | -26.2% | 1.25 (0.96c) / 1.54 (1.18c) | 1.34 (1.36c) / 1.39 (1.41c) | 2.10 / 1.91 ms |
| `vmess` | **393.0 MB/s (292–459)** | N/A | N/A | **450.2 MB/s (448–455)** | N/A | N/A | 2.20 (0.99c) / 2.56 (1.16c) | N/A | 2.44 / N/A ms |
| `anytls` | **479.7 MB/s (473–521)** | N/A | N/A | **541.5 MB/s (501–615)** | N/A | N/A | 1.90 (1.05c) / 2.20 (1.21c) | N/A | 1.74 / N/A ms |
| `tuic` | **118.6 MB/s (101–127)** | N/A | N/A | **112.2 MB/s (104–117)** | N/A | N/A | 8.32 (0.92c) / 12.94 (1.43c) | N/A | 1.81 / N/A ms |
| `http` | **1151.7 MB/s (1000–1562)** | N/A | N/A | **1938.0 MB/s (1589–2053)** | N/A | N/A | 0.27 (0.51c) / 0.64 (1.20c) | N/A | 1.86 / N/A ms |
| `socks` | **1285.1 MB/s (840–2042)** | N/A | N/A | **1916.0 MB/s (1809–1972)** | N/A | N/A | 0.27 (0.51c) / 0.46 (0.88c) | N/A | 2.04 / N/A ms |
