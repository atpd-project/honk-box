## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.96 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

### 1. Functional E2E Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `mixed-http` | **PASS** | HTTP proxy verified |
| `mixed-socks5` | **PASS** | 64 KiB SHA-256 verified |
| `ss-aes256` | **PASS** | 64 KiB SHA-256 verified |
| `routing-block` | **PASS** | blocked.invalid rejected |
| `ss-chacha20` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022-multi` | **PASS** | 64 KiB SHA-256 verified |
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
| `trusttunnel-h2` | **PASS** | 64 KiB SHA-256 verified |
| `trusttunnel-h3` | **PASS** | 64 KiB SHA-256 verified |
| `vless-reality-vision` | **PASS** | 64 KiB SHA-256 verified |
| `naive` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-ss2022` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-snell-v6` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-vless-plain` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-vmess` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-trojan` | **PASS** | 64 KiB SHA-256 verified |

### 2. Windows Client Speed Comparison (`honk.exe` vs `sing-box.exe` client, `shared honk.exe backend`)

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. `¹` = already verified leading on 12-core real hardware / decoupled WSL2 server; tracked for reference only (not a primary 4-vCPU CI gate). Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1415.2 MB/s (1323–2506)** | 553.6 MB/s (138–724) | +155.6% | **3345.6 MB/s (3193–3509)** | 1298.0 MB/s (1248–1334) | +157.8% ⚠️ | 0.32 (1.07c) / 0.24 (0.82c) | 2.08 (2.67c) / 0.32 (0.41c) | 10.98 / 12.23 ms |
| `ss-chacha20` | **976.5 MB/s (951–1449)** | 555.0 MB/s (427–635) | +76.0% | **2059.6 MB/s (1648–2172)** | 1148.0 MB/s (1063–1200) | +79.4% | 0.83 (1.64c) / 0.66 (1.30c) | 1.95 (2.21c) / 0.64 (0.72c) | 11.14 / 11.95 ms |
| `ss-2022` | **1595.4 MB/s (1483–3136)** | 805.8 MB/s (543–1023) | +98.0% | **3538.4 MB/s (3455–3670)** | 2079.8 MB/s (1864–2308) | +70.1% ⚠️ | 0.32 (1.13c) / 0.20 (0.69c) | 0.98 (2.04c) / 0.34 (0.71c) | 11.56 / 1.61 ms |
| `ss-2022-multi` | **1574.4 MB/s (1475–3065)** | 995.8 MB/s (459–1496) | +58.1% | **3758.6 MB/s (3281–4384)** | 2303.3 MB/s (1876–2375) | +63.2% ⚠️ | 0.27 (1.00c) / 0.22 (0.82c) | 0.83 (1.84c) / 0.34 (0.76c) | 12.30 / 6.47 ms |
| `vless-plain` | **1602.7 MB/s (1584–1702)** | 1454.3 MB/s (1136–2368) | +10.2% | **4710.9 MB/s (3851–5261)** | 3940.6 MB/s (3688–4097) | +19.5% | 0.29 (1.30c) / 0.12 (0.54c) | 0.41 (1.61c) / 0.12 (0.47c) | 11.73 / 12.03 ms |
| `vless-tls-vision` | **1418.6 MB/s (1358–1506)** | 702.0 MB/s (527–920) | +102.1% | **3782.7 MB/s (3446–4098)** | 1408.1 MB/s (1205–1417) | +168.6% ⚠️ | 0.24 (0.91c) / 0.24 (0.91c) | 1.73 (2.36c) / 0.22 (0.30c) | 13.02 / 7.78 ms |
| `trojan-tls` | **1433.4 MB/s (1386–1478)** | 298.3 MB/s (184–639) | +380.5% | **3824.7 MB/s (3539–3959)** | 1375.3 MB/s (1329–1389) | +178.1% | 0.49 (1.84c) / 0.24 (0.92c) | 1.73 (2.36c) / 0.27 (0.37c) | 12.16 / 12.61 ms |
| `hysteria2`¹ | **448.4 MB/s (406–579)** | 433.7 MB/s (375–436) | +3.4% | **498.9 MB/s (470–546)** | 440.7 MB/s (437–444) | +13.2% ⚠️ | 1.85 (0.93c) / 2.00 (1.01c) | 5.22 (2.30c) / 2.37 (1.04c) | 11.94 / 1.25 ms |
| `snell-v6` | **1462.4 MB/s (1435–2763)** | 338.2 MB/s (220–484) | +332.4% | **3085.4 MB/s (2576–3406)** | 1222.2 MB/s (1139–1233) | +152.4% ⚠️ | 0.34 (1.05c) / 0.29 (0.90c) | 1.85 (2.23c) / 0.41 (0.50c) | 12.57 / 1.51 ms |
| `vmess` | **1375.9 MB/s (1302–2127)** | 638.2 MB/s (555–729) | +115.6% | **3086.6 MB/s (2997–3108)** | 1158.7 MB/s (1090–1177) | +166.4% | 0.49 (1.50c) / 0.46 (1.43c) | 2.25 (2.57c) / 0.34 (0.39c) | 11.97 / 1.17 ms |
| `anytls`¹ | **1241.0 MB/s (1150–2279)** | 726.1 MB/s (402–956) | +70.9% | **3052.4 MB/s (2906–3278)** | 1738.8 MB/s (1570–2067) | +75.5% | 0.54 (1.64c) / 0.34 (1.04c) | 1.17 (2.07c) / 0.37 (0.65c) | 1.28 / 6.17 ms |
| `tuic`¹ | **334.9 MB/s (312–366)** | 313.2 MB/s (279–318) | +6.9% | **408.1 MB/s (397–422)** | 339.2 MB/s (335–371) | +20.3% ⚠️ | 2.17 (0.89c) / 2.95 (1.21c) | 5.44 (1.90c) / 3.78 (1.32c) | 11.46 / 1.10 ms |
| `http` | **1590.7 MB/s (1512–1634)** | 1364.7 MB/s (876–3101) | +16.6% | **4526.4 MB/s (3888–4678)** | 4062.8 MB/s (2297–4138) | +11.4% | 0.20 (0.84c) / 0.15 (0.63c) | 0.24 (0.84c) / 0.24 (0.84c) | 12.10 / 1.34 ms |
| `socks` | **1603.7 MB/s (1573–3393)** | 1294.2 MB/s (896–1567) | +23.9% | **4000.6 MB/s (3624–4992)** | 3993.3 MB/s (2778–4121) | +0.2% ⚠️ | 0.22 (0.91c) / 0.15 (0.61c) | 0.56 (2.06c) / 0.12 (0.45c) | 11.62 / 12.17 ms |
| `trusttunnel-h2` | **1211.7 MB/s (1123–1907)** | N/A | N/A | **2459.9 MB/s (2202–2559)** | N/A | N/A | 0.68 (1.65c) / 0.41 (1.00c) | N/A | 11.65 / N/A ms |
| `trusttunnel-h3` | **411.4 MB/s (322–434)** | N/A | N/A | **387.9 MB/s (373–398)** | N/A | N/A | 3.91 (1.51c) / 2.59 (1.00c) | N/A | 11.63 / N/A ms |
| `vless-reality-vision` | **1328.2 MB/s (1247–2315)** | 661.7 MB/s (384–927) | +100.7% | **3242.0 MB/s (2611–3319)** | 1353.6 MB/s (1272–1424) | +139.5% ⚠️ | 0.41 (1.28c) / 0.27 (0.83c) | 2.05 (2.77c) / 0.24 (0.33c) | 12.74 / 13.16 ms |
| `naive` | **1077.3 MB/s (1040–1694)** | 692.2 MB/s (581–745) | +55.6% | **1462.5 MB/s (1220–1999)** | 565.3 MB/s (531–574) | +158.7% | 0.78 (1.17c) / 0.71 (1.06c) | 2.56 (1.44c) / 1.81 (1.01c) | 11.80 / 12.21 ms |
| `shadowtls` | **640.9 MB/s (599–813)** | 375.7 MB/s (347–412) | +70.6% | **1294.0 MB/s (1191–1353)** | 710.8 MB/s (652–742) | +82.1% | 1.05 (1.35c) / 1.37 (1.76c) | 2.78 (1.96c) / 1.81 (1.27c) | 12.99 / 14.23 ms |
| `shadowtls-ss2022` | **649.7 MB/s (634–827)** | 556.5 MB/s (451–798) | +16.7% | **1188.1 MB/s (1099–1261)** | 1021.3 MB/s (967–1058) | +16.3% | 1.07 (1.28c) / 1.54 (1.83c) | 1.59 (1.61c) / 1.61 (1.63c) | 13.13 / 13.26 ms |
| `shadowtls-snell-v6` | **631.0 MB/s (564–645)** | 360.7 MB/s (315–430) | +74.9% | **1235.7 MB/s (1159–1329)** | 666.8 MB/s (648–686) | +85.3% | 1.05 (1.29c) / 1.47 (1.81c) | 2.78 (1.86c) / 1.93 (1.29c) | 2.88 / 14.04 ms |
| `shadowtls-vless-plain` | **524.0 MB/s (516–623)** | 456.0 MB/s (430–544) | +14.9% | **913.9 MB/s (839–1004)** | 826.6 MB/s (718–842) | +10.6% | 1.51 (1.40c) / 1.49 (1.38c) | 2.25 (1.81c) / 1.49 (1.20c) | 13.32 / 8.58 ms |
| `shadowtls-vmess` | **615.0 MB/s (586–786)** | 440.1 MB/s (383–448) | +39.8% | **1200.6 MB/s (1107–1308)** | 657.3 MB/s (623–674) | +82.6% | 1.20 (1.44c) / 1.51 (1.82c) | 2.88 (1.88c) / 1.88 (1.23c) | 13.68 / 13.38 ms |
| `shadowtls-trojan` | **639.9 MB/s (634–650)** | 403.6 MB/s (341–455) | +58.6% | **1211.0 MB/s (1184–1254)** | 693.8 MB/s (689–720) | +74.5% | 1.07 (1.30c) / 1.25 (1.51c) | 2.71 (1.89c) / 1.93 (1.35c) | 13.97 / 14.72 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 10.07 / 11.14 ms | 10.98 / 12.23 ms | 11.99 / 12.71 ms |
| `ss-chacha20` | 10.11 / 10.84 ms | 11.14 / 11.95 ms | 12.97 / 12.34 ms |
| `ss-2022` | 10.65 / 0.76 ms | 11.56 / 1.61 ms | 12.49 / 12.82 ms |
| `ss-2022-multi` | 11.17 / 5.60 ms | 12.30 / 6.47 ms | 12.87 / 12.32 ms |
| `vless-plain` | 10.74 / 10.99 ms | 11.73 / 12.03 ms | 12.34 / 12.61 ms |
| `vless-tls-vision` | 12.01 / 6.71 ms | 13.02 / 7.78 ms | 13.72 / 13.52 ms |
| `trojan-tls` | 11.12 / 11.57 ms | 12.16 / 12.61 ms | 13.89 / 13.77 ms |
| `hysteria2` | 10.38 / 0.38 ms | 11.94 / 1.25 ms | 12.94 / 11.65 ms |
| `snell-v6` | 11.47 / 0.56 ms | 12.57 / 1.51 ms | 13.22 / 12.27 ms |
| `vmess` | 10.84 / 0.47 ms | 11.97 / 1.17 ms | 13.02 / 11.86 ms |
| `anytls` | 0.43 / 5.28 ms | 1.28 / 6.17 ms | 12.97 / 12.12 ms |
| `tuic` | 10.01 / 0.31 ms | 11.46 / 1.10 ms | 12.46 / 11.58 ms |
| `http` | 11.32 / 0.80 ms | 12.10 / 1.34 ms | 13.04 / 12.62 ms |
| `socks` | 10.92 / 11.41 ms | 11.62 / 12.17 ms | 12.64 / 12.52 ms |
| `trusttunnel-h2` | 11.07 / N/A ms | 11.65 / N/A ms | 12.92 / N/A ms |
| `trusttunnel-h3` | 10.89 / N/A ms | 11.63 / N/A ms | 12.33 / N/A ms |
| `vless-reality-vision` | 11.74 / 12.05 ms | 12.74 / 13.16 ms | 13.37 / 13.84 ms |
| `naive` | 11.14 / 10.43 ms | 11.80 / 12.21 ms | 12.93 / 13.21 ms |
| `shadowtls` | 11.92 / 12.81 ms | 12.99 / 14.23 ms | 14.63 / 14.65 ms |
| `shadowtls-ss2022` | 12.14 / 12.17 ms | 13.13 / 13.26 ms | 14.13 / 14.26 ms |
| `shadowtls-snell-v6` | 1.82 / 12.53 ms | 2.88 / 14.04 ms | 14.86 / 14.78 ms |
| `shadowtls-vless-plain` | 12.08 / 7.32 ms | 13.32 / 8.58 ms | 14.90 / 14.42 ms |
| `shadowtls-vmess` | 12.44 / 12.06 ms | 13.68 / 13.38 ms | 14.95 / 14.56 ms |
| `shadowtls-trojan` | 13.00 / 13.72 ms | 13.97 / 14.72 ms | 15.47 / 15.57 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1415.2 MB/s (1323–2506)** | 854.8 MB/s (459–1520) | +65.6% | **3345.6 MB/s (3193–3509)** | 2258.4 MB/s (2113–2515) | +48.1% ⚠️ | 0.32 (1.07c) / 0.24 (0.82c) | 0.93 (2.14c) / 0.24 (0.56c) | 10.98 / 11.85 ms |
| `ss-chacha20` | **976.5 MB/s (951–1449)** | 817.2 MB/s (546–825) | +19.5% | **2059.6 MB/s (1648–2172)** | 1889.8 MB/s (1657–2030) | +9.0% | 0.83 (1.64c) / 0.66 (1.30c) | 0.93 (1.73c) / 0.73 (1.36c) | 11.14 / 11.94 ms |
| `ss-2022` | **1595.4 MB/s (1483–3136)** | 1162.5 MB/s (496–1717) | +37.2% | **3538.4 MB/s (3455–3670)** | 2823.3 MB/s (2629–2866) | +25.3% | 0.32 (1.13c) / 0.20 (0.69c) | 0.64 (1.76c) / 0.20 (0.54c) | 11.56 / 11.79 ms |
| `ss-2022-multi` | **1574.4 MB/s (1475–3065)** | 1086.3 MB/s (579–1898) | +44.9% | **3758.6 MB/s (3281–4384)** | 2706.4 MB/s (2282–2749) | +38.9% ⚠️ | 0.27 (1.00c) / 0.22 (0.82c) | 0.76 (1.98c) / 0.34 (0.89c) | 12.30 / 12.00 ms |
| `vless-plain` | **1602.7 MB/s (1584–1702)** | 2058.5 MB/s (1101–2651) | -22.1% | **4710.9 MB/s (3851–5261)** | 4115.6 MB/s (3539–4366) | +14.5% | 0.29 (1.30c) / 0.12 (0.54c) | 0.27 (1.06c) / 0.17 (0.68c) | 11.73 / 11.96 ms |
| `vless-tls-vision` | **1418.6 MB/s (1358–1506)** | 974.2 MB/s (846–1007) | +45.6% | **3782.7 MB/s (3446–4098)** | 2276.5 MB/s (2149–2395) | +66.2% ⚠️ | 0.24 (0.91c) / 0.24 (0.91c) | 0.93 (2.09c) / 0.24 (0.55c) | 13.02 / 12.15 ms |
| `trojan-tls` | **1433.4 MB/s (1386–1478)** | 726.8 MB/s (463–855) | +97.2% | **3824.7 MB/s (3539–3959)** | 2399.2 MB/s (2101–2574) | +59.4% | 0.49 (1.84c) / 0.24 (0.92c) | 0.73 (1.73c) / 0.29 (0.69c) | 12.16 / 12.95 ms |
| `hysteria2`¹ | **448.4 MB/s (406–579)** | 394.7 MB/s (372–418) | +13.6% | **498.9 MB/s (470–546)** | 324.3 MB/s (300–335) | +53.9% | 1.85 (0.93c) / 2.00 (1.01c) | 4.52 (1.43c) / 2.86 (0.90c) | 11.94 / 10.88 ms |
| `snell-v6` | **1462.4 MB/s (1435–2763)** | 655.3 MB/s (402–820) | +123.2% | **3085.4 MB/s (2576–3406)** | 2241.5 MB/s (2199–2276) | +37.6% ⚠️ | 0.34 (1.05c) / 0.29 (0.90c) | 0.98 (2.18c) / 0.34 (0.76c) | 12.57 / 11.86 ms |
| `vmess` | **1375.9 MB/s (1302–2127)** | N/A | N/A | **3086.6 MB/s (2997–3108)** | N/A | N/A | 0.49 (1.50c) / 0.46 (1.43c) | N/A | 11.97 / N/A ms |
| `anytls`¹ | **1241.0 MB/s (1150–2279)** | N/A | N/A | **3052.4 MB/s (2906–3278)** | N/A | N/A | 0.54 (1.64c) / 0.34 (1.04c) | N/A | 1.28 / N/A ms |
| `tuic`¹ | **334.9 MB/s (312–366)** | N/A | N/A | **408.1 MB/s (397–422)** | N/A | N/A | 2.17 (0.89c) / 2.95 (1.21c) | N/A | 11.46 / N/A ms |
| `http` | **1590.7 MB/s (1512–1634)** | N/A | N/A | **4526.4 MB/s (3888–4678)** | N/A | N/A | 0.20 (0.84c) / 0.15 (0.63c) | N/A | 12.10 / N/A ms |
| `socks` | **1603.7 MB/s (1573–3393)** | N/A | N/A | **4000.6 MB/s (3624–4992)** | N/A | N/A | 0.22 (0.91c) / 0.15 (0.61c) | N/A | 11.62 / N/A ms |
| `trusttunnel-h2` | **1211.7 MB/s (1123–1907)** | N/A | N/A | **2459.9 MB/s (2202–2559)** | N/A | N/A | 0.68 (1.65c) / 0.41 (1.00c) | N/A | 11.65 / N/A ms |
| `trusttunnel-h3` | **411.4 MB/s (322–434)** | N/A | N/A | **387.9 MB/s (373–398)** | N/A | N/A | 3.91 (1.51c) / 2.59 (1.00c) | N/A | 11.63 / N/A ms |
| `vless-reality-vision` | **1328.2 MB/s (1247–2315)** | N/A | N/A | **3242.0 MB/s (2611–3319)** | N/A | N/A | 0.41 (1.28c) / 0.27 (0.83c) | N/A | 12.74 / N/A ms |
| `naive` | **1077.3 MB/s (1040–1694)** | N/A | N/A | **1462.5 MB/s (1220–1999)** | N/A | N/A | 0.78 (1.17c) / 0.71 (1.06c) | N/A | 11.80 / N/A ms |
| `shadowtls` | **640.9 MB/s (599–813)** | N/A | N/A | **1294.0 MB/s (1191–1353)** | N/A | N/A | 1.05 (1.35c) / 1.37 (1.76c) | N/A | 12.99 / N/A ms |
| `shadowtls-ss2022` | **649.7 MB/s (634–827)** | N/A | N/A | **1188.1 MB/s (1099–1261)** | N/A | N/A | 1.07 (1.28c) / 1.54 (1.83c) | N/A | 13.13 / N/A ms |
| `shadowtls-snell-v6` | **631.0 MB/s (564–645)** | N/A | N/A | **1235.7 MB/s (1159–1329)** | N/A | N/A | 1.05 (1.29c) / 1.47 (1.81c) | N/A | 2.88 / N/A ms |
| `shadowtls-vless-plain` | **524.0 MB/s (516–623)** | N/A | N/A | **913.9 MB/s (839–1004)** | N/A | N/A | 1.51 (1.40c) / 1.49 (1.38c) | N/A | 13.32 / N/A ms |
| `shadowtls-vmess` | **615.0 MB/s (586–786)** | N/A | N/A | **1200.6 MB/s (1107–1308)** | N/A | N/A | 1.20 (1.44c) / 1.51 (1.82c) | N/A | 13.68 / N/A ms |
| `shadowtls-trojan` | **639.9 MB/s (634–650)** | N/A | N/A | **1211.0 MB/s (1184–1254)** | N/A | N/A | 1.07 (1.30c) / 1.25 (1.51c) | N/A | 13.97 / N/A ms |
