## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `31.36 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **3074.1 MB/s (1531–3170)** | 624.0 MB/s (254–953) | +392.7% | **3884.8 MB/s (3459–4066)** | 1499.2 MB/s (1279–1532) | +159.1% | 0.34 (1.30c) / 0.24 (0.93c) | 1.59 (2.29c) / 0.27 (0.39c) | 5.37 / 0.99 ms |
| `ss-chacha20` | **1098.3 MB/s (1090–1696)** | 652.7 MB/s (559–767) | +68.3% | **2132.9 MB/s (1978–2413)** | 1229.2 MB/s (1100–1274) | +73.5% | 0.56 (1.22c) / 0.64 (1.37c) | 1.98 (2.35c) / 0.41 (0.49c) | 0.82 / 1.06 ms |
| `ss-2022` | **1678.2 MB/s (1629–3368)** | 1632.8 MB/s (1156–1786) | +2.8% | **4668.8 MB/s (3580–4926)** | 2457.2 MB/s (2234–2736) | +90.0% | 0.32 (1.41c) / 0.20 (0.86c) | 0.81 (1.99c) / 0.24 (0.60c) | 0.82 / 0.99 ms |
| `ss-2022-multi` | **1576.6 MB/s (1521–3377)** | 1169.6 MB/s (869–1426) | +34.8% | **4236.3 MB/s (3858–4994)** | 2564.7 MB/s (2059–2824) | +65.2% | 0.27 (1.15c) / 0.24 (1.04c) | 0.78 (1.93c) / 0.20 (0.48c) | 0.86 / 1.00 ms |
| `vless-plain` | **1754.8 MB/s (1715–4345)** | 2793.0 MB/s (896–3554) | -37.2% | **4966.9 MB/s (4348–5682)** | 4426.9 MB/s (3098–4554) | +12.2% | 0.27 (1.32c) / 0.12 (0.60c) | 0.29 (1.20c) / 0.12 (0.50c) | 5.39 / 1.04 ms |
| `vless-tls-vision` | **1635.4 MB/s (1565–3149)** | 795.3 MB/s (412–1061) | +105.6% | **4115.8 MB/s (3510–4739)** | 1466.7 MB/s (1415–1571) | +180.6% | 0.29 (1.21c) / 0.24 (1.01c) | 1.56 (2.32c) / 0.17 (0.25c) | 10.97 / 1.66 ms |
| `trojan-tls` | **1545.7 MB/s (1507–3395)** | 794.9 MB/s (201–1074) | +94.5% | **3862.6 MB/s (3423–4323)** | 1525.8 MB/s (1448–1560) | +153.1% | 0.24 (0.93c) / 0.34 (1.30c) | 1.59 (2.39c) / 0.29 (0.44c) | 1.32 / 1.71 ms |
| `hysteria2`¹ | **533.5 MB/s (476–620)** | 514.1 MB/s (466–529) | +3.8% | **548.3 MB/s (525–570)** | 518.3 MB/s (501–532) | +5.8% | 1.76 (0.95c) / 1.93 (1.05c) | 2.78 (1.44c) / 2.12 (1.10c) | 0.88 / 1.08 ms |
| `snell-v6` | **1549.9 MB/s (1406–1603)** | 897.2 MB/s (873–908) | +72.7% | **3398.2 MB/s (3354–3752)** | 1361.1 MB/s (1268–1402) | +149.7% | 0.32 (1.11c) / 0.34 (1.20c) | 1.64 (2.21c) / 0.37 (0.49c) | 0.91 / 1.20 ms |
| `vmess` | **1471.7 MB/s (1321–2732)** | 785.2 MB/s (598–803) | +87.4% | **3418.9 MB/s (3312–3606)** | 1258.7 MB/s (1135–1324) | +171.6% | 0.44 (1.50c) / 0.34 (1.17c) | 1.64 (2.03c) / 0.32 (0.39c) | 0.89 / 1.19 ms |
| `anytls`¹ | **1553.3 MB/s (1488–3234)** | 731.2 MB/s (426–1134) | +112.4% | **2596.5 MB/s (2311–3685)** | 2070.6 MB/s (1967–2379) | +25.4% | 0.44 (1.20c) / 0.39 (1.07c) | 0.98 (2.09c) / 0.37 (0.78c) | 0.75 / 10.68 ms |
| `tuic`¹ | **413.9 MB/s (346–448)** | 357.0 MB/s (324–367) | +15.9% | **499.1 MB/s (468–528)** | 408.4 MB/s (398–428) | +22.2% ⚠️ | 1.83 (0.91c) / 2.39 (1.18c) | 4.76 (1.95c) / 3.00 (1.23c) | 0.87 / 0.95 ms |
| `http` | **1877.8 MB/s (1713–4317)** | 2450.6 MB/s (1309–4000) | -23.4% | **4962.1 MB/s (4650–5539)** | 4520.3 MB/s (3671–4679) | +9.8% ⚠️ | 0.24 (1.24c) / 0.17 (0.86c) | 0.46 (1.98c) / 0.24 (1.04c) | 1.61 / 0.92 ms |
| `socks` | **1810.8 MB/s (1786–4393)** | 2362.6 MB/s (1307–3081) | -23.4% | **5102.4 MB/s (4195–5948)** | 4376.1 MB/s (3462–4613) | +16.6% | 0.22 (1.12c) / 0.12 (0.62c) | 0.34 (1.43c) / 0.15 (0.61c) | 5.38 / 0.93 ms |
| `trusttunnel-h2` | **1260.7 MB/s (1208–2103)** | N/A | N/A | **2840.1 MB/s (2477–2877)** | N/A | N/A | 0.61 (1.69c) / 0.44 (1.21c) | N/A | 5.34 / N/A ms |
| `trusttunnel-h3` | **458.6 MB/s (407–503)** | N/A | N/A | **329.6 MB/s (319–341)** | N/A | N/A | 5.08 (1.68c) / 2.49 (0.82c) | N/A | 0.89 / N/A ms |
| `vless-reality-vision` | **1455.1 MB/s (1353–2741)** | 737.9 MB/s (386–976) | +97.2% | **3627.9 MB/s (3228–3963)** | 1572.2 MB/s (1493–1579) | +130.8% | 0.41 (1.49c) / 0.24 (0.87c) | 1.76 (2.71c) / 0.15 (0.23c) | 1.48 / 1.82 ms |
| `naive` | **1398.8 MB/s (1310–2223)** | 872.8 MB/s (687–900) | +60.3% | **2849.4 MB/s (2757–3242)** | 693.3 MB/s (649–724) | +311.0% ⚠️ | 0.64 (1.87c) / 0.49 (1.44c) | 2.25 (1.55c) / 1.29 (0.89c) | 0.87 / 1.24 ms |
| `shadowtls` | **895.9 MB/s (716–913)** | 521.2 MB/s (503–529) | +71.9% | **1428.6 MB/s (1223–1501)** | 805.4 MB/s (749–814) | +77.4% | 0.83 (1.14c) / 1.27 (1.74c) | 2.44 (1.94c) / 1.61 (1.28c) | 1.96 / 2.25 ms |
| `shadowtls-ss2022` | **924.2 MB/s (716–964)** | 751.8 MB/s (597–852) | +22.9% | **1425.3 MB/s (1383–1575)** | 1125.1 MB/s (1095–1142) | +26.7% | 0.95 (1.37c) / 1.20 (1.73c) | 1.69 (1.89c) / 1.44 (1.61c) | 1.96 / 2.12 ms |
| `shadowtls-snell-v6` | **893.6 MB/s (701–896)** | 413.6 MB/s (357–489) | +116.0% | **1228.3 MB/s (1144–1311)** | 756.3 MB/s (723–785) | +62.4% | 1.00 (1.23c) / 1.56 (1.92c) | 2.52 (1.90c) / 1.85 (1.40c) | 12.48 / 2.42 ms |
| `shadowtls-vless-plain` | **559.1 MB/s (542–699)** | 594.1 MB/s (509–615) | -5.9% | **871.9 MB/s (769–952)** | 886.6 MB/s (863–926) | -1.7% | 1.56 (1.36c) / 1.29 (1.12c) | 2.03 (1.81c) / 1.44 (1.29c) | 2.00 / 2.18 ms |
| `shadowtls-vmess` | **792.8 MB/s (617–902)** | 495.4 MB/s (425–516) | +60.0% | **1332.8 MB/s (1177–1468)** | 726.8 MB/s (688–741) | +83.4% | 1.05 (1.36c) / 1.44 (1.87c) | 2.71 (1.95c) / 1.78 (1.29c) | 1.99 / 2.23 ms |
| `shadowtls-trojan` | **820.3 MB/s (685–926)** | 433.6 MB/s (343–514) | +89.2% | **1292.0 MB/s (1199–1425)** | 787.8 MB/s (728–808) | +64.0% | 1.00 (1.29c) / 1.37 (1.76c) | 2.39 (1.86c) / 1.88 (1.46c) | 2.70 / 2.87 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 4.92 / 0.42 ms | 5.37 / 0.99 ms | 11.54 / 11.39 ms |
| `ss-chacha20` | 0.35 / 0.44 ms | 0.82 / 1.06 ms | 11.49 / 11.40 ms |
| `ss-2022` | 0.34 / 0.48 ms | 0.82 / 0.99 ms | 11.06 / 11.27 ms |
| `ss-2022-multi` | 0.36 / 0.48 ms | 0.86 / 1.00 ms | 11.15 / 11.54 ms |
| `vless-plain` | 4.93 / 0.44 ms | 5.39 / 1.04 ms | 11.23 / 11.13 ms |
| `vless-tls-vision` | 10.46 / 1.06 ms | 10.97 / 1.66 ms | 12.44 / 2.25 ms |
| `trojan-tls` | 0.83 / 1.11 ms | 1.32 / 1.71 ms | 11.91 / 1.93 ms |
| `hysteria2` | 0.25 / 0.31 ms | 0.88 / 1.08 ms | 11.50 / 11.19 ms |
| `snell-v6` | 0.37 / 0.45 ms | 0.91 / 1.20 ms | 11.71 / 11.17 ms |
| `vmess` | 0.37 / 0.50 ms | 0.89 / 1.19 ms | 11.38 / 11.54 ms |
| `anytls` | 0.25 / 10.10 ms | 0.75 / 10.68 ms | 0.92 / 11.54 ms |
| `tuic` | 0.25 / 0.27 ms | 0.87 / 0.95 ms | 10.91 / 1.05 ms |
| `http` | 0.98 / 0.60 ms | 1.61 / 0.92 ms | 11.84 / 10.88 ms |
| `socks` | 5.07 / 0.60 ms | 5.38 / 0.93 ms | 11.52 / 1.01 ms |
| `trusttunnel-h2` | 5.02 / N/A ms | 5.34 / N/A ms | 11.15 / N/A ms |
| `trusttunnel-h3` | 0.51 / N/A ms | 0.89 / N/A ms | 11.34 / N/A ms |
| `vless-reality-vision` | 0.95 / 1.21 ms | 1.48 / 1.82 ms | 11.85 / 12.09 ms |
| `naive` | 0.52 / 0.31 ms | 0.87 / 1.24 ms | 11.78 / 11.37 ms |
| `shadowtls` | 1.24 / 1.42 ms | 1.96 / 2.25 ms | 2.05 / 12.81 ms |
| `shadowtls-ss2022` | 1.27 / 1.35 ms | 1.96 / 2.12 ms | 12.26 / 2.42 ms |
| `shadowtls-snell-v6` | 11.70 / 1.41 ms | 12.48 / 2.42 ms | 13.02 / 13.26 ms |
| `shadowtls-vless-plain` | 1.28 / 1.36 ms | 2.00 / 2.18 ms | 12.27 / 12.69 ms |
| `shadowtls-vmess` | 1.24 / 1.36 ms | 1.99 / 2.23 ms | 2.07 / 12.69 ms |
| `shadowtls-trojan` | 2.11 / 2.25 ms | 2.70 / 2.87 ms | 13.49 / 13.00 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **3074.1 MB/s (1531–3170)** | 873.3 MB/s (835–1246) | +252.0% | **3884.8 MB/s (3459–4066)** | 2637.3 MB/s (2406–2778) | +47.3% | 0.34 (1.30c) / 0.24 (0.93c) | 0.78 (2.05c) / 0.20 (0.51c) | 5.37 / 0.83 ms |
| `ss-chacha20` | **1098.3 MB/s (1090–1696)** | 944.0 MB/s (918–1308) | +16.3% | **2132.9 MB/s (1978–2413)** | 2032.7 MB/s (1719–2094) | +4.9% | 0.56 (1.22c) / 0.64 (1.37c) | 0.88 (1.70c) / 0.59 (1.13c) | 0.82 / 10.01 ms |
| `ss-2022` | **1678.2 MB/s (1629–3368)** | 1331.5 MB/s (945–2248) | +26.0% | **4668.8 MB/s (3580–4926)** | 3013.6 MB/s (2535–3129) | +54.9% | 0.32 (1.41c) / 0.20 (0.86c) | 0.71 (2.05c) / 0.27 (0.78c) | 0.82 / 0.87 ms |
| `ss-2022-multi` | **1576.6 MB/s (1521–3377)** | 2150.3 MB/s (862–2261) | -26.7% | **4236.3 MB/s (3858–4994)** | 3097.1 MB/s (2601–3195) | +36.8% | 0.27 (1.15c) / 0.24 (1.04c) | 0.56 (1.68c) / 0.32 (0.95c) | 0.86 / 0.93 ms |
| `vless-plain` | **1754.8 MB/s (1715–4345)** | 1608.1 MB/s (576–3333) | +9.1% | **4966.9 MB/s (4348–5682)** | 4479.6 MB/s (4196–5091) | +10.9% | 0.27 (1.32c) / 0.12 (0.60c) | 0.22 (1.01c) / 0.24 (1.12c) | 5.39 / 0.84 ms |
| `vless-tls-vision` | **1635.4 MB/s (1565–3149)** | 1156.7 MB/s (531–1551) | +41.4% | **4115.8 MB/s (3510–4739)** | 2549.3 MB/s (1982–2663) | +61.4% | 0.29 (1.21c) / 0.24 (1.01c) | 0.85 (2.05c) / 0.15 (0.35c) | 10.97 / 1.53 ms |
| `trojan-tls` | **1545.7 MB/s (1507–3395)** | 909.8 MB/s (554–1897) | +69.9% | **3862.6 MB/s (3423–4323)** | 2845.2 MB/s (2299–2875) | +35.8% ⚠️ | 0.24 (0.93c) / 0.34 (1.30c) | 0.88 (2.38c) / 0.22 (0.60c) | 1.32 / 1.39 ms |
| `hysteria2`¹ | **533.5 MB/s (476–620)** | 513.6 MB/s (451–534) | +3.9% | **548.3 MB/s (525–570)** | 368.9 MB/s (362–385) | +48.6% | 1.76 (0.95c) / 1.93 (1.05c) | 4.37 (1.62c) / 2.29 (0.85c) | 0.88 / 0.89 ms |
| `snell-v6` | **1549.9 MB/s (1406–1603)** | 868.8 MB/s (578–1312) | +78.4% | **3398.2 MB/s (3354–3752)** | 2246.3 MB/s (2141–2615) | +51.3% | 0.32 (1.11c) / 0.34 (1.20c) | 0.83 (1.93c) / 0.39 (0.91c) | 0.91 / 0.85 ms |
| `vmess` | **1471.7 MB/s (1321–2732)** | N/A | N/A | **3418.9 MB/s (3312–3606)** | N/A | N/A | 0.44 (1.50c) / 0.34 (1.17c) | N/A | 0.89 / N/A ms |
| `anytls`¹ | **1553.3 MB/s (1488–3234)** | N/A | N/A | **2596.5 MB/s (2311–3685)** | N/A | N/A | 0.44 (1.20c) / 0.39 (1.07c) | N/A | 0.75 / N/A ms |
| `tuic`¹ | **413.9 MB/s (346–448)** | N/A | N/A | **499.1 MB/s (468–528)** | N/A | N/A | 1.83 (0.91c) / 2.39 (1.18c) | N/A | 0.87 / N/A ms |
| `http` | **1877.8 MB/s (1713–4317)** | N/A | N/A | **4962.1 MB/s (4650–5539)** | N/A | N/A | 0.24 (1.24c) / 0.17 (0.86c) | N/A | 1.61 / N/A ms |
| `socks` | **1810.8 MB/s (1786–4393)** | N/A | N/A | **5102.4 MB/s (4195–5948)** | N/A | N/A | 0.22 (1.12c) / 0.12 (0.62c) | N/A | 5.38 / N/A ms |
| `trusttunnel-h2` | **1260.7 MB/s (1208–2103)** | N/A | N/A | **2840.1 MB/s (2477–2877)** | N/A | N/A | 0.61 (1.69c) / 0.44 (1.21c) | N/A | 5.34 / N/A ms |
| `trusttunnel-h3` | **458.6 MB/s (407–503)** | N/A | N/A | **329.6 MB/s (319–341)** | N/A | N/A | 5.08 (1.68c) / 2.49 (0.82c) | N/A | 0.89 / N/A ms |
| `vless-reality-vision` | **1455.1 MB/s (1353–2741)** | N/A | N/A | **3627.9 MB/s (3228–3963)** | N/A | N/A | 0.41 (1.49c) / 0.24 (0.87c) | N/A | 1.48 / N/A ms |
| `naive` | **1398.8 MB/s (1310–2223)** | N/A | N/A | **2849.4 MB/s (2757–3242)** | N/A | N/A | 0.64 (1.87c) / 0.49 (1.44c) | N/A | 0.87 / N/A ms |
| `shadowtls` | **895.9 MB/s (716–913)** | N/A | N/A | **1428.6 MB/s (1223–1501)** | N/A | N/A | 0.83 (1.14c) / 1.27 (1.74c) | N/A | 1.96 / N/A ms |
| `shadowtls-ss2022` | **924.2 MB/s (716–964)** | N/A | N/A | **1425.3 MB/s (1383–1575)** | N/A | N/A | 0.95 (1.37c) / 1.20 (1.73c) | N/A | 1.96 / N/A ms |
| `shadowtls-snell-v6` | **893.6 MB/s (701–896)** | N/A | N/A | **1228.3 MB/s (1144–1311)** | N/A | N/A | 1.00 (1.23c) / 1.56 (1.92c) | N/A | 12.48 / N/A ms |
| `shadowtls-vless-plain` | **559.1 MB/s (542–699)** | N/A | N/A | **871.9 MB/s (769–952)** | N/A | N/A | 1.56 (1.36c) / 1.29 (1.12c) | N/A | 2.00 / N/A ms |
| `shadowtls-vmess` | **792.8 MB/s (617–902)** | N/A | N/A | **1332.8 MB/s (1177–1468)** | N/A | N/A | 1.05 (1.36c) / 1.44 (1.87c) | N/A | 1.99 / N/A ms |
| `shadowtls-trojan` | **820.3 MB/s (685–926)** | N/A | N/A | **1292.0 MB/s (1199–1425)** | N/A | N/A | 1.00 (1.29c) / 1.37 (1.76c) | N/A | 2.70 / N/A ms |
