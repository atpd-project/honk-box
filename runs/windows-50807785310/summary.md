## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **911.7 MB/s (724–914)** | 499.0 MB/s (323–575) | +82.7% | **903.7 MB/s (883–955)** | 794.2 MB/s (732–808) | +13.8% | 1.64 (1.50c) / 1.93 (1.76c) | 2.15 (1.68c) / 1.54 (1.20c) | 1.26 / 1.39 ms |
| `ss-chacha20` | **699.4 MB/s (518–710)** | 423.6 MB/s (296–523) | +65.1% | **808.2 MB/s (789–862)** | 754.9 MB/s (700–758) | +7.1% | 1.95 (1.59c) / 1.95 (1.59c) | 2.64 (1.95c) / 1.69 (1.25c) | 1.24 / 1.43 ms |
| `ss-2022` | **1165.2 MB/s (869–1402)** | 815.4 MB/s (616–1117) | +42.9% | **1633.1 MB/s (1562–1747)** | 1374.6 MB/s (1202–1645) | +18.8% | 0.73 (1.21c) / 0.90 (1.49c) | 0.98 (1.36c) / 1.07 (1.50c) | 1.22 / 1.41 ms |
| `vless-plain` | **1812.7 MB/s (1286–2199)** | 1006.3 MB/s (416–1445) | +80.1% | **2799.9 MB/s (2716–2995)** | 3225.3 MB/s (1847–3331) | -13.2% | 0.17 (0.48c) / 0.39 (1.10c) | 0.27 (0.76c) / 0.46 (1.31c) | 1.32 / 6.59 ms |
| `vless-tls-vision` | **619.4 MB/s (555–705)** | 358.4 MB/s (240–526) | +72.8% | **931.9 MB/s (867–951)** | 879.5 MB/s (872–914) | +6.0% | 1.29 (1.19c) / 1.59 (1.46c) | 1.85 (1.65c) / 1.37 (1.21c) | 4.56 / 2.32 ms |
| `trojan-tls` | **792.1 MB/s (780–903)** | 547.4 MB/s (321–559) | +44.7% | **1071.3 MB/s (989–1105)** | 904.2 MB/s (857–938) | +18.5% | 1.15 (1.22c) / 1.47 (1.56c) | 1.73 (1.56c) / 1.47 (1.32c) | 3.63 / 2.24 ms |
| `hysteria2` | **108.4 MB/s (104–117)** | 71.2 MB/s (66–84) | +52.3% | **152.3 MB/s (148–153)** | 130.8 MB/s (131–135) | +16.4% | 6.18 (0.94c) / 11.43 (1.73c) | 13.87 (1.83c) / 9.74 (1.28c) | 1.24 / 1.40 ms |
| `snell-v6` | **847.5 MB/s (740–1158)** | 324.9 MB/s (262–451) | +160.9% | **1545.5 MB/s (1396–1574)** | 718.9 MB/s (691–735) | +115.0% | 0.73 (1.11c) / 1.17 (1.78c) | 3.22 (2.29c) / 1.12 (0.80c) | 1.46 / 1.74 ms |
| `vmess` | **759.2 MB/s (364–947)** | 424.1 MB/s (355–535) | +79.0% | **844.5 MB/s (797–884)** | 787.1 MB/s (734–798) | +7.3% | 1.66 (1.40c) / 1.90 (1.61c) | 2.17 (1.68c) / 1.56 (1.21c) | 1.29 / 1.45 ms |
| `anytls` | **696.4 MB/s (621–717)** | 719.2 MB/s (495–727) | -3.2% | **1074.3 MB/s (982–1083)** | 1253.8 MB/s (1128–1350) | -14.3% | 1.42 (1.48c) / 1.76 (1.84c) | 0.90 (1.12c) / 1.25 (1.54c) | 1.12 / 1.18 ms |
| `tuic` | **106.8 MB/s (106–113)** | 69.9 MB/s (62–79) | +52.9% | **148.7 MB/s (148–153)** | 133.2 MB/s (132–134) | +11.6% | 6.23 (0.93c) / 11.06 (1.66c) | 14.14 (1.88c) / 9.96 (1.33c) | 1.18 / 1.33 ms |
| `http` | **3142.8 MB/s (1753–3298)** | 2943.1 MB/s (2126–3257) | +6.8% | **3267.2 MB/s (2597–3556)** | 2028.4 MB/s (1734–3382) | +61.1% | 0.29 (0.90c) / 0.41 (1.28c) | 0.41 (0.88c) / 0.37 (0.78c) | 1.21 / 1.31 ms |
| `socks` | **2881.6 MB/s (1159–3318)** | 2709.7 MB/s (1436–3155) | +6.3% | **3390.9 MB/s (2390–3503)** | 3043.8 MB/s (2410–3350) | +11.4% | 0.22 (0.67c) / 0.56 (1.72c) | 0.37 (1.08c) / 0.44 (1.30c) | 1.32 / 1.34 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.49 / 0.57 ms | 1.26 / 1.39 ms | 10.98 / 19.58 ms |
| `ss-chacha20` | 0.47 / 0.57 ms | 1.24 / 1.43 ms | 1.38 / 21.60 ms |
| `ss-2022` | 0.48 / 0.68 ms | 1.22 / 1.41 ms | 1.35 / 15.65 ms |
| `vless-plain` | 0.52 / 5.78 ms | 1.32 / 6.59 ms | 11.75 / 25.63 ms |
| `vless-tls-vision` | 3.77 / 1.52 ms | 4.56 / 2.32 ms | 14.33 / 25.94 ms |
| `trojan-tls` | 2.91 / 1.46 ms | 3.63 / 2.24 ms | 14.41 / 22.75 ms |
| `hysteria2` | 0.31 / 0.38 ms | 1.24 / 1.40 ms | 10.95 / 25.96 ms |
| `snell-v6` | 0.51 / 0.58 ms | 1.46 / 1.74 ms | 11.73 / 17.41 ms |
| `vmess` | 0.49 / 0.58 ms | 1.29 / 1.45 ms | 11.39 / 14.39 ms |
| `anytls` | 0.30 / 0.36 ms | 1.12 / 1.18 ms | 11.53 / 14.58 ms |
| `tuic` | 0.31 / 0.37 ms | 1.18 / 1.33 ms | 1.26 / 15.92 ms |
| `http` | 0.59 / 0.65 ms | 1.21 / 1.31 ms | 1.31 / 16.06 ms |
| `socks` | 0.87 / 0.92 ms | 1.32 / 1.34 ms | 1.42 / 14.93 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **911.7 MB/s (724–914)** | 844.6 MB/s (651–863) | +7.9% | **903.7 MB/s (883–955)** | 965.4 MB/s (894–974) | -6.4% | 1.64 (1.50c) / 1.93 (1.76c) | 1.76 (1.65c) / 1.59 (1.49c) | 1.26 / 1.27 ms |
| `ss-chacha20` | **699.4 MB/s (518–710)** | 624.1 MB/s (342–827) | +12.1% | **808.2 MB/s (789–862)** | 847.3 MB/s (796–867) | -4.6% | 1.95 (1.59c) / 1.95 (1.59c) | 1.88 (1.57c) / 2.05 (1.71c) | 1.24 / 1.28 ms |
| `ss-2022` | **1165.2 MB/s (869–1402)** | 1002.8 MB/s (534–1451) | +16.2% | **1633.1 MB/s (1562–1747)** | 1655.2 MB/s (1410–1694) | -1.3% | 0.73 (1.21c) / 0.90 (1.49c) | 0.85 (1.35c) / 0.98 (1.54c) | 1.22 / 1.32 ms |
| `vless-plain` | **1812.7 MB/s (1286–2199)** | 811.8 MB/s (708–1340) | +123.3% | **2799.9 MB/s (2716–2995)** | 2880.0 MB/s (2368–3247) | -2.8% | 0.17 (0.48c) / 0.39 (1.10c) | 0.44 (1.21c) / 0.39 (1.08c) | 1.32 / 1.20 ms |
| `vless-tls-vision` | **619.4 MB/s (555–705)** | 581.3 MB/s (369–897) | +6.5% | **931.9 MB/s (867–951)** | 1004.7 MB/s (924–1005) | -7.2% | 1.29 (1.19c) / 1.59 (1.46c) | 1.32 (1.30c) / 1.83 (1.80c) | 4.56 / 2.00 ms |
| `trojan-tls` | **792.1 MB/s (780–903)** | 820.0 MB/s (708–917) | -3.4% | **1071.3 MB/s (989–1105)** | 1013.4 MB/s (939–1049) | +5.7% | 1.15 (1.22c) / 1.47 (1.56c) | 1.37 (1.36c) / 1.88 (1.86c) | 3.63 / 1.96 ms |
| `hysteria2` | **108.4 MB/s (104–117)** | 94.6 MB/s (87–105) | +14.6% | **152.3 MB/s (148–153)** | 72.7 MB/s (71–78) | +109.5% | 6.18 (0.94c) / 11.43 (1.73c) | 18.11 (1.34c) / 16.38 (1.21c) | 1.24 / 1.28 ms |
| `snell-v6` | **847.5 MB/s (740–1158)** | 626.0 MB/s (518–725) | +35.4% | **1545.5 MB/s (1396–1574)** | 1318.1 MB/s (1190–1361) | +17.2% | 0.73 (1.11c) / 1.17 (1.78c) | 1.07 (1.40c) / 1.29 (1.68c) | 1.46 / 1.51 ms |
| `vmess` | **759.2 MB/s (364–947)** | N/A | N/A | **844.5 MB/s (797–884)** | N/A | N/A | 1.66 (1.40c) / 1.90 (1.61c) | N/A | 1.29 / N/A ms |
| `anytls` | **696.4 MB/s (621–717)** | N/A | N/A | **1074.3 MB/s (982–1083)** | N/A | N/A | 1.42 (1.48c) / 1.76 (1.84c) | N/A | 1.12 / N/A ms |
| `tuic` | **106.8 MB/s (106–113)** | N/A | N/A | **148.7 MB/s (148–153)** | N/A | N/A | 6.23 (0.93c) / 11.06 (1.66c) | N/A | 1.18 / N/A ms |
| `http` | **3142.8 MB/s (1753–3298)** | N/A | N/A | **3267.2 MB/s (2597–3556)** | N/A | N/A | 0.29 (0.90c) / 0.41 (1.28c) | N/A | 1.21 / N/A ms |
| `socks` | **2881.6 MB/s (1159–3318)** | N/A | N/A | **3390.9 MB/s (2390–3503)** | N/A | N/A | 0.22 (0.67c) / 0.56 (1.72c) | N/A | 1.32 / N/A ms |
