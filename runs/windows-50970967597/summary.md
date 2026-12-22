## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.22 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **869.5 MB/s (488–1237)** | 724.8 MB/s (382–769) | +20.0% | **1280.7 MB/s (1179–1305)** | 1118.5 MB/s (1053–1171) | +14.5% | 1.17 (1.48c) / 1.47 (1.85c) | 1.49 (1.67c) / 0.98 (1.09c) | 1.05 / 1.08 ms |
| `ss-chacha20` | **741.8 MB/s (530–930)** | 378.6 MB/s (317–441) | +95.9% | **1159.8 MB/s (1085–1196)** | 1011.4 MB/s (966–1047) | +14.7% | 1.44 (1.65c) / 1.51 (1.74c) | 1.85 (1.88c) / 1.34 (1.36c) | 1.36 / 1.11 ms |
| `ss-2022` | **1143.0 MB/s (947–1300)** | 600.6 MB/s (496–912) | +90.3% | **2197.4 MB/s (1944–2257)** | 1649.7 MB/s (1433–1880) | +33.2% ⚠️ | 0.64 (1.34c) / 0.78 (1.65c) | 0.68 (1.13c) / 0.66 (1.09c) | 6.54 / 13.70 ms |
| `vless-plain` | **1805.0 MB/s (1705–3913)** | 3636.7 MB/s (1541–4115) | -50.4% | **4299.7 MB/s (3480–4405)** | 3792.0 MB/s (3182–3914) | +13.4% ⚠️ | 0.17 (0.70c) / 0.15 (0.60c) | 0.34 (1.26c) / 0.41 (1.53c) | 0.94 / 1.04 ms |
| `vless-tls-vision` | **735.8 MB/s (331–1174)** | 487.3 MB/s (355–730) | +51.0% | **1402.8 MB/s (1350–1427)** | 1197.8 MB/s (1083–1253) | +17.1% | 1.15 (1.60c) / 1.12 (1.57c) | 1.27 (1.51c) / 1.22 (1.45c) | 2.85 / 14.31 ms |
| `trojan-tls` | **1099.9 MB/s (896–1212)** | 593.5 MB/s (509–745) | +85.3% | **1462.7 MB/s (1338–1499)** | 1211.8 MB/s (1103–1266) | +20.7% | 0.73 (1.06c) / 1.22 (1.76c) | 1.34 (1.61c) / 1.22 (1.47c) | 3.32 / 2.40 ms |
| `hysteria2` | **36.4 MB/s (29–62)** | 31.6 MB/s (27–42) | +15.0% | **151.8 MB/s (150–157)** | 140.1 MB/s (131–146) | +8.3% | 4.39 (0.67c) / 7.45 (1.13c) | 9.45 (1.31c) / 6.64 (0.92c) | 1.15 / 13.70 ms |
| `snell-v6` | **995.7 MB/s (833–1313)** | 469.7 MB/s (419–523) | +112.0% | **2041.9 MB/s (1733–2102)** | 965.8 MB/s (938–1014) | +111.4% | 0.54 (1.04c) / 1.17 (2.27c) | 1.95 (1.89c) / 1.20 (1.16c) | 11.52 / 1.45 ms |
| `vmess` | **709.0 MB/s (204–863)** | 310.7 MB/s (259–367) | +128.2% | **1221.6 MB/s (1127–1238)** | 1059.6 MB/s (900–1114) | +15.3% | 1.32 (1.57c) / 1.42 (1.68c) | 1.61 (1.66c) / 1.12 (1.16c) | 1.00 / 13.66 ms |
| `anytls` | **1350.3 MB/s (633–1404)** | 701.6 MB/s (690–1041) | +92.5% | **1461.9 MB/s (1408–1493)** | 1712.7 MB/s (1640–1738) | -14.6% | 0.90 (1.32c) / 1.29 (1.89c) | 0.76 (1.29c) / 1.17 (2.00c) | 0.90 / 1.10 ms |
| `tuic` | **32.8 MB/s (27–91)** | 31.5 MB/s (29–34) | +4.2% | **150.2 MB/s (148–151)** | 133.7 MB/s (117–144) | +12.3% | 4.08 (0.61c) / 7.03 (1.05c) | 9.25 (1.22c) / 6.54 (0.86c) | 1.00 / 1.21 ms |
| `http` | **1761.2 MB/s (1414–3148)** | 1499.9 MB/s (1258–3071) | +17.4% | **4476.9 MB/s (3650–4630)** | 4022.0 MB/s (3250–4267) | +11.3% | 0.29 (1.24c) / 0.29 (1.24c) | 0.32 (1.22c) / 0.32 (1.22c) | 0.95 / 1.18 ms |
| `socks` | **1407.7 MB/s (1265–4208)** | 1415.3 MB/s (514–2397) | -0.5% | **4095.9 MB/s (2937–4296)** | 3916.7 MB/s (3217–4063) | +4.6% | 0.22 (0.83c) / 0.34 (1.29c) | 0.10 (0.37c) / 0.44 (1.65c) | 0.97 / 14.84 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.39 / 0.43 ms | 1.05 / 1.08 ms | 11.44 / 1.41 ms |
| `ss-chacha20` | 0.50 / 0.44 ms | 1.36 / 1.11 ms | 12.68 / 1.58 ms |
| `ss-2022` | 5.65 / 12.81 ms | 6.54 / 13.70 ms | 12.35 / 16.11 ms |
| `vless-plain` | 0.35 / 0.44 ms | 0.94 / 1.04 ms | 11.41 / 15.32 ms |
| `vless-tls-vision` | 2.15 / 13.52 ms | 2.85 / 14.31 ms | 14.10 / 26.85 ms |
| `trojan-tls` | 2.42 / 1.62 ms | 3.32 / 2.40 ms | 14.23 / 24.06 ms |
| `hysteria2` | 0.28 / 12.28 ms | 1.15 / 13.70 ms | 11.39 / 16.06 ms |
| `snell-v6` | 10.62 / 0.49 ms | 11.52 / 1.45 ms | 12.36 / 15.47 ms |
| `vmess` | 0.37 / 12.70 ms | 1.00 / 13.66 ms | 11.36 / 16.19 ms |
| `anytls` | 0.24 / 0.34 ms | 0.90 / 1.10 ms | 11.63 / 15.29 ms |
| `tuic` | 0.28 / 0.31 ms | 1.00 / 1.21 ms | 11.65 / 23.78 ms |
| `http` | 0.45 / 0.57 ms | 0.95 / 1.18 ms | 11.50 / 15.93 ms |
| `socks` | 0.64 / 14.25 ms | 0.97 / 14.84 ms | 1.06 / 16.04 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **869.5 MB/s (488–1237)** | 896.9 MB/s (459–1170) | -3.1% | **1280.7 MB/s (1179–1305)** | 1326.8 MB/s (1224–1351) | -3.5% | 1.17 (1.48c) / 1.47 (1.85c) | 1.29 (1.69c) / 1.22 (1.60c) | 1.05 / 1.05 ms |
| `ss-chacha20` | **741.8 MB/s (530–930)** | 690.9 MB/s (660–1114) | +7.4% | **1159.8 MB/s (1085–1196)** | 1183.1 MB/s (1082–1204) | -2.0% | 1.44 (1.65c) / 1.51 (1.74c) | 1.12 (1.31c) / 1.54 (1.79c) | 1.36 / 1.01 ms |
| `ss-2022` | **1143.0 MB/s (947–1300)** | 630.2 MB/s (485–1055) | +81.4% | **2197.4 MB/s (1944–2257)** | 2131.3 MB/s (1491–2138) | +3.1% | 0.64 (1.34c) / 0.78 (1.65c) | 0.71 (1.39c) / 0.76 (1.49c) | 6.54 / 1.17 ms |
| `vless-plain` | **1805.0 MB/s (1705–3913)** | 607.2 MB/s (433–1022) | +197.3% | **4299.7 MB/s (3480–4405)** | 3540.6 MB/s (2755–3842) | +21.4% | 0.17 (0.70c) / 0.15 (0.60c) | 0.37 (1.25c) / 0.27 (0.92c) | 0.94 / 1.02 ms |
| `vless-tls-vision` | **735.8 MB/s (331–1174)** | 519.9 MB/s (491–1219) | +41.5% | **1402.8 MB/s (1350–1427)** | 1367.2 MB/s (1168–1385) | +2.6% | 1.15 (1.60c) / 1.12 (1.57c) | 1.17 (1.55c) / 1.00 (1.32c) | 2.85 / 13.50 ms |
| `trojan-tls` | **1099.9 MB/s (896–1212)** | 800.0 MB/s (745–1289) | +37.5% | **1462.7 MB/s (1338–1499)** | 1397.7 MB/s (1293–1499) | +4.7% | 0.73 (1.06c) / 1.22 (1.76c) | 1.10 (1.53c) / 1.25 (1.74c) | 3.32 / 1.63 ms |
| `hysteria2` | **36.4 MB/s (29–62)** | 49.6 MB/s (37–55) | -26.8% | **151.8 MB/s (150–157)** | 61.6 MB/s (54–65) | +146.5% | 4.39 (0.67c) / 7.45 (1.13c) | 11.50 (0.70c) / 10.28 (0.62c) | 1.15 / 1.14 ms |
| `snell-v6` | **995.7 MB/s (833–1313)** | 547.4 MB/s (514–897) | +81.9% | **2041.9 MB/s (1733–2102)** | 1729.4 MB/s (1563–1835) | +18.1% | 0.54 (1.04c) / 1.17 (2.27c) | 0.83 (1.41c) / 0.98 (1.66c) | 11.52 / 1.22 ms |
| `vmess` | **709.0 MB/s (204–863)** | N/A | N/A | **1221.6 MB/s (1127–1238)** | N/A | N/A | 1.32 (1.57c) / 1.42 (1.68c) | N/A | 1.00 / N/A ms |
| `anytls` | **1350.3 MB/s (633–1404)** | N/A | N/A | **1461.9 MB/s (1408–1493)** | N/A | N/A | 0.90 (1.32c) / 1.29 (1.89c) | N/A | 0.90 / N/A ms |
| `tuic` | **32.8 MB/s (27–91)** | N/A | N/A | **150.2 MB/s (148–151)** | N/A | N/A | 4.08 (0.61c) / 7.03 (1.05c) | N/A | 1.00 / N/A ms |
| `http` | **1761.2 MB/s (1414–3148)** | N/A | N/A | **4476.9 MB/s (3650–4630)** | N/A | N/A | 0.29 (1.24c) / 0.29 (1.24c) | N/A | 0.95 / N/A ms |
| `socks` | **1407.7 MB/s (1265–4208)** | N/A | N/A | **4095.9 MB/s (2937–4296)** | N/A | N/A | 0.22 (0.83c) / 0.34 (1.29c) | N/A | 0.97 / N/A ms |
