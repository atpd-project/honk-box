## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.99 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **2601.7 MB/s (1407–2724)** | 398.1 MB/s (295–635) | +553.6% | **3508.2 MB/s (3255–3830)** | 1428.3 MB/s (1339–1490) | +145.6% ⚠️ | 0.37 (1.30c) / 0.24 (0.87c) | 1.83 (2.60c) / 0.27 (0.38c) | 11.84 / 11.52 ms |
| `ss-chacha20` | **960.3 MB/s (948–1404)** | 456.4 MB/s (229–548) | +110.4% | **1763.5 MB/s (1636–1979)** | 1192.0 MB/s (1117–1203) | +48.0% | 0.71 (1.28c) / 0.68 (1.23c) | 1.95 (2.28c) / 0.61 (0.71c) | 12.22 / 11.81 ms |
| `ss-2022` | **1496.5 MB/s (1476–3182)** | 744.5 MB/s (419–1031) | +101.0% | **4172.5 MB/s (3434–4531)** | 2316.6 MB/s (2171–2503) | +80.1% | 0.32 (1.27c) / 0.27 (1.08c) | 0.90 (2.09c) / 0.17 (0.40c) | 11.89 / 11.68 ms |
| `ss-2022-multi` | **1517.8 MB/s (1440–3077)** | 807.0 MB/s (414–1673) | +88.1% | **3878.9 MB/s (3368–4203)** | 2266.8 MB/s (2122–2386) | +71.1% | 0.32 (1.21c) / 0.32 (1.21c) | 0.95 (2.16c) / 0.17 (0.39c) | 12.68 / 11.43 ms |
| `vless-plain` | **1611.8 MB/s (1578–3388)** | 1015.7 MB/s (740–1475) | +58.7% | **4582.4 MB/s (4002–5186)** | 3767.7 MB/s (3299–3966) | +21.6% | 0.22 (1.00c) / 0.20 (0.89c) | 0.41 (1.54c) / 0.12 (0.45c) | 12.35 / 12.00 ms |
| `vless-tls-vision` | **1438.7 MB/s (1357–2826)** | 753.9 MB/s (412–1027) | +90.8% | **3763.8 MB/s (3260–4074)** | 1476.5 MB/s (1276–1514) | +154.9% | 0.34 (1.24c) / 0.32 (1.15c) | 1.71 (2.45c) / 0.27 (0.38c) | 12.99 / 2.11 ms |
| `trojan-tls` | **1387.3 MB/s (1356–1472)** | 531.1 MB/s (255–710) | +161.2% | **3188.9 MB/s (3069–4035)** | 1485.0 MB/s (1332–1501) | +114.7% | 0.27 (0.92c) / 0.24 (0.84c) | 1.27 (1.83c) / 0.34 (0.49c) | 12.94 / 12.14 ms |
| `hysteria2`¹ | **532.9 MB/s (447–579)** | 444.5 MB/s (407–531) | +19.9% | **561.2 MB/s (535–589)** | 479.4 MB/s (461–485) | +17.1% ⚠️ | 1.69 (0.95c) / 1.83 (1.03c) | 4.32 (2.06c) / 2.05 (0.98c) | 11.31 / 11.97 ms |
| `snell-v6` | **1439.8 MB/s (1364–2917)** | 510.2 MB/s (122–696) | +182.2% | **3381.8 MB/s (2850–3500)** | 1253.2 MB/s (1191–1312) | +169.9% | 0.34 (1.11c) / 0.37 (1.19c) | 2.00 (2.51c) / 0.32 (0.40c) | 11.80 / 1.59 ms |
| `vmess` | **1380.0 MB/s (1182–2479)** | 610.0 MB/s (599–680) | +126.2% | **3059.2 MB/s (2813–3236)** | 1228.5 MB/s (1201–1262) | +149.0% | 0.51 (1.56c) / 0.39 (1.19c) | 1.61 (1.98c) / 0.71 (0.87c) | 11.47 / 1.37 ms |
| `anytls`¹ | **2337.2 MB/s (1244–2786)** | 795.5 MB/s (416–1305) | +193.8% | **3348.7 MB/s (3027–3488)** | 2018.0 MB/s (1545–2184) | +65.9% | 0.39 (1.29c) / 0.44 (1.45c) | 0.98 (1.87c) / 0.49 (0.93c) | 11.38 / 1.19 ms |
| `tuic`¹ | **386.1 MB/s (349–410)** | 345.9 MB/s (333–387) | +11.6% | **460.3 MB/s (445–465)** | 398.6 MB/s (393–414) | +15.5% ⚠️ | 2.03 (0.93c) / 2.88 (1.32c) | 4.93 (1.98c) / 3.12 (1.26c) | 11.55 / 11.51 ms |
| `http` | **1618.6 MB/s (1572–3616)** | 1382.8 MB/s (937–2655) | +17.1% | **4534.1 MB/s (4116–5342)** | 3992.5 MB/s (2976–4287) | +13.6% | 0.20 (0.90c) / 0.15 (0.67c) | 0.37 (1.38c) / 0.10 (0.37c) | 11.89 / 1.05 ms |
| `socks` | **1627.2 MB/s (1579–3674)** | 1584.5 MB/s (1171–2614) | +2.7% | **4481.1 MB/s (4122–5417)** | 4030.5 MB/s (3654–4302) | +11.2% ⚠️ | 0.27 (1.23c) / 0.12 (0.56c) | 0.54 (2.15c) / 0.15 (0.59c) | 6.33 / 11.91 ms |
| `trusttunnel-h2` | **1179.7 MB/s (1166–1247)** | N/A | N/A | **2625.4 MB/s (2248–2793)** | N/A | N/A | 0.68 (1.74c) / 0.39 (0.99c) | N/A | 11.73 / N/A ms |
| `trusttunnel-h3` | **457.8 MB/s (438–530)** | N/A | N/A | **464.3 MB/s (434–485)** | N/A | N/A | 2.90 (1.34c) / 2.12 (0.98c) | N/A | 11.46 / N/A ms |
| `vless-reality-vision` | **1358.1 MB/s (1324–2426)** | 630.9 MB/s (477–996) | +115.3% | **3385.8 MB/s (2685–3526)** | 1420.1 MB/s (1377–1427) | +138.4% | 0.54 (1.71c) / 0.27 (0.85c) | 1.59 (2.24c) / 0.27 (0.38c) | 12.53 / 7.54 ms |
| `naive` | **1201.1 MB/s (1176–2141)** | 813.9 MB/s (647–835) | +47.6% | **1590.9 MB/s (1379–1983)** | 560.4 MB/s (549–576) | +183.9% | 1.05 (1.70c) / 0.54 (0.87c) | 2.71 (1.52c) / 1.61 (0.90c) | 11.72 / 12.51 ms |
| `shadowtls` | **659.3 MB/s (596–686)** | 409.9 MB/s (400–478) | +60.8% | **1167.0 MB/s (1007–1236)** | 738.7 MB/s (694–754) | +58.0% | 1.17 (1.34c) / 1.25 (1.42c) | 2.25 (1.65c) / 1.95 (1.43c) | 13.88 / 13.92 ms |
| `shadowtls-ss2022` | **682.5 MB/s (669–906)** | 814.8 MB/s (625–827) | -16.2% | **1226.5 MB/s (1212–1313)** | 1064.0 MB/s (947–1083) | +15.3% | 0.98 (1.22c) / 1.44 (1.79c) | 1.66 (1.71c) / 1.42 (1.46c) | 13.34 / 13.57 ms |
| `shadowtls-snell-v6` | **678.0 MB/s (664–875)** | 375.0 MB/s (353–434) | +80.8% | **1196.6 MB/s (1151–1237)** | 710.3 MB/s (638–717) | +68.5% | 1.07 (1.29c) / 1.44 (1.73c) | 2.83 (1.96c) / 1.98 (1.37c) | 5.79 / 13.50 ms |
| `shadowtls-vless-plain` | **650.1 MB/s (536–671)** | 481.1 MB/s (471–569) | +35.1% | **914.7 MB/s (809–1061)** | 865.1 MB/s (706–892) | +5.7% | 1.42 (1.28c) / 1.29 (1.17c) | 2.03 (1.67c) / 1.76 (1.45c) | 13.47 / 2.36 ms |
| `shadowtls-vmess` | **814.5 MB/s (577–841)** | 462.2 MB/s (410–487) | +76.2% | **1243.7 MB/s (1159–1368)** | 686.4 MB/s (683–712) | +81.2% | 1.25 (1.57c) / 1.27 (1.60c) | 2.52 (1.74c) / 2.05 (1.42c) | 13.56 / 13.57 ms |
| `shadowtls-trojan` | **679.3 MB/s (645–846)** | 387.2 MB/s (372–401) | +75.4% | **1308.3 MB/s (1131–1382)** | 702.0 MB/s (693–752) | +86.4% | 1.10 (1.38c) / 1.34 (1.69c) | 2.42 (1.73c) / 2.08 (1.48c) | 8.56 / 14.64 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 10.86 / 10.61 ms | 11.84 / 11.52 ms | 13.11 / 12.22 ms |
| `ss-chacha20` | 11.17 / 10.87 ms | 12.22 / 11.81 ms | 12.99 / 12.39 ms |
| `ss-2022` | 10.85 / 10.75 ms | 11.89 / 11.68 ms | 12.29 / 12.42 ms |
| `ss-2022-multi` | 11.56 / 10.42 ms | 12.68 / 11.43 ms | 13.09 / 12.49 ms |
| `vless-plain` | 11.27 / 10.99 ms | 12.35 / 12.00 ms | 12.99 / 12.46 ms |
| `vless-tls-vision` | 11.87 / 1.31 ms | 12.99 / 2.11 ms | 13.78 / 13.07 ms |
| `trojan-tls` | 11.89 / 11.14 ms | 12.94 / 12.14 ms | 13.21 / 13.04 ms |
| `hysteria2` | 10.05 / 10.53 ms | 11.31 / 11.97 ms | 12.14 / 12.90 ms |
| `snell-v6` | 10.83 / 0.61 ms | 11.80 / 1.59 ms | 12.29 / 12.35 ms |
| `vmess` | 10.68 / 0.56 ms | 11.47 / 1.37 ms | 12.52 / 12.48 ms |
| `anytls` | 10.17 / 0.37 ms | 11.38 / 1.19 ms | 12.57 / 12.13 ms |
| `tuic` | 10.29 / 10.22 ms | 11.55 / 11.51 ms | 12.78 / 12.74 ms |
| `http` | 11.22 / 0.64 ms | 11.89 / 1.05 ms | 12.44 / 11.75 ms |
| `socks` | 5.82 / 11.19 ms | 6.33 / 11.91 ms | 12.38 / 12.17 ms |
| `trusttunnel-h2` | 11.12 / N/A ms | 11.73 / N/A ms | 12.30 / N/A ms |
| `trusttunnel-h3` | 10.71 / N/A ms | 11.46 / N/A ms | 12.59 / N/A ms |
| `vless-reality-vision` | 11.68 / 6.69 ms | 12.53 / 7.54 ms | 13.25 / 13.32 ms |
| `naive` | 11.14 / 10.65 ms | 11.72 / 12.51 ms | 12.55 / 13.08 ms |
| `shadowtls` | 12.70 / 12.53 ms | 13.88 / 13.92 ms | 14.58 / 14.59 ms |
| `shadowtls-ss2022` | 12.28 / 12.44 ms | 13.34 / 13.57 ms | 18.15 / 14.35 ms |
| `shadowtls-snell-v6` | 3.56 / 12.18 ms | 5.79 / 13.50 ms | 14.80 / 14.22 ms |
| `shadowtls-vless-plain` | 12.41 / 1.50 ms | 13.47 / 2.36 ms | 14.60 / 13.81 ms |
| `shadowtls-vmess` | 12.46 / 12.27 ms | 13.56 / 13.57 ms | 15.09 / 14.35 ms |
| `shadowtls-trojan` | 7.71 / 13.67 ms | 8.56 / 14.64 ms | 15.34 / 15.41 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **2601.7 MB/s (1407–2724)** | 756.0 MB/s (365–899) | +244.1% | **3508.2 MB/s (3255–3830)** | 2422.7 MB/s (2386–2560) | +44.8% ⚠️ | 0.37 (1.30c) / 0.24 (0.87c) | 0.93 (2.27c) / 0.29 (0.72c) | 11.84 / 11.64 ms |
| `ss-chacha20` | **960.3 MB/s (948–1404)** | 1177.1 MB/s (894–1214) | -18.4% | **1763.5 MB/s (1636–1979)** | 2019.4 MB/s (1954–2103) | -12.7% | 0.71 (1.28c) / 0.68 (1.23c) | 0.88 (1.77c) / 0.76 (1.53c) | 12.22 / 11.74 ms |
| `ss-2022` | **1496.5 MB/s (1476–3182)** | 901.4 MB/s (307–1239) | +66.0% | **4172.5 MB/s (3434–4531)** | 2796.0 MB/s (2487–2883) | +49.2% | 0.32 (1.27c) / 0.27 (1.08c) | 0.68 (1.87c) / 0.20 (0.54c) | 11.89 / 1.19 ms |
| `ss-2022-multi` | **1517.8 MB/s (1440–3077)** | 728.3 MB/s (610–1779) | +108.4% | **3878.9 MB/s (3368–4203)** | 2805.1 MB/s (2440–2848) | +38.3% | 0.32 (1.21c) / 0.32 (1.21c) | 0.73 (2.00c) / 0.20 (0.53c) | 12.68 / 11.87 ms |
| `vless-plain` | **1611.8 MB/s (1578–3388)** | 1537.8 MB/s (1491–2991) | +4.8% | **4582.4 MB/s (4002–5186)** | 4654.8 MB/s (3625–5010) | -1.6% | 0.22 (1.00c) / 0.20 (0.89c) | 0.29 (1.25c) / 0.20 (0.83c) | 12.35 / 11.91 ms |
| `vless-tls-vision` | **1438.7 MB/s (1357–2826)** | 660.5 MB/s (467–1121) | +117.8% | **3763.8 MB/s (3260–4074)** | 2437.2 MB/s (2059–2467) | +54.4% | 0.34 (1.24c) / 0.32 (1.15c) | 0.95 (2.23c) / 0.34 (0.80c) | 12.99 / 2.04 ms |
| `trojan-tls` | **1387.3 MB/s (1356–1472)** | 707.5 MB/s (284–1143) | +96.1% | **3188.9 MB/s (3069–4035)** | 2483.2 MB/s (2426–2679) | +28.4% ⚠️ | 0.27 (0.92c) / 0.24 (0.84c) | 0.90 (2.27c) / 0.29 (0.73c) | 12.94 / 12.94 ms |
| `hysteria2`¹ | **532.9 MB/s (447–579)** | 445.1 MB/s (432–513) | +19.7% | **561.2 MB/s (535–589)** | 352.1 MB/s (346–361) | +59.4% | 1.69 (0.95c) / 1.83 (1.03c) | 4.37 (1.54c) / 2.47 (0.87c) | 11.31 / 11.10 ms |
| `snell-v6` | **1439.8 MB/s (1364–2917)** | 661.7 MB/s (484–1120) | +117.6% | **3381.8 MB/s (2850–3500)** | 2248.7 MB/s (2044–2410) | +50.4% | 0.34 (1.11c) / 0.37 (1.19c) | 0.88 (1.97c) / 0.34 (0.77c) | 11.80 / 11.90 ms |
| `vmess` | **1380.0 MB/s (1182–2479)** | N/A | N/A | **3059.2 MB/s (2813–3236)** | N/A | N/A | 0.51 (1.56c) / 0.39 (1.19c) | N/A | 11.47 / N/A ms |
| `anytls`¹ | **2337.2 MB/s (1244–2786)** | N/A | N/A | **3348.7 MB/s (3027–3488)** | N/A | N/A | 0.39 (1.29c) / 0.44 (1.45c) | N/A | 11.38 / N/A ms |
| `tuic`¹ | **386.1 MB/s (349–410)** | N/A | N/A | **460.3 MB/s (445–465)** | N/A | N/A | 2.03 (0.93c) / 2.88 (1.32c) | N/A | 11.55 / N/A ms |
| `http` | **1618.6 MB/s (1572–3616)** | N/A | N/A | **4534.1 MB/s (4116–5342)** | N/A | N/A | 0.20 (0.90c) / 0.15 (0.67c) | N/A | 11.89 / N/A ms |
| `socks` | **1627.2 MB/s (1579–3674)** | N/A | N/A | **4481.1 MB/s (4122–5417)** | N/A | N/A | 0.27 (1.23c) / 0.12 (0.56c) | N/A | 6.33 / N/A ms |
| `trusttunnel-h2` | **1179.7 MB/s (1166–1247)** | N/A | N/A | **2625.4 MB/s (2248–2793)** | N/A | N/A | 0.68 (1.74c) / 0.39 (0.99c) | N/A | 11.73 / N/A ms |
| `trusttunnel-h3` | **457.8 MB/s (438–530)** | N/A | N/A | **464.3 MB/s (434–485)** | N/A | N/A | 2.90 (1.34c) / 2.12 (0.98c) | N/A | 11.46 / N/A ms |
| `vless-reality-vision` | **1358.1 MB/s (1324–2426)** | N/A | N/A | **3385.8 MB/s (2685–3526)** | N/A | N/A | 0.54 (1.71c) / 0.27 (0.85c) | N/A | 12.53 / N/A ms |
| `naive` | **1201.1 MB/s (1176–2141)** | N/A | N/A | **1590.9 MB/s (1379–1983)** | N/A | N/A | 1.05 (1.70c) / 0.54 (0.87c) | N/A | 11.72 / N/A ms |
| `shadowtls` | **659.3 MB/s (596–686)** | N/A | N/A | **1167.0 MB/s (1007–1236)** | N/A | N/A | 1.17 (1.34c) / 1.25 (1.42c) | N/A | 13.88 / N/A ms |
| `shadowtls-ss2022` | **682.5 MB/s (669–906)** | N/A | N/A | **1226.5 MB/s (1212–1313)** | N/A | N/A | 0.98 (1.22c) / 1.44 (1.79c) | N/A | 13.34 / N/A ms |
| `shadowtls-snell-v6` | **678.0 MB/s (664–875)** | N/A | N/A | **1196.6 MB/s (1151–1237)** | N/A | N/A | 1.07 (1.29c) / 1.44 (1.73c) | N/A | 5.79 / N/A ms |
| `shadowtls-vless-plain` | **650.1 MB/s (536–671)** | N/A | N/A | **914.7 MB/s (809–1061)** | N/A | N/A | 1.42 (1.28c) / 1.29 (1.17c) | N/A | 13.47 / N/A ms |
| `shadowtls-vmess` | **814.5 MB/s (577–841)** | N/A | N/A | **1243.7 MB/s (1159–1368)** | N/A | N/A | 1.25 (1.57c) / 1.27 (1.60c) | N/A | 13.56 / N/A ms |
| `shadowtls-trojan` | **679.3 MB/s (645–846)** | N/A | N/A | **1308.3 MB/s (1131–1382)** | N/A | N/A | 1.10 (1.38c) / 1.34 (1.69c) | N/A | 8.56 / N/A ms |
