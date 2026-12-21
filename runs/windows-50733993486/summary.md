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
| `ss-aes256` | **886.2 MB/s (697–1104)** | 543.7 MB/s (288–824) | +63.0% | **1325.8 MB/s (1243–1378)** | 1185.0 MB/s (1046–1195) | +11.9% | 1.17 (1.55c) / 1.25 (1.64c) | 1.54 (1.75c) / 1.22 (1.39c) | 1.25 / 1.22 ms |
| `ss-chacha20` | **656.0 MB/s (625–1090)** | 584.3 MB/s (410–637) | +12.3% | **1188.3 MB/s (1098–1214)** | 1021.4 MB/s (802–1073) | +16.3% | 1.37 (1.59c) / 1.39 (1.61c) | 1.83 (1.75c) / 1.29 (1.24c) | 1.18 / 2.15 ms |
| `ss-2022` | **1253.1 MB/s (1017–1919)** | 1042.2 MB/s (704–1650) | +20.2% | **2297.1 MB/s (2162–2354)** | 1803.2 MB/s (1594–2089) | +27.4% | 0.39 (0.89c) / 0.88 (2.00c) | 0.71 (1.27c) / 0.78 (1.40c) | 1.33 / 6.60 ms |
| `vless-plain` | **3184.9 MB/s (1668–4221)** | 2533.2 MB/s (1052–3661) | +25.7% | **4304.6 MB/s (3747–4550)** | 4094.5 MB/s (2027–4154) | +5.1% | 0.17 (0.72c) / 0.27 (1.13c) | 0.20 (0.66c) / 0.29 (0.99c) | 1.12 / 1.19 ms |
| `vless-tls-vision` | **763.3 MB/s (682–1013)** | 716.4 MB/s (376–782) | +6.6% | **1448.9 MB/s (1333–1555)** | 1327.3 MB/s (1185–1353) | +9.2% | 1.00 (1.44c) / 1.15 (1.65c) | 1.27 (1.64c) / 1.00 (1.29c) | 2.98 / 1.69 ms |
| `trojan-tls` | **1238.5 MB/s (501–1299)** | 611.4 MB/s (363–744) | +102.6% | **1443.8 MB/s (1182–1548)** | 1281.8 MB/s (1187–1345) | +12.6% | 0.98 (1.37c) / 1.15 (1.61c) | 1.15 (1.45c) / 1.10 (1.39c) | 2.81 / 7.56 ms |
| `hysteria2` | **43.6 MB/s (32–57)** | 34.7 MB/s (30–39) | +25.6% | **151.7 MB/s (148–155)** | 139.1 MB/s (119–141) | +9.1% | 4.37 (0.66c) / 8.06 (1.22c) | 8.30 (1.12c) / 6.47 (0.87c) | 1.33 / 1.29 ms |
| `snell-v6` | **1227.3 MB/s (577–1255)** | 417.6 MB/s (341–599) | +193.9% | **1808.4 MB/s (1771–1875)** | 994.8 MB/s (913–1031) | +81.8% | 0.51 (0.93c) / 1.07 (1.95c) | 1.95 (1.92c) / 1.05 (1.03c) | 1.45 / 1.94 ms |
| `vmess` | **732.1 MB/s (457–849)** | 472.6 MB/s (398–770) | +54.9% | **1241.8 MB/s (1116–1277)** | 1106.0 MB/s (1070–1134) | +12.3% | 1.22 (1.46c) / 1.71 (2.05c) | 1.71 (1.88c) / 1.22 (1.34c) | 1.01 / 1.12 ms |
| `anytls` | **631.1 MB/s (527–964)** | 670.4 MB/s (595–1077) | -5.9% | **1510.9 MB/s (1342–1538)** | 1751.7 MB/s (1737–1836) | -13.7% | 0.88 (1.30c) / 1.12 (1.66c) | 0.73 (1.30c) / 1.15 (2.03c) | 11.33 / 0.94 ms |
| `tuic` | **46.5 MB/s (32–59)** | 35.2 MB/s (29–48) | +31.8% | **156.1 MB/s (154–161)** | 137.4 MB/s (121–144) | +13.6% | 4.61 (0.72c) / 7.59 (1.19c) | 9.01 (1.20c) / 6.42 (0.85c) | 0.98 / 12.75 ms |
| `http` | **1839.8 MB/s (1198–3581)** | 1484.0 MB/s (1147–2446) | +24.0% | **4661.6 MB/s (2354–4977)** | 4031.3 MB/s (2401–4127) | +15.6% ⚠️ | 0.15 (0.55c) / 0.32 (1.20c) | 0.32 (1.13c) / 0.44 (1.57c) | 11.57 / 1.32 ms |
| `socks` | **1221.7 MB/s (890–1682)** | 887.5 MB/s (522–3579) | +37.7% | **4506.0 MB/s (3888–4765)** | 3781.9 MB/s (3273–4060) | +19.1% | 0.17 (0.74c) / 0.51 (2.23c) | 0.34 (1.26c) / 0.34 (1.26c) | 0.91 / 1.00 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.49 / 0.48 ms | 1.25 / 1.22 ms | 12.33 / 14.24 ms |
| `ss-chacha20` | 0.43 / 0.82 ms | 1.18 / 2.15 ms | 11.70 / 23.65 ms |
| `ss-2022` | 0.51 / 5.73 ms | 1.33 / 6.60 ms | 12.21 / 15.95 ms |
| `vless-plain` | 0.41 / 0.50 ms | 1.12 / 1.19 ms | 11.94 / 21.79 ms |
| `vless-tls-vision` | 2.20 / 1.09 ms | 2.98 / 1.69 ms | 13.94 / 19.91 ms |
| `trojan-tls` | 2.11 / 6.60 ms | 2.81 / 7.56 ms | 13.63 / 16.11 ms |
| `hysteria2` | 0.37 / 0.37 ms | 1.33 / 1.29 ms | 12.15 / 16.53 ms |
| `snell-v6` | 0.51 / 0.62 ms | 1.45 / 1.94 ms | 12.03 / 16.23 ms |
| `vmess` | 0.38 / 0.46 ms | 1.01 / 1.12 ms | 11.72 / 16.04 ms |
| `anytls` | 10.48 / 0.30 ms | 11.33 / 0.94 ms | 11.96 / 12.52 ms |
| `tuic` | 0.27 / 11.56 ms | 0.98 / 12.75 ms | 11.24 / 16.04 ms |
| `http` | 10.55 / 0.73 ms | 11.57 / 1.32 ms | 12.34 / 16.00 ms |
| `socks` | 0.59 / 0.66 ms | 0.91 / 1.00 ms | 11.51 / 1.15 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **886.2 MB/s (697–1104)** | 650.5 MB/s (393–1162) | +36.2% | **1325.8 MB/s (1243–1378)** | 1343.4 MB/s (1195–1448) | -1.3% | 1.17 (1.55c) / 1.25 (1.64c) | 1.07 (1.44c) / 1.22 (1.63c) | 1.25 / 0.97 ms |
| `ss-chacha20` | **656.0 MB/s (625–1090)** | 520.5 MB/s (326–742) | +26.0% | **1188.3 MB/s (1098–1214)** | 1120.2 MB/s (1005–1224) | +6.1% | 1.37 (1.59c) / 1.39 (1.61c) | 1.22 (1.35c) / 1.44 (1.59c) | 1.18 / 1.39 ms |
| `ss-2022` | **1253.1 MB/s (1017–1919)** | 1688.8 MB/s (731–1971) | -25.8% | **2297.1 MB/s (2162–2354)** | 2258.8 MB/s (2208–2274) | +1.7% | 0.39 (0.89c) / 0.88 (2.00c) | 0.64 (1.43c) / 0.73 (1.64c) | 1.33 / 7.21 ms |
| `vless-plain` | **3184.9 MB/s (1668–4221)** | 503.3 MB/s (412–1054) | +532.8% | **4304.6 MB/s (3747–4550)** | 3631.8 MB/s (2966–4398) | +18.5% | 0.17 (0.72c) / 0.27 (1.13c) | 0.27 (0.93c) / 0.37 (1.27c) | 1.12 / 0.92 ms |
| `vless-tls-vision` | **763.3 MB/s (682–1013)** | 851.6 MB/s (455–1265) | -10.4% | **1448.9 MB/s (1333–1555)** | 1449.0 MB/s (1276–1469) | -0.0% | 1.00 (1.44c) / 1.15 (1.65c) | 1.12 (1.57c) / 1.17 (1.64c) | 2.98 / 7.45 ms |
| `trojan-tls` | **1238.5 MB/s (501–1299)** | 1319.2 MB/s (1292–1578) | -6.1% | **1443.8 MB/s (1182–1548)** | 1460.6 MB/s (1292–1491) | -1.1% | 0.98 (1.37c) / 1.15 (1.61c) | 1.12 (1.60c) / 1.15 (1.64c) | 2.81 / 15.20 ms |
| `hysteria2` | **43.6 MB/s (32–57)** | 54.2 MB/s (38–61) | -19.7% | **151.7 MB/s (148–155)** | 65.2 MB/s (62–71) | +132.6% | 4.37 (0.66c) / 8.06 (1.22c) | 11.94 (0.78c) / 9.77 (0.64c) | 1.33 / 1.23 ms |
| `snell-v6` | **1227.3 MB/s (577–1255)** | 792.5 MB/s (451–1486) | +54.9% | **1808.4 MB/s (1771–1875)** | 1843.3 MB/s (1630–1877) | -1.9% | 0.51 (0.93c) / 1.07 (1.95c) | 0.85 (1.54c) / 0.93 (1.67c) | 1.45 / 1.29 ms |
| `vmess` | **732.1 MB/s (457–849)** | N/A | N/A | **1241.8 MB/s (1116–1277)** | N/A | N/A | 1.22 (1.46c) / 1.71 (2.05c) | N/A | 1.01 / N/A ms |
| `anytls` | **631.1 MB/s (527–964)** | N/A | N/A | **1510.9 MB/s (1342–1538)** | N/A | N/A | 0.88 (1.30c) / 1.12 (1.66c) | N/A | 11.33 / N/A ms |
| `tuic` | **46.5 MB/s (32–59)** | N/A | N/A | **156.1 MB/s (154–161)** | N/A | N/A | 4.61 (0.72c) / 7.59 (1.19c) | N/A | 0.98 / N/A ms |
| `http` | **1839.8 MB/s (1198–3581)** | N/A | N/A | **4661.6 MB/s (2354–4977)** | N/A | N/A | 0.15 (0.55c) / 0.32 (1.20c) | N/A | 11.57 / N/A ms |
| `socks` | **1221.7 MB/s (890–1682)** | N/A | N/A | **4506.0 MB/s (3888–4765)** | N/A | N/A | 0.17 (0.74c) / 0.51 (2.23c) | N/A | 0.91 / N/A ms |
