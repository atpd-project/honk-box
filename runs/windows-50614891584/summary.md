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
| `ss-aes256` | **531.5 MB/s (467–560)** | 293.2 MB/s (198–383) | +81.3% | **661.1 MB/s (563–671)** | 557.9 MB/s (531–572) | +18.5% | 2.37 (1.50c) / 2.22 (1.41c) | 3.17 (1.75c) / 2.29 (1.27c) | 1.79 / 2.21 ms |
| `ss-chacha20` | **521.0 MB/s (401–548)** | 273.9 MB/s (248–354) | +90.2% | **595.9 MB/s (536–623)** | 519.6 MB/s (492–530) | +14.7% | 2.27 (1.33c) / 3.25 (1.90c) | 3.64 (1.87c) / 1.93 (0.99c) | 1.78 / 2.02 ms |
| `ss-2022` | **733.5 MB/s (651–1030)** | 384.8 MB/s (344–615) | +90.6% | **1130.1 MB/s (1117–1249)** | 1025.5 MB/s (901–1142) | +10.2% | 1.07 (1.26c) / 1.42 (1.66c) | 1.47 (1.49c) / 1.17 (1.19c) | 1.82 / 2.09 ms |
| `vless-plain` | **1062.5 MB/s (731–2153)** | 922.0 MB/s (510–1492) | +15.2% | **2372.6 MB/s (2236–2523)** | 2353.0 MB/s (1777–2448) | +0.8% | 0.39 (0.93c) / 0.64 (1.51c) | 0.44 (0.97c) / 0.66 (1.46c) | 1.70 / 1.87 ms |
| `vless-tls-vision` | **532.4 MB/s (405–675)** | 345.0 MB/s (338–404) | +54.3% | **677.4 MB/s (660–698)** | 632.2 MB/s (584–641) | +7.1% | 2.00 (1.36c) / 2.10 (1.43c) | 2.78 (1.72c) / 2.10 (1.30c) | 5.23 / 3.16 ms |
| `trojan-tls` | **639.2 MB/s (293–678)** | 361.2 MB/s (295–391) | +76.9% | **756.9 MB/s (703–761)** | 624.1 MB/s (609–649) | +21.3% | 1.83 (1.36c) / 2.32 (1.73c) | 2.88 (1.81c) / 1.93 (1.21c) | 5.40 / 3.11 ms |
| `hysteria2` | **96.9 MB/s (96–100)** | 95.0 MB/s (91–101) | +1.9% | **108.6 MB/s (104–119)** | 89.5 MB/s (89–90) | +21.3% | 8.69 (0.96c) / 14.99 (1.66c) | 21.68 (1.94c) / 14.60 (1.31c) | 1.88 / 1.94 ms |
| `snell-v6` | **685.8 MB/s (465–780)** | 288.6 MB/s (253–323) | +137.6% | **1044.0 MB/s (983–1060)** | 484.8 MB/s (468–509) | +115.4% | 1.12 (1.16c) / 2.10 (2.16c) | 4.54 (2.22c) / 1.81 (0.88c) | 2.06 / 2.41 ms |
| `vmess` | **473.7 MB/s (438–546)** | 301.9 MB/s (266–318) | +56.9% | **603.4 MB/s (568–610)** | 530.1 MB/s (517–544) | +13.8% | 2.66 (1.58c) / 2.88 (1.71c) | 3.20 (1.70c) / 2.39 (1.27c) | 1.77 / 2.10 ms |
| `anytls` | **526.6 MB/s (402–646)** | 426.1 MB/s (401–504) | +23.6% | **738.2 MB/s (679–751)** | 890.0 MB/s (834–908) | -17.1% | 1.88 (1.36c) / 2.61 (1.89c) | 1.59 (1.40c) / 1.98 (1.74c) | 1.56 / 1.77 ms |
| `tuic` | **103.9 MB/s (103–109)** | 92.6 MB/s (91–97) | +12.2% | **107.8 MB/s (107–109)** | 89.8 MB/s (88–90) | +20.0% | 9.01 (0.97c) / 16.82 (1.82c) | 21.44 (1.92c) / 14.31 (1.28c) | 1.74 / 2.08 ms |
| `http` | **1241.2 MB/s (1175–2022)** | 668.5 MB/s (348–1014) | +85.7% | **2218.2 MB/s (2005–2647)** | 1933.7 MB/s (1637–2356) | +14.7% | 0.39 (0.89c) / 0.76 (1.72c) | 0.46 (0.89c) / 0.66 (1.27c) | 1.74 / 2.07 ms |
| `socks` | **938.8 MB/s (692–1507)** | 1029.5 MB/s (777–1768) | -8.8% | **2475.0 MB/s (2258–2616)** | 1960.7 MB/s (1752–2140) | +26.2% | 0.29 (0.71c) / 0.81 (1.94c) | 0.61 (1.20c) / 0.51 (1.01c) | 1.72 / 1.90 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.70 / 0.96 ms | 1.79 / 2.21 ms | 11.78 / 20.98 ms |
| `ss-chacha20` | 0.69 / 0.81 ms | 1.78 / 2.02 ms | 11.92 / 16.28 ms |
| `ss-2022` | 0.71 / 1.01 ms | 1.82 / 2.09 ms | 12.33 / 16.14 ms |
| `vless-plain` | 0.67 / 0.77 ms | 1.70 / 1.87 ms | 1.84 / 2.12 ms |
| `vless-tls-vision` | 4.15 / 1.98 ms | 5.23 / 3.16 ms | 16.06 / 22.09 ms |
| `trojan-tls` | 4.36 / 2.00 ms | 5.40 / 3.11 ms | 15.90 / 14.65 ms |
| `hysteria2` | 0.46 / 0.53 ms | 1.88 / 1.94 ms | 12.42 / 19.26 ms |
| `snell-v6` | 0.73 / 0.87 ms | 2.06 / 2.41 ms | 12.13 / 18.27 ms |
| `vmess` | 0.68 / 0.82 ms | 1.77 / 2.10 ms | 11.62 / 16.38 ms |
| `anytls` | 0.44 / 0.56 ms | 1.56 / 1.77 ms | 11.93 / 25.74 ms |
| `tuic` | 0.46 / 0.57 ms | 1.74 / 2.08 ms | 12.28 / 23.28 ms |
| `http` | 0.83 / 1.07 ms | 1.74 / 2.07 ms | 11.54 / 22.57 ms |
| `socks` | 1.16 / 1.30 ms | 1.72 / 1.90 ms | 11.66 / 24.77 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **531.5 MB/s (467–560)** | 496.9 MB/s (380–659) | +7.0% | **661.1 MB/s (563–671)** | 613.6 MB/s (592–627) | +7.7% | 2.37 (1.50c) / 2.22 (1.41c) | 2.44 (1.49c) / 2.42 (1.48c) | 1.79 / 2.12 ms |
| `ss-chacha20` | **521.0 MB/s (401–548)** | 389.9 MB/s (308–456) | +33.6% | **595.9 MB/s (536–623)** | 575.1 MB/s (552–612) | +3.6% | 2.27 (1.33c) / 3.25 (1.90c) | 2.61 (1.51c) / 2.88 (1.67c) | 1.78 / 1.82 ms |
| `ss-2022` | **733.5 MB/s (651–1030)** | 591.2 MB/s (413–906) | +24.1% | **1130.1 MB/s (1117–1249)** | 1228.0 MB/s (1138–1248) | -8.0% | 1.07 (1.26c) / 1.42 (1.66c) | 1.17 (1.42c) / 1.34 (1.63c) | 1.82 / 1.80 ms |
| `vless-plain` | **1062.5 MB/s (731–2153)** | 795.4 MB/s (532–940) | +33.6% | **2372.6 MB/s (2236–2523)** | 1873.0 MB/s (1671–2225) | +26.7% | 0.39 (0.93c) / 0.64 (1.51c) | 0.51 (0.98c) / 0.56 (1.08c) | 1.70 / 1.69 ms |
| `vless-tls-vision` | **532.4 MB/s (405–675)** | 619.5 MB/s (505–713) | -14.1% | **677.4 MB/s (660–698)** | 715.0 MB/s (671–719) | -5.3% | 2.00 (1.36c) / 2.10 (1.43c) | 2.56 (1.81c) / 2.10 (1.48c) | 5.23 / 2.70 ms |
| `trojan-tls` | **639.2 MB/s (293–678)** | 544.6 MB/s (377–640) | +17.4% | **756.9 MB/s (703–761)** | 717.1 MB/s (671–733) | +5.5% | 1.83 (1.36c) / 2.32 (1.73c) | 2.10 (1.48c) / 2.49 (1.75c) | 5.40 / 2.59 ms |
| `hysteria2` | **96.9 MB/s (96–100)** | 66.8 MB/s (65–74) | +45.1% | **108.6 MB/s (104–119)** | 51.8 MB/s (49–53) | +109.7% | 8.69 (0.96c) / 14.99 (1.66c) | 28.54 (1.47c) / 25.66 (1.32c) | 1.88 / 1.76 ms |
| `snell-v6` | **685.8 MB/s (465–780)** | 462.1 MB/s (381–615) | +48.4% | **1044.0 MB/s (983–1060)** | 921.6 MB/s (891–943) | +13.3% | 1.12 (1.16c) / 2.10 (2.16c) | 1.61 (1.48c) / 1.76 (1.62c) | 2.06 / 2.07 ms |
| `vmess` | **473.7 MB/s (438–546)** | N/A | N/A | **603.4 MB/s (568–610)** | N/A | N/A | 2.66 (1.58c) / 2.88 (1.71c) | N/A | 1.77 / N/A ms |
| `anytls` | **526.6 MB/s (402–646)** | N/A | N/A | **738.2 MB/s (679–751)** | N/A | N/A | 1.88 (1.36c) / 2.61 (1.89c) | N/A | 1.56 / N/A ms |
| `tuic` | **103.9 MB/s (103–109)** | N/A | N/A | **107.8 MB/s (107–109)** | N/A | N/A | 9.01 (0.97c) / 16.82 (1.82c) | N/A | 1.74 / N/A ms |
| `http` | **1241.2 MB/s (1175–2022)** | N/A | N/A | **2218.2 MB/s (2005–2647)** | N/A | N/A | 0.39 (0.89c) / 0.76 (1.72c) | N/A | 1.74 / N/A ms |
| `socks` | **938.8 MB/s (692–1507)** | N/A | N/A | **2475.0 MB/s (2258–2616)** | N/A | N/A | 0.29 (0.71c) / 0.81 (1.94c) | N/A | 1.72 / N/A ms |
