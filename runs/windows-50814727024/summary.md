## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **769.2 MB/s (644–1025)** | 512.6 MB/s (460–575) | +50.1% | **1217.2 MB/s (1078–1229)** | 1050.2 MB/s (1002–1064) | +15.9% | 1.25 (1.48c) / 1.39 (1.65c) | 1.73 (1.81c) / 1.02 (1.07c) | 11.61 / 1.62 ms |
| `ss-chacha20` | **698.2 MB/s (593–925)** | 459.1 MB/s (409–633) | +52.1% | **1103.0 MB/s (994–1138)** | 940.8 MB/s (859–972) | +17.2% | 1.39 (1.50c) / 1.51 (1.63c) | 2.00 (1.86c) / 1.27 (1.18c) | 6.66 / 14.12 ms |
| `ss-2022` | **1150.1 MB/s (923–1816)** | 551.8 MB/s (353–985) | +108.4% | **2042.7 MB/s (1895–2169)** | 1810.1 MB/s (1190–1981) | +12.9% | 0.61 (1.24c) / 0.78 (1.59c) | 0.85 (1.37c) / 0.78 (1.25c) | 1.44 / 14.61 ms |
| `vless-plain` | **1629.4 MB/s (1098–3947)** | 1771.0 MB/s (481–3478) | -8.0% | **4126.2 MB/s (3451–4268)** | 2995.6 MB/s (2773–3855) | +37.7% | 0.15 (0.58c) / 0.37 (1.44c) | 0.22 (0.70c) / 0.34 (1.09c) | 1.33 / 6.78 ms |
| `vless-tls-vision` | **703.1 MB/s (415–799)** | 454.9 MB/s (303–506) | +54.6% | **1312.1 MB/s (1251–1358)** | 1123.4 MB/s (1105–1200) | +16.8% | 0.88 (1.16c) / 1.44 (1.89c) | 1.71 (1.94c) / 1.17 (1.33c) | 13.87 / 14.08 ms |
| `trojan-tls` | **806.2 MB/s (473–826)** | 557.4 MB/s (406–718) | +44.6% | **1367.0 MB/s (1257–1390)** | 1126.7 MB/s (1090–1217) | +21.3% | 0.95 (1.28c) / 1.02 (1.38c) | 1.51 (1.71c) / 1.27 (1.44c) | 3.76 / 2.38 ms |
| `hysteria2` | **56.0 MB/s (48–61)** | 37.2 MB/s (31–48) | +50.4% | **190.5 MB/s (161–208)** | 140.2 MB/s (133–145) | +35.9% | 4.59 (0.86c) / 7.23 (1.36c) | 9.74 (1.35c) / 6.84 (0.95c) | 12.01 / 14.52 ms |
| `snell-v6` | **790.2 MB/s (420–1432)** | 398.4 MB/s (299–428) | +98.3% | **1877.9 MB/s (1796–1916)** | 874.5 MB/s (823–926) | +114.7% | 0.68 (1.27c) / 1.12 (2.09c) | 2.42 (2.12c) / 1.44 (1.27c) | 1.62 / 1.87 ms |
| `vmess` | **794.7 MB/s (563–829)** | 621.2 MB/s (278–694) | +27.9% | **1118.3 MB/s (1034–1122)** | 1053.2 MB/s (954–1071) | +6.2% | 1.17 (1.29c) / 1.54 (1.69c) | 1.83 (1.89c) / 0.83 (0.86c) | 6.74 / 14.14 ms |
| `anytls` | **858.1 MB/s (697–1131)** | 710.6 MB/s (670–1034) | +20.8% | **1373.7 MB/s (1241–1386)** | 1585.7 MB/s (1349–1632) | -13.4% | 1.00 (1.34c) / 1.32 (1.77c) | 0.73 (1.12c) / 1.22 (1.87c) | 11.61 / 1.44 ms |
| `tuic` | **59.3 MB/s (46–89)** | 37.3 MB/s (28–44) | +59.0% | **161.0 MB/s (158–164)** | 141.0 MB/s (132–149) | +14.2% | 4.37 (0.70c) / 7.93 (1.27c) | 9.06 (1.27c) / 7.01 (0.99c) | 1.58 / 1.75 ms |
| `http` | **1542.5 MB/s (1384–2342)** | 2835.8 MB/s (676–3642) | -45.6% | **3965.8 MB/s (3317–4115)** | 3307.4 MB/s (1765–3917) | +19.9% ⚠️ | 0.24 (0.94c) / 0.49 (1.88c) | 0.24 (0.70c) / 0.46 (1.34c) | 1.50 / 14.61 ms |
| `socks` | **1252.2 MB/s (940–3876)** | 2410.6 MB/s (862–4015) | -48.1% | **4010.5 MB/s (2276–4160)** | 3241.3 MB/s (2042–3880) | +23.7% | 0.27 (0.92c) / 0.29 (1.00c) | 0.34 (0.96c) / 0.37 (1.02c) | 1.60 / 3.48 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 10.68 / 0.64 ms | 11.61 / 1.62 ms | 12.09 / 26.05 ms |
| `ss-chacha20` | 5.66 / 12.91 ms | 6.66 / 14.12 ms | 12.24 / 16.48 ms |
| `ss-2022` | 0.52 / 13.40 ms | 1.44 / 14.61 ms | 12.32 / 24.41 ms |
| `vless-plain` | 0.53 / 5.71 ms | 1.33 / 6.78 ms | 12.19 / 25.22 ms |
| `vless-tls-vision` | 12.77 / 12.81 ms | 13.87 / 14.08 ms | 14.61 / 16.53 ms |
| `trojan-tls` | 2.71 / 1.48 ms | 3.76 / 2.38 ms | 14.49 / 21.47 ms |
| `hysteria2` | 10.34 / 12.85 ms | 12.01 / 14.52 ms | 13.04 / 16.19 ms |
| `snell-v6` | 0.56 / 0.63 ms | 1.62 / 1.87 ms | 12.04 / 26.31 ms |
| `vmess` | 5.57 / 12.94 ms | 6.74 / 14.14 ms | 12.40 / 16.32 ms |
| `anytls` | 10.51 / 0.42 ms | 11.61 / 1.44 ms | 12.01 / 16.15 ms |
| `tuic` | 0.44 / 0.49 ms | 1.58 / 1.75 ms | 12.53 / 16.09 ms |
| `http` | 0.66 / 13.66 ms | 1.50 / 14.61 ms | 12.42 / 16.06 ms |
| `socks` | 1.00 / 2.35 ms | 1.60 / 3.48 ms | 12.55 / 26.31 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **769.2 MB/s (644–1025)** | 778.5 MB/s (617–947) | -1.2% | **1217.2 MB/s (1078–1229)** | 1216.3 MB/s (981–1246) | +0.1% | 1.25 (1.48c) / 1.39 (1.65c) | 1.20 (1.39c) / 1.49 (1.73c) | 11.61 / 6.83 ms |
| `ss-chacha20` | **698.2 MB/s (593–925)** | 541.3 MB/s (232–927) | +29.0% | **1103.0 MB/s (994–1138)** | 1121.2 MB/s (1045–1149) | -1.6% | 1.39 (1.50c) / 1.51 (1.63c) | 1.59 (1.76c) / 1.44 (1.60c) | 6.66 / 14.23 ms |
| `ss-2022` | **1150.1 MB/s (923–1816)** | 780.3 MB/s (451–1092) | +47.4% | **2042.7 MB/s (1895–2169)** | 2133.5 MB/s (1685–2141) | -4.3% | 0.61 (1.24c) / 0.78 (1.59c) | 0.66 (1.33c) / 0.66 (1.33c) | 1.44 / 1.30 ms |
| `vless-plain` | **1629.4 MB/s (1098–3947)** | 682.5 MB/s (298–1285) | +138.7% | **4126.2 MB/s (3451–4268)** | 3622.6 MB/s (2682–3810) | +13.9% ⚠️ | 0.15 (0.58c) / 0.37 (1.44c) | 0.24 (0.81c) / 0.59 (1.93c) | 1.33 / 1.41 ms |
| `vless-tls-vision` | **703.1 MB/s (415–799)** | 637.5 MB/s (411–1129) | +10.3% | **1312.1 MB/s (1251–1358)** | 1304.6 MB/s (1193–1338) | +0.6% | 0.88 (1.16c) / 1.44 (1.89c) | 1.34 (1.73c) / 1.27 (1.63c) | 13.87 / 15.15 ms |
| `trojan-tls` | **806.2 MB/s (473–826)** | 658.2 MB/s (441–827) | +22.5% | **1367.0 MB/s (1257–1390)** | 1330.1 MB/s (1219–1362) | +2.8% | 0.95 (1.28c) / 1.02 (1.38c) | 1.12 (1.47c) / 1.44 (1.88c) | 3.76 / 2.35 ms |
| `hysteria2` | **56.0 MB/s (48–61)** | 54.4 MB/s (37–57) | +3.0% | **190.5 MB/s (161–208)** | 63.9 MB/s (62–70) | +198.3% | 4.59 (0.86c) / 7.23 (1.36c) | 12.28 (0.80c) / 10.84 (0.70c) | 12.01 / 11.72 ms |
| `snell-v6` | **790.2 MB/s (420–1432)** | 503.0 MB/s (336–759) | +57.1% | **1877.9 MB/s (1796–1916)** | 1685.7 MB/s (1648–1772) | +11.4% | 0.68 (1.27c) / 1.12 (2.09c) | 0.73 (1.24c) / 1.00 (1.69c) | 1.62 / 1.83 ms |
| `vmess` | **794.7 MB/s (563–829)** | N/A | N/A | **1118.3 MB/s (1034–1122)** | N/A | N/A | 1.17 (1.29c) / 1.54 (1.69c) | N/A | 6.74 / N/A ms |
| `anytls` | **858.1 MB/s (697–1131)** | N/A | N/A | **1373.7 MB/s (1241–1386)** | N/A | N/A | 1.00 (1.34c) / 1.32 (1.77c) | N/A | 11.61 / N/A ms |
| `tuic` | **59.3 MB/s (46–89)** | N/A | N/A | **161.0 MB/s (158–164)** | N/A | N/A | 4.37 (0.70c) / 7.93 (1.27c) | N/A | 1.58 / N/A ms |
| `http` | **1542.5 MB/s (1384–2342)** | N/A | N/A | **3965.8 MB/s (3317–4115)** | N/A | N/A | 0.24 (0.94c) / 0.49 (1.88c) | N/A | 1.50 / N/A ms |
| `socks` | **1252.2 MB/s (940–3876)** | N/A | N/A | **4010.5 MB/s (2276–4160)** | N/A | N/A | 0.27 (0.92c) / 0.29 (1.00c) | N/A | 1.60 / N/A ms |
