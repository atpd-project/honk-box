## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.22 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **843.6 MB/s (555–903)** | 367.4 MB/s (287–426) | +129.6% | **948.2 MB/s (803–957)** | 791.9 MB/s (681–840) | +19.7% | 1.47 (1.34c) / 1.73 (1.58c) | 2.37 (1.81c) / 1.39 (1.06c) | 1.25 / 1.46 ms |
| `ss-chacha20` | **705.6 MB/s (495–763)** | 353.0 MB/s (320–371) | +99.9% | **851.0 MB/s (736–853)** | 714.0 MB/s (640–727) | +19.2% | 1.90 (1.57c) / 1.98 (1.63c) | 2.56 (1.78c) / 1.39 (0.97c) | 1.27 / 1.51 ms |
| `ss-2022` | **968.0 MB/s (736–1420)** | 413.6 MB/s (320–544) | +134.1% | **1713.5 MB/s (1652–1766)** | 1375.6 MB/s (1320–1599) | +24.6% | 0.71 (1.21c) / 1.02 (1.76c) | 1.02 (1.45c) / 0.95 (1.35c) | 1.25 / 1.56 ms |
| `vless-plain` | **2059.4 MB/s (1178–2323)** | 3079.8 MB/s (1857–3093) | -33.1% | **3308.1 MB/s (2716–3389)** | 3217.9 MB/s (2071–3258) | +2.8% | 0.20 (0.62c) / 0.56 (1.79c) | 0.37 (1.06c) / 0.51 (1.49c) | 1.19 / 1.34 ms |
| `vless-tls-vision` | **639.2 MB/s (574–861)** | 548.7 MB/s (388–559) | +16.5% | **999.6 MB/s (924–1043)** | 825.7 MB/s (814–940) | +21.1% | 1.42 (1.40c) / 1.71 (1.69c) | 1.93 (1.64c) / 1.49 (1.27c) | 3.69 / 2.41 ms |
| `trojan-tls` | **663.6 MB/s (540–732)** | 551.4 MB/s (416–568) | +20.4% | **953.2 MB/s (919–991)** | 852.2 MB/s (712–880) | +11.8% | 1.27 (1.21c) / 1.42 (1.35c) | 2.05 (1.68c) / 1.32 (1.08c) | 4.44 / 2.42 ms |
| `hysteria2` | **143.2 MB/s (105–165)** | 82.4 MB/s (77–92) | +73.8% | **151.6 MB/s (150–157)** | 134.3 MB/s (133–136) | +12.9% | 6.20 (0.94c) / 11.28 (1.72c) | 12.04 (1.62c) / 9.03 (1.22c) | 1.22 / 1.48 ms |
| `snell-v6` | **790.6 MB/s (718–1094)** | 320.8 MB/s (289–468) | +146.4% | **1526.9 MB/s (1471–1543)** | 545.9 MB/s (514–590) | +179.7% ⚠️ | 0.88 (1.34c) / 1.44 (2.19c) | 2.93 (1.61c) / 1.59 (0.87c) | 1.54 / 1.92 ms |
| `vmess` | **485.1 MB/s (333–786)** | 324.1 MB/s (293–455) | +49.7% | **864.9 MB/s (821–892)** | 608.5 MB/s (543–687) | +42.1% ⚠️ | 1.95 (1.68c) / 1.88 (1.61c) | 2.17 (1.32c) / 1.59 (0.97c) | 1.28 / 1.48 ms |
| `anytls` | **590.3 MB/s (560–885)** | 708.4 MB/s (506–740) | -16.7% | **1068.7 MB/s (989–1071)** | 1151.5 MB/s (923–1220) | -7.2% | 1.25 (1.30c) / 1.73 (1.81c) | 1.05 (1.15c) / 1.29 (1.41c) | 1.09 / 1.32 ms |
| `tuic` | **108.1 MB/s (104–113)** | 140.6 MB/s (105–147) | -23.1% | **152.4 MB/s (151–155)** | 138.7 MB/s (135–140) | +9.9% | 6.18 (0.94c) / 11.26 (1.72c) | 10.11 (1.39c) / 8.47 (1.17c) | 1.18 / 1.49 ms |
| `http` | **1603.0 MB/s (1139–3308)** | 1028.8 MB/s (339–3096) | +55.8% | **2401.0 MB/s (2325–3258)** | 2163.5 MB/s (1990–2769) | +11.0% | 0.22 (0.57c) / 0.64 (1.66c) | 0.20 (0.45c) / 0.44 (1.01c) | 1.51 / 1.49 ms |
| `socks` | **1629.1 MB/s (1104–2988)** | 508.7 MB/s (353–1964) | +220.2% | **2726.2 MB/s (2049–3416)** | 2421.2 MB/s (2336–2781) | +12.6% | 0.22 (0.59c) / 0.41 (1.12c) | 0.32 (0.79c) / 0.51 (1.28c) | 1.27 / 1.49 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.48 / 0.59 ms | 1.25 / 1.46 ms | 1.35 / 15.83 ms |
| `ss-chacha20` | 0.48 / 0.66 ms | 1.27 / 1.51 ms | 11.33 / 15.67 ms |
| `ss-2022` | 0.51 / 0.69 ms | 1.25 / 1.56 ms | 1.52 / 25.76 ms |
| `vless-plain` | 0.46 / 0.58 ms | 1.19 / 1.34 ms | 11.51 / 1.42 ms |
| `vless-tls-vision` | 2.97 / 1.55 ms | 3.69 / 2.41 ms | 3.81 / 26.55 ms |
| `trojan-tls` | 3.66 / 1.59 ms | 4.44 / 2.42 ms | 14.06 / 15.98 ms |
| `hysteria2` | 0.30 / 0.40 ms | 1.22 / 1.48 ms | 1.37 / 23.71 ms |
| `snell-v6` | 0.54 / 0.64 ms | 1.54 / 1.92 ms | 11.84 / 13.98 ms |
| `vmess` | 0.48 / 0.57 ms | 1.28 / 1.48 ms | 1.41 / 20.78 ms |
| `anytls` | 0.29 / 0.40 ms | 1.09 / 1.32 ms | 11.56 / 1.51 ms |
| `tuic` | 0.32 / 0.42 ms | 1.18 / 1.49 ms | 1.32 / 26.51 ms |
| `http` | 0.74 / 0.74 ms | 1.51 / 1.49 ms | 11.99 / 14.02 ms |
| `socks` | 0.84 / 1.03 ms | 1.27 / 1.49 ms | 11.77 / 15.85 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **843.6 MB/s (555–903)** | 575.4 MB/s (433–696) | +46.6% | **948.2 MB/s (803–957)** | 673.8 MB/s (613–689) | +40.7% | 1.47 (1.34c) / 1.73 (1.58c) | 1.85 (1.23c) / 1.69 (1.12c) | 1.25 / 13.92 ms |
| `ss-chacha20` | **705.6 MB/s (495–763)** | 491.6 MB/s (338–660) | +43.5% | **851.0 MB/s (736–853)** | 602.2 MB/s (540–617) | +41.3% | 1.90 (1.57c) / 1.98 (1.63c) | 2.15 (1.25c) / 2.20 (1.27c) | 1.27 / 13.37 ms |
| `ss-2022` | **968.0 MB/s (736–1420)** | 1081.9 MB/s (708–1623) | -10.5% | **1713.5 MB/s (1652–1766)** | 1465.1 MB/s (1208–1519) | +17.0% ⚠️ | 0.71 (1.21c) / 1.02 (1.76c) | 0.73 (1.01c) / 0.83 (1.14c) | 1.25 / 1.33 ms |
| `vless-plain` | **2059.4 MB/s (1178–2323)** | 918.5 MB/s (673–2124) | +124.2% | **3308.1 MB/s (2716–3389)** | 1772.8 MB/s (1212–2674) | +86.6% | 0.20 (0.62c) / 0.56 (1.79c) | 0.29 (0.51c) / 0.44 (0.76c) | 1.19 / 1.30 ms |
| `vless-tls-vision` | **639.2 MB/s (574–861)** | 768.4 MB/s (658–909) | -16.8% | **999.6 MB/s (924–1043)** | 826.2 MB/s (671–908) | +21.0% | 1.42 (1.40c) / 1.71 (1.69c) | 1.44 (1.17c) / 1.85 (1.50c) | 3.69 / 2.54 ms |
| `trojan-tls` | **663.6 MB/s (540–732)** | 465.7 MB/s (407–546) | +42.5% | **953.2 MB/s (919–991)** | 864.1 MB/s (609–942) | +10.3% | 1.27 (1.21c) / 1.42 (1.35c) | 1.51 (1.22c) / 1.56 (1.26c) | 4.44 / 2.25 ms |
| `hysteria2` | **143.2 MB/s (105–165)** | 110.9 MB/s (77–121) | +29.1% | **151.6 MB/s (150–157)** | 60.1 MB/s (56–68) | +152.3% | 6.20 (0.94c) / 11.28 (1.72c) | 18.26 (1.11c) / 15.21 (0.93c) | 1.22 / 1.28 ms |
| `snell-v6` | **790.6 MB/s (718–1094)** | 699.7 MB/s (469–719) | +13.0% | **1526.9 MB/s (1471–1543)** | 929.4 MB/s (844–964) | +64.3% ⚠️ | 0.88 (1.34c) / 1.44 (2.19c) | 1.17 (1.08c) / 1.34 (1.24c) | 1.54 / 1.63 ms |
| `vmess` | **485.1 MB/s (333–786)** | N/A | N/A | **864.9 MB/s (821–892)** | N/A | N/A | 1.95 (1.68c) / 1.88 (1.61c) | N/A | 1.28 / N/A ms |
| `anytls` | **590.3 MB/s (560–885)** | N/A | N/A | **1068.7 MB/s (989–1071)** | N/A | N/A | 1.25 (1.30c) / 1.73 (1.81c) | N/A | 1.09 / N/A ms |
| `tuic` | **108.1 MB/s (104–113)** | N/A | N/A | **152.4 MB/s (151–155)** | N/A | N/A | 6.18 (0.94c) / 11.26 (1.72c) | N/A | 1.18 / N/A ms |
| `http` | **1603.0 MB/s (1139–3308)** | N/A | N/A | **2401.0 MB/s (2325–3258)** | N/A | N/A | 0.22 (0.57c) / 0.64 (1.66c) | N/A | 1.51 / N/A ms |
| `socks` | **1629.1 MB/s (1104–2988)** | N/A | N/A | **2726.2 MB/s (2049–3416)** | N/A | N/A | 0.22 (0.59c) / 0.41 (1.12c) | N/A | 1.27 / N/A ms |
