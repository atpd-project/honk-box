## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.14 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **841.5 MB/s (703–1036)** | 650.1 MB/s (428–757) | +29.4% | **1265.1 MB/s (1141–1304)** | 1086.8 MB/s (1048–1092) | +16.4% | 0.95 (1.19c) / 1.54 (1.91c) | 1.76 (1.90c) / 1.12 (1.21c) | 1.16 / 1.12 ms |
| `ss-chacha20` | **782.2 MB/s (539–1037)** | 531.8 MB/s (289–643) | +47.1% | **1152.0 MB/s (1069–1190)** | 998.1 MB/s (916–1015) | +15.4% | 1.29 (1.48c) / 1.34 (1.54c) | 1.85 (1.82c) / 1.27 (1.25c) | 1.03 / 1.21 ms |
| `ss-2022` | **931.5 MB/s (783–1829)** | 511.2 MB/s (394–624) | +82.2% | **2246.8 MB/s (1961–2294)** | 1967.0 MB/s (1511–2171) | +14.2% | 0.51 (1.11c) / 0.95 (2.07c) | 0.81 (1.53c) / 0.56 (1.07c) | 1.13 / 1.17 ms |
| `vless-plain` | **1266.6 MB/s (1098–1864)** | 1890.7 MB/s (413–1976) | -33.0% | **3941.9 MB/s (3533–4353)** | 3817.2 MB/s (2941–3912) | +3.3% | 0.15 (0.57c) / 0.39 (1.53c) | 0.24 (0.86c) / 0.49 (1.72c) | 1.22 / 1.07 ms |
| `vless-tls-vision` | **725.8 MB/s (446–1216)** | 597.5 MB/s (436–720) | +21.5% | **1409.3 MB/s (1390–1422)** | 1116.8 MB/s (976–1168) | +26.2% | 0.85 (1.20c) / 1.10 (1.55c) | 1.44 (1.57c) / 1.05 (1.14c) | 2.89 / 15.13 ms |
| `trojan-tls` | **927.4 MB/s (567–1208)** | 732.5 MB/s (428–766) | +26.6% | **1522.9 MB/s (1332–1541)** | 1216.4 MB/s (1132–1280) | +25.2% | 1.10 (1.62c) / 1.20 (1.77c) | 1.27 (1.54c) / 1.15 (1.39c) | 2.70 / 3.01 ms |
| `hysteria2` | **82.2 MB/s (70–91)** | 36.9 MB/s (27–43) | +122.7% | **166.1 MB/s (155–193)** | 143.5 MB/s (140–150) | +15.7% | 4.27 (0.73c) / 6.88 (1.17c) | 9.35 (1.35c) / 7.06 (1.02c) | 1.17 / 1.15 ms |
| `snell-v6` | **885.2 MB/s (416–1018)** | 452.4 MB/s (361–648) | +95.6% | **1967.0 MB/s (1764–2077)** | 960.1 MB/s (898–978) | +104.9% | 0.64 (1.23c) / 0.98 (1.89c) | 1.95 (1.85c) / 0.90 (0.86c) | 6.61 / 1.45 ms |
| `vmess` | **839.7 MB/s (793–872)** | 512.8 MB/s (409–631) | +63.8% | **1174.3 MB/s (1081–1190)** | 1027.8 MB/s (952–1053) | +14.2% | 1.27 (1.47c) / 1.44 (1.67c) | 1.76 (1.79c) / 1.10 (1.12c) | 11.42 / 1.34 ms |
| `anytls` | **1167.0 MB/s (736–1381)** | 733.1 MB/s (672–1023) | +59.2% | **1475.6 MB/s (1440–1532)** | 1612.1 MB/s (1499–1671) | -8.5% | 0.93 (1.37c) / 1.32 (1.95c) | 0.93 (1.49c) / 1.00 (1.60c) | 0.96 / 1.10 ms |
| `tuic` | **75.3 MB/s (52–82)** | 38.4 MB/s (36–44) | +96.0% | **159.3 MB/s (153–161)** | 135.9 MB/s (132–147) | +17.2% | 4.69 (0.74c) / 8.37 (1.32c) | 9.25 (1.28c) / 6.91 (0.96c) | 1.18 / 11.50 ms |
| `http` | **1269.0 MB/s (1169–4267)** | 1054.8 MB/s (342–2362) | +20.3% | **4520.8 MB/s (2995–4591)** | 3868.5 MB/s (3790–4013) | +16.9% | 0.20 (0.79c) / 0.44 (1.77c) | 0.29 (1.13c) / 0.54 (2.08c) | 11.54 / 1.18 ms |
| `socks` | **1747.9 MB/s (1207–3718)** | 925.5 MB/s (770–4255) | +88.9% | **4461.7 MB/s (3588–4656)** | 3872.2 MB/s (2253–3962) | +15.2% | 0.20 (0.82c) / 0.32 (1.34c) | 0.24 (0.79c) / 0.37 (1.19c) | 0.99 / 1.11 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.44 / 0.45 ms | 1.16 / 1.12 ms | 11.67 / 12.10 ms |
| `ss-chacha20` | 0.38 / 0.49 ms | 1.03 / 1.21 ms | 11.60 / 24.29 ms |
| `ss-2022` | 0.42 / 0.53 ms | 1.13 / 1.17 ms | 11.67 / 16.08 ms |
| `vless-plain` | 0.48 / 0.45 ms | 1.22 / 1.07 ms | 12.16 / 2.61 ms |
| `vless-tls-vision` | 2.22 / 14.02 ms | 2.89 / 15.13 ms | 13.35 / 26.59 ms |
| `trojan-tls` | 2.11 / 1.94 ms | 2.70 / 3.01 ms | 13.18 / 21.33 ms |
| `hysteria2` | 0.30 / 0.30 ms | 1.17 / 1.15 ms | 11.63 / 24.89 ms |
| `snell-v6` | 5.39 / 0.47 ms | 6.61 / 1.45 ms | 12.69 / 15.13 ms |
| `vmess` | 10.31 / 0.54 ms | 11.42 / 1.34 ms | 12.54 / 22.35 ms |
| `anytls` | 0.26 / 0.34 ms | 0.96 / 1.10 ms | 11.50 / 16.07 ms |
| `tuic` | 0.33 / 10.35 ms | 1.18 / 11.50 ms | 11.98 / 15.97 ms |
| `http` | 10.86 / 0.58 ms | 11.54 / 1.18 ms | 11.84 / 16.18 ms |
| `socks` | 0.66 / 0.75 ms | 0.99 / 1.11 ms | 11.51 / 22.54 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **841.5 MB/s (703–1036)** | 1047.6 MB/s (835–1194) | -19.7% | **1265.1 MB/s (1141–1304)** | 1321.5 MB/s (1142–1335) | -4.3% | 0.95 (1.19c) / 1.54 (1.91c) | 1.27 (1.63c) / 1.20 (1.53c) | 1.16 / 15.25 ms |
| `ss-chacha20` | **782.2 MB/s (539–1037)** | 732.9 MB/s (704–946) | +6.7% | **1152.0 MB/s (1069–1190)** | 1157.8 MB/s (1069–1170) | -0.5% | 1.29 (1.48c) / 1.34 (1.54c) | 1.22 (1.39c) / 1.76 (2.00c) | 1.03 / 1.37 ms |
| `ss-2022` | **931.5 MB/s (783–1829)** | 628.7 MB/s (491–786) | +48.2% | **2246.8 MB/s (1961–2294)** | 2089.1 MB/s (1943–2174) | +7.5% | 0.51 (1.11c) / 0.95 (2.07c) | 0.68 (1.41c) / 0.68 (1.41c) | 1.13 / 14.35 ms |
| `vless-plain` | **1266.6 MB/s (1098–1864)** | 691.4 MB/s (372–1155) | +83.2% | **3941.9 MB/s (3533–4353)** | 2990.3 MB/s (1966–3727) | +31.8% | 0.15 (0.57c) / 0.39 (1.53c) | 0.44 (1.20c) / 0.27 (0.74c) | 1.22 / 1.07 ms |
| `vless-tls-vision` | **725.8 MB/s (446–1216)** | 650.1 MB/s (411–961) | +11.6% | **1409.3 MB/s (1390–1422)** | 1342.0 MB/s (1119–1415) | +5.0% | 0.85 (1.20c) / 1.10 (1.55c) | 1.02 (1.32c) / 1.27 (1.63c) | 2.89 / 1.72 ms |
| `trojan-tls` | **927.4 MB/s (567–1208)** | 613.1 MB/s (444–1398) | +51.3% | **1522.9 MB/s (1332–1541)** | 1381.2 MB/s (1268–1425) | +10.3% | 1.10 (1.62c) / 1.20 (1.77c) | 1.00 (1.36c) / 1.47 (1.99c) | 2.70 / 1.61 ms |
| `hysteria2` | **82.2 MB/s (70–91)** | 48.7 MB/s (45–62) | +69.0% | **166.1 MB/s (155–193)** | 69.1 MB/s (59–83) | +140.4% | 4.27 (0.73c) / 6.88 (1.17c) | 11.01 (0.76c) / 10.06 (0.69c) | 1.17 / 7.41 ms |
| `snell-v6` | **885.2 MB/s (416–1018)** | 619.8 MB/s (350–934) | +42.8% | **1967.0 MB/s (1764–2077)** | 1587.0 MB/s (1400–1695) | +23.9% | 0.64 (1.23c) / 0.98 (1.89c) | 0.93 (1.44c) / 1.15 (1.78c) | 6.61 / 15.24 ms |
| `vmess` | **839.7 MB/s (793–872)** | N/A | N/A | **1174.3 MB/s (1081–1190)** | N/A | N/A | 1.27 (1.47c) / 1.44 (1.67c) | N/A | 11.42 / N/A ms |
| `anytls` | **1167.0 MB/s (736–1381)** | N/A | N/A | **1475.6 MB/s (1440–1532)** | N/A | N/A | 0.93 (1.37c) / 1.32 (1.95c) | N/A | 0.96 / N/A ms |
| `tuic` | **75.3 MB/s (52–82)** | N/A | N/A | **159.3 MB/s (153–161)** | N/A | N/A | 4.69 (0.74c) / 8.37 (1.32c) | N/A | 1.18 / N/A ms |
| `http` | **1269.0 MB/s (1169–4267)** | N/A | N/A | **4520.8 MB/s (2995–4591)** | N/A | N/A | 0.20 (0.79c) / 0.44 (1.77c) | N/A | 11.54 / N/A ms |
| `socks` | **1747.9 MB/s (1207–3718)** | N/A | N/A | **4461.7 MB/s (3588–4656)** | N/A | N/A | 0.20 (0.82c) / 0.32 (1.34c) | N/A | 0.99 / N/A ms |
