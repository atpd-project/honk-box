## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **548.9 MB/s (489–741)** | 308.1 MB/s (253–384) | +78.2% | **665.9 MB/s (606–685)** | 550.3 MB/s (531–564) | +21.0% | 2.49 (1.63c) / 2.37 (1.55c) | 3.44 (1.89c) / 2.08 (1.14c) | 1.72 / 1.93 ms |
| `ss-chacha20` | **526.2 MB/s (476–610)** | 308.6 MB/s (267–338) | +70.5% | **598.3 MB/s (580–627)** | 510.3 MB/s (460–529) | +17.2% | 2.54 (1.53c) / 2.98 (1.80c) | 3.47 (1.75c) / 2.22 (1.12c) | 1.77 / 1.97 ms |
| `ss-2022` | **921.2 MB/s (540–1062)** | 499.9 MB/s (406–698) | +84.3% | **1265.8 MB/s (1121–1322)** | 1073.3 MB/s (980–1209) | +17.9% | 1.05 (1.31c) / 1.49 (1.85c) | 1.42 (1.54c) / 0.98 (1.07c) | 1.76 / 1.86 ms |
| `vless-plain` | **1085.5 MB/s (931–1528)** | 977.0 MB/s (361–1193) | +11.1% | **2229.2 MB/s (1487–2491)** | 2164.2 MB/s (1469–2485) | +3.0% | 0.37 (0.75c) / 0.46 (0.95c) | 0.59 (1.19c) / 0.64 (1.29c) | 1.91 / 2.00 ms |
| `vless-tls-vision` | **436.2 MB/s (385–512)** | 367.1 MB/s (325–385) | +18.8% | **639.8 MB/s (592–645)** | 602.7 MB/s (535–622) | +6.2% | 2.20 (1.37c) / 2.12 (1.33c) | 2.76 (1.62c) / 1.90 (1.12c) | 6.32 / 3.09 ms |
| `trojan-tls` | **583.0 MB/s (503–610)** | 307.5 MB/s (275–400) | +89.6% | **757.2 MB/s (726–774)** | 635.5 MB/s (590–647) | +19.2% | 1.95 (1.47c) / 1.98 (1.49c) | 2.52 (1.57c) / 1.81 (1.13c) | 5.14 / 3.21 ms |
| `hysteria2` | **98.5 MB/s (97–102)** | 90.6 MB/s (87–94) | +8.6% | **106.7 MB/s (91–109)** | 87.3 MB/s (87–88) | +22.3% | 9.35 (0.97c) / 15.77 (1.63c) | 22.02 (1.92c) / 15.11 (1.32c) | 1.96 / 2.00 ms |
| `snell-v6` | **687.7 MB/s (549–758)** | 258.6 MB/s (245–323) | +166.0% | **1073.2 MB/s (998–1110)** | 478.1 MB/s (472–505) | +124.5% | 1.37 (1.45c) / 1.61 (1.71c) | 4.22 (2.03c) / 1.78 (0.86c) | 2.07 / 2.50 ms |
| `vmess` | **526.3 MB/s (295–612)** | 315.6 MB/s (245–356) | +66.7% | **610.5 MB/s (579–619)** | 530.4 MB/s (527–540) | +15.1% | 2.54 (1.52c) / 3.00 (1.80c) | 3.66 (1.95c) / 1.81 (0.96c) | 1.83 / 2.04 ms |
| `anytls` | **557.6 MB/s (420–628)** | 503.9 MB/s (370–512) | +10.6% | **747.3 MB/s (654–763)** | 861.5 MB/s (835–914) | -13.3% | 2.15 (1.56c) / 2.49 (1.81c) | 1.69 (1.47c) / 1.83 (1.60c) | 1.53 / 1.69 ms |
| `tuic` | **103.0 MB/s (98–110)** | 91.2 MB/s (89–96) | +13.0% | **110.0 MB/s (108–113)** | 88.0 MB/s (88–89) | +25.0% | 8.74 (0.96c) / 15.77 (1.74c) | 21.36 (1.88c) / 14.84 (1.31c) | 1.70 / 1.94 ms |
| `http` | **2157.4 MB/s (1562–2359)** | 767.5 MB/s (460–2002) | +181.1% | **2468.6 MB/s (2072–2735)** | 2304.8 MB/s (1883–2447) | +7.1% | 0.29 (0.71c) / 0.64 (1.53c) | 0.41 (0.93c) / 0.54 (1.20c) | 1.72 / 1.89 ms |
| `socks` | **1788.5 MB/s (1308–2340)** | 843.7 MB/s (415–1409) | +112.0% | **2440.1 MB/s (2164–2506)** | 2122.6 MB/s (1838–2456) | +15.0% | 0.37 (0.88c) / 0.49 (1.17c) | 0.59 (1.24c) / 0.34 (0.73c) | 1.71 / 2.05 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.66 / 0.77 ms | 1.72 / 1.93 ms | 11.72 / 20.46 ms |
| `ss-chacha20` | 0.68 / 0.78 ms | 1.77 / 1.97 ms | 11.82 / 25.06 ms |
| `ss-2022` | 0.70 / 0.84 ms | 1.76 / 1.86 ms | 12.02 / 12.75 ms |
| `vless-plain` | 0.75 / 0.85 ms | 1.91 / 2.00 ms | 12.88 / 18.45 ms |
| `vless-tls-vision` | 5.11 / 1.97 ms | 6.32 / 3.09 ms | 17.21 / 25.49 ms |
| `trojan-tls` | 4.13 / 2.08 ms | 5.14 / 3.21 ms | 15.38 / 13.93 ms |
| `hysteria2` | 0.49 / 0.51 ms | 1.96 / 2.00 ms | 12.70 / 24.26 ms |
| `snell-v6` | 0.75 / 0.92 ms | 2.07 / 2.50 ms | 12.23 / 23.07 ms |
| `vmess` | 0.68 / 0.80 ms | 1.83 / 2.04 ms | 11.93 / 22.56 ms |
| `anytls` | 0.41 / 0.52 ms | 1.53 / 1.69 ms | 11.58 / 15.70 ms |
| `tuic` | 0.47 / 0.51 ms | 1.70 / 1.94 ms | 12.29 / 16.31 ms |
| `http` | 0.84 / 0.97 ms | 1.72 / 1.89 ms | 12.33 / 15.47 ms |
| `socks` | 1.14 / 1.40 ms | 1.71 / 2.05 ms | 1.79 / 26.93 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **548.9 MB/s (489–741)** | 494.7 MB/s (404–668) | +11.0% | **665.9 MB/s (606–685)** | 657.9 MB/s (637–684) | +1.2% | 2.49 (1.63c) / 2.37 (1.55c) | 2.37 (1.57c) / 2.20 (1.45c) | 1.72 / 1.78 ms |
| `ss-chacha20` | **526.2 MB/s (476–610)** | 489.2 MB/s (420–545) | +7.6% | **598.3 MB/s (580–627)** | 613.1 MB/s (562–636) | -2.4% | 2.54 (1.53c) / 2.98 (1.80c) | 2.49 (1.49c) / 3.03 (1.82c) | 1.77 / 2.03 ms |
| `ss-2022` | **921.2 MB/s (540–1062)** | 502.8 MB/s (418–736) | +83.2% | **1265.8 MB/s (1121–1322)** | 1112.4 MB/s (1083–1176) | +13.8% | 1.05 (1.31c) / 1.49 (1.85c) | 1.22 (1.37c) / 1.29 (1.45c) | 1.76 / 2.06 ms |
| `vless-plain` | **1085.5 MB/s (931–1528)** | 720.4 MB/s (443–976) | +50.7% | **2229.2 MB/s (1487–2491)** | 1937.5 MB/s (1794–2421) | +15.1% | 0.37 (0.75c) / 0.46 (0.95c) | 0.56 (1.14c) / 0.59 (1.19c) | 1.91 / 1.76 ms |
| `vless-tls-vision` | **436.2 MB/s (385–512)** | 400.0 MB/s (286–697) | +9.1% | **639.8 MB/s (592–645)** | 700.3 MB/s (683–717) | -8.6% | 2.20 (1.37c) / 2.12 (1.33c) | 2.10 (1.47c) / 2.42 (1.69c) | 6.32 / 2.78 ms |
| `trojan-tls` | **583.0 MB/s (503–610)** | 618.2 MB/s (561–668) | -5.7% | **757.2 MB/s (726–774)** | 728.5 MB/s (678–738) | +3.9% | 1.95 (1.47c) / 1.98 (1.49c) | 2.20 (1.56c) / 2.25 (1.59c) | 5.14 / 2.74 ms |
| `hysteria2` | **98.5 MB/s (97–102)** | 67.6 MB/s (65–75) | +45.7% | **106.7 MB/s (91–109)** | 51.5 MB/s (49–53) | +107.2% | 9.35 (0.97c) / 15.77 (1.63c) | 28.88 (1.48c) / 24.78 (1.27c) | 1.96 / 1.79 ms |
| `snell-v6` | **687.7 MB/s (549–758)** | 626.2 MB/s (437–672) | +9.8% | **1073.2 MB/s (998–1110)** | 904.1 MB/s (814–955) | +18.7% | 1.37 (1.45c) / 1.61 (1.71c) | 1.73 (1.55c) / 1.59 (1.42c) | 2.07 / 2.17 ms |
| `vmess` | **526.3 MB/s (295–612)** | N/A | N/A | **610.5 MB/s (579–619)** | N/A | N/A | 2.54 (1.52c) / 3.00 (1.80c) | N/A | 1.83 / N/A ms |
| `anytls` | **557.6 MB/s (420–628)** | N/A | N/A | **747.3 MB/s (654–763)** | N/A | N/A | 2.15 (1.56c) / 2.49 (1.81c) | N/A | 1.53 / N/A ms |
| `tuic` | **103.0 MB/s (98–110)** | N/A | N/A | **110.0 MB/s (108–113)** | N/A | N/A | 8.74 (0.96c) / 15.77 (1.74c) | N/A | 1.70 / N/A ms |
| `http` | **2157.4 MB/s (1562–2359)** | N/A | N/A | **2468.6 MB/s (2072–2735)** | N/A | N/A | 0.29 (0.71c) / 0.64 (1.53c) | N/A | 1.72 / N/A ms |
| `socks` | **1788.5 MB/s (1308–2340)** | N/A | N/A | **2440.1 MB/s (2164–2506)** | N/A | N/A | 0.37 (0.88c) / 0.49 (1.17c) | N/A | 1.71 / N/A ms |
