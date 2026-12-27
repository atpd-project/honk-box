## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.88 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **1537.8 MB/s (1006–1570)** | 392.8 MB/s (375–460) | +291.5% | **1889.2 MB/s (1577–1958)** | 699.5 MB/s (660–722) | +170.1% | 0.66 (1.18c) / 0.71 (1.27c) | 3.35 (2.34c) / 0.59 (0.41c) | 1.46 / 2.04 ms |
| `ss-chacha20` | **1050.2 MB/s (796–1077)** | 355.9 MB/s (104–415) | +195.1% | **1307.6 MB/s (1254–1341)** | 623.8 MB/s (599–652) | +109.6% | 1.17 (1.52c) / 1.00 (1.30c) | 3.35 (2.08c) / 1.15 (0.71c) | 1.49 / 1.91 ms |
| `ss-2022` | **1851.9 MB/s (1120–1973)** | 675.5 MB/s (660–856) | +174.2% | **2164.1 MB/s (1990–2317)** | 1300.0 MB/s (1192–1343) | +66.5% ⚠️ | 0.54 (1.17c) / 0.39 (0.85c) | 1.78 (2.30c) / 0.39 (0.50c) | 1.48 / 1.98 ms |
| `ss-2022-multi` | **1694.3 MB/s (1022–1799)** | 662.4 MB/s (563–671) | +155.8% | **2048.5 MB/s (1953–2323)** | 1311.2 MB/s (1108–1395) | +56.2% ⚠️ | 0.44 (0.91c) / 0.46 (0.96c) | 1.61 (2.06c) / 0.51 (0.65c) | 1.53 / 1.83 ms |
| `vless-plain` | **1345.8 MB/s (1317–2450)** | 928.9 MB/s (545–2128) | +44.9% | **3379.8 MB/s (2755–3498)** | 2465.3 MB/s (2305–2498) | +37.1% | 0.34 (1.10c) / 0.39 (1.26c) | 0.51 (1.24c) / 0.37 (0.89c) | 1.53 / 1.88 ms |
| `vless-tls-vision` | **1611.9 MB/s (1030–1702)** | 401.1 MB/s (393–466) | +301.9% | **2152.1 MB/s (1936–2273)** | 723.6 MB/s (652–750) | +197.4% | 0.64 (1.34c) / 0.61 (1.29c) | 3.69 (2.58c) / 0.51 (0.36c) | 2.46 / 3.05 ms |
| `trojan-tls` | **1670.8 MB/s (1081–1728)** | 474.6 MB/s (363–493) | +252.0% | **2046.3 MB/s (1766–2222)** | 735.2 MB/s (658–744) | +178.3% | 0.59 (1.18c) / 0.59 (1.18c) | 3.00 (2.15c) / 0.56 (0.40c) | 2.32 / 2.97 ms |
| `hysteria2`¹ | **264.9 MB/s (228–278)** | 202.5 MB/s (184–210) | +30.8% | **236.7 MB/s (205–257)** | 203.4 MB/s (195–204) | +16.4% ⚠️ | 4.13 (0.94c) / 4.35 (0.99c) | 11.30 (2.28c) / 4.98 (1.00c) | 1.79 / 1.97 ms |
| `snell-v6` | **1256.2 MB/s (921–1317)** | 256.8 MB/s (216–375) | +389.2% | **1826.5 MB/s (1526–1886)** | 619.8 MB/s (577–632) | +194.7% | 0.73 (1.27c) / 0.73 (1.27c) | 3.96 (2.40c) / 0.41 (0.25c) | 1.76 / 2.10 ms |
| `vmess` | **1154.3 MB/s (1106–1229)** | 333.7 MB/s (306–357) | +245.9% | **1583.5 MB/s (1369–1711)** | 573.2 MB/s (528–575) | +176.3% | 1.07 (1.69c) / 0.76 (1.19c) | 3.83 (2.13c) / 1.17 (0.65c) | 1.52 / 1.99 ms |
| `anytls`¹ | **1020.7 MB/s (963–1507)** | 440.5 MB/s (355–649) | +131.7% | **1889.5 MB/s (1725–1952)** | 1185.5 MB/s (1070–1203) | +59.4% | 0.78 (1.45c) / 0.76 (1.41c) | 2.00 (2.29c) / 0.61 (0.70c) | 1.31 / 1.59 ms |
| `tuic`¹ | **189.0 MB/s (175–202)** | 133.4 MB/s (131–137) | +41.7% | **208.5 MB/s (205–230)** | 165.8 MB/s (153–178) | +25.7% ⚠️ | 4.25 (0.90c) / 5.27 (1.12c) | 12.11 (2.00c) / 6.79 (1.12c) | 1.61 / 1.87 ms |
| `http` | **1317.5 MB/s (1268–2435)** | 1919.0 MB/s (806–2074) | -31.3% | **2745.9 MB/s (2638–3318)** | 2485.3 MB/s (1933–2623) | +10.5% | 0.32 (0.91c) / 0.29 (0.84c) | 0.68 (1.58c) / 0.20 (0.45c) | 1.57 / 1.76 ms |
| `socks` | **1350.2 MB/s (1271–2372)** | 1336.6 MB/s (733–2094) | +1.0% | **2995.0 MB/s (2768–3239)** | 2364.4 MB/s (1520–2558) | +26.7% | 0.41 (1.25c) / 0.22 (0.66c) | 0.61 (1.29c) / 0.34 (0.72c) | 1.81 / 1.83 ms |
| `trusttunnel-h2` | **807.2 MB/s (667–908)** | N/A | N/A | **1239.1 MB/s (1179–1288)** | N/A | N/A | 1.47 (1.81c) / 0.83 (1.03c) | N/A | 1.38 / N/A ms |
| `trusttunnel-h3` | **205.3 MB/s (198–223)** | N/A | N/A | **193.3 MB/s (192–196)** | N/A | N/A | 7.50 (1.46c) / 5.08 (0.99c) | N/A | 1.73 / N/A ms |
| `vless-reality-vision` | **884.2 MB/s (860–1339)** | 390.0 MB/s (241–472) | +126.7% | **1758.0 MB/s (1555–1902)** | 717.2 MB/s (681–740) | +145.1% | 1.00 (1.74c) / 0.59 (1.02c) | 3.69 (2.62c) / 0.51 (0.36c) | 2.54 / 3.55 ms |
| `naive` | **984.5 MB/s (756–1056)** | 320.1 MB/s (293–334) | +207.6% | **1116.0 MB/s (1031–1161)** | 276.1 MB/s (273–279) | +304.2% | 1.27 (1.41c) / 0.93 (1.03c) | 6.54 (1.81c) / 2.47 (0.68c) | 1.59 / 2.50 ms |
| `shadowtls` | **526.3 MB/s (491–540)** | 226.3 MB/s (226–229) | +132.5% | **768.8 MB/s (705–819)** | 381.3 MB/s (370–399) | +101.6% | 1.78 (1.37c) / 2.52 (1.94c) | 4.27 (1.63c) / 3.98 (1.52c) | 3.69 / 4.53 ms |
| `shadowtls-ss2022` | **464.9 MB/s (425–553)** | 388.7 MB/s (361–415) | +19.6% | **785.9 MB/s (700–808)** | 599.6 MB/s (567–616) | +31.1% | 1.61 (1.24c) / 2.29 (1.77c) | 2.71 (1.61c) / 2.90 (1.72c) | 3.77 / 3.99 ms |
| `shadowtls-snell-v6` | **498.4 MB/s (428–500)** | 209.1 MB/s (202–230) | +138.3% | **739.9 MB/s (665–783)** | 359.7 MB/s (349–363) | +105.7% | 1.66 (1.20c) / 2.71 (1.96c) | 5.22 (1.87c) / 3.66 (1.31c) | 3.92 / 4.13 ms |
| `shadowtls-vless-plain` | **352.7 MB/s (337–353)** | 248.3 MB/s (240–265) | +42.1% | **482.6 MB/s (391–621)** | 434.5 MB/s (419–436) | +11.1% | 2.73 (1.31c) / 2.44 (1.17c) | 4.39 (1.89c) / 3.03 (1.30c) | 3.56 / 4.66 ms |
| `shadowtls-vmess` | **465.1 MB/s (403–485)** | 215.1 MB/s (197–224) | +116.2% | **703.2 MB/s (634–747)** | 334.6 MB/s (330–351) | +110.2% | 1.98 (1.37c) / 2.49 (1.73c) | 5.57 (1.87c) / 4.08 (1.37c) | 3.52 / 4.16 ms |
| `shadowtls-trojan` | **484.7 MB/s (478–527)** | 221.9 MB/s (197–229) | +118.4% | **776.4 MB/s (681–801)** | 373.7 MB/s (341–391) | +107.7% | 1.81 (1.35c) / 2.54 (1.89c) | 5.00 (1.86c) / 3.59 (1.33c) | 9.62 / 5.39 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.63 / 0.88 ms | 1.46 / 2.04 ms | 12.23 / 12.14 ms |
| `ss-chacha20` | 0.65 / 0.84 ms | 1.49 / 1.91 ms | 12.06 / 12.10 ms |
| `ss-2022` | 0.64 / 0.94 ms | 1.48 / 1.98 ms | 1.66 / 12.33 ms |
| `ss-2022-multi` | 0.67 / 0.88 ms | 1.53 / 1.83 ms | 12.57 / 12.65 ms |
| `vless-plain` | 0.64 / 0.83 ms | 1.53 / 1.88 ms | 12.23 / 12.50 ms |
| `vless-tls-vision` | 1.55 / 1.95 ms | 2.46 / 3.05 ms | 13.11 / 13.97 ms |
| `trojan-tls` | 1.49 / 1.93 ms | 2.32 / 2.97 ms | 2.42 / 13.22 ms |
| `hysteria2` | 0.53 / 0.58 ms | 1.79 / 1.97 ms | 11.96 / 12.21 ms |
| `snell-v6` | 0.74 / 0.80 ms | 1.76 / 2.10 ms | 12.66 / 12.49 ms |
| `vmess` | 0.64 / 0.82 ms | 1.52 / 1.99 ms | 1.68 / 12.56 ms |
| `anytls` | 0.40 / 0.54 ms | 1.31 / 1.59 ms | 12.20 / 12.12 ms |
| `tuic` | 0.48 / 0.58 ms | 1.61 / 1.87 ms | 12.17 / 13.20 ms |
| `http` | 0.95 / 1.11 ms | 1.57 / 1.76 ms | 12.52 / 11.73 ms |
| `socks` | 1.17 / 1.19 ms | 1.81 / 1.83 ms | 12.60 / 12.50 ms |
| `trusttunnel-h2` | 0.80 / N/A ms | 1.38 / N/A ms | 12.04 / N/A ms |
| `trusttunnel-h3` | 1.01 / N/A ms | 1.73 / N/A ms | 12.47 / N/A ms |
| `vless-reality-vision` | 1.67 / 2.32 ms | 2.54 / 3.55 ms | 12.91 / 14.49 ms |
| `naive` | 0.96 / 0.57 ms | 1.59 / 2.50 ms | 12.83 / 12.69 ms |
| `shadowtls` | 2.33 / 2.88 ms | 3.69 / 4.53 ms | 15.37 / 15.24 ms |
| `shadowtls-ss2022` | 2.35 / 2.56 ms | 3.77 / 3.99 ms | 14.46 / 14.21 ms |
| `shadowtls-snell-v6` | 2.36 / 2.35 ms | 3.92 / 4.13 ms | 14.77 / 14.54 ms |
| `shadowtls-vless-plain` | 2.23 / 3.06 ms | 3.56 / 4.66 ms | 14.99 / 15.61 ms |
| `shadowtls-vmess` | 2.19 / 2.51 ms | 3.52 / 4.16 ms | 13.80 / 14.98 ms |
| `shadowtls-trojan` | 8.52 / 4.21 ms | 9.62 / 5.39 ms | 15.82 / 16.53 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1537.8 MB/s (1006–1570)** | 676.6 MB/s (591–846) | +127.3% | **1889.2 MB/s (1577–1958)** | 1416.0 MB/s (1261–1459) | +33.4% | 0.66 (1.18c) / 0.71 (1.27c) | 1.61 (2.23c) / 0.56 (0.78c) | 1.46 / 1.58 ms |
| `ss-chacha20` | **1050.2 MB/s (796–1077)** | 501.5 MB/s (146–583) | +109.4% | **1307.6 MB/s (1254–1341)** | 1165.9 MB/s (1080–1193) | +12.2% | 1.17 (1.52c) / 1.00 (1.30c) | 1.56 (1.80c) / 1.10 (1.27c) | 1.49 / 1.61 ms |
| `ss-2022` | **1851.9 MB/s (1120–1973)** | 786.3 MB/s (548–793) | +135.5% | **2164.1 MB/s (1990–2317)** | 1669.5 MB/s (1611–1809) | +29.6% ⚠️ | 0.54 (1.17c) / 0.39 (0.85c) | 1.02 (1.72c) / 0.61 (1.03c) | 1.48 / 1.58 ms |
| `ss-2022-multi` | **1694.3 MB/s (1022–1799)** | 799.0 MB/s (650–1030) | +112.0% | **2048.5 MB/s (1953–2323)** | 1710.9 MB/s (1475–1732) | +19.7% ⚠️ | 0.44 (0.91c) / 0.46 (0.96c) | 1.20 (1.97c) / 0.61 (1.00c) | 1.53 / 1.58 ms |
| `vless-plain` | **1345.8 MB/s (1317–2450)** | 1277.0 MB/s (857–1706) | +5.4% | **3379.8 MB/s (2755–3498)** | 2416.8 MB/s (2192–2631) | +39.8% | 0.34 (1.10c) / 0.39 (1.26c) | 0.68 (1.65c) / 0.34 (0.83c) | 1.53 / 1.55 ms |
| `vless-tls-vision` | **1611.9 MB/s (1030–1702)** | 822.7 MB/s (596–867) | +95.9% | **2152.1 MB/s (1936–2273)** | 1381.8 MB/s (1201–1396) | +55.7% | 0.64 (1.34c) / 0.61 (1.29c) | 1.54 (2.05c) / 0.56 (0.75c) | 2.46 / 2.49 ms |
| `trojan-tls` | **1670.8 MB/s (1081–1728)** | 695.7 MB/s (608–1007) | +140.2% | **2046.3 MB/s (1766–2222)** | 1444.3 MB/s (897–1605) | +41.7% | 0.59 (1.18c) / 0.59 (1.18c) | 1.15 (1.51c) / 0.68 (0.90c) | 2.32 / 2.43 ms |
| `hysteria2`¹ | **264.9 MB/s (228–278)** | 236.7 MB/s (205–252) | +11.9% | **236.7 MB/s (205–257)** | 140.8 MB/s (126–145) | +68.1% | 4.13 (0.94c) / 4.35 (0.99c) | 11.72 (1.59c) / 5.86 (0.80c) | 1.79 / 1.78 ms |
| `snell-v6` | **1256.2 MB/s (921–1317)** | 514.5 MB/s (449–848) | +144.2% | **1826.5 MB/s (1526–1886)** | 1348.3 MB/s (1300–1362) | +35.5% | 0.73 (1.27c) / 0.73 (1.27c) | 1.29 (1.73c) / 0.66 (0.88c) | 1.76 / 1.66 ms |
| `vmess` | **1154.3 MB/s (1106–1229)** | N/A | N/A | **1583.5 MB/s (1369–1711)** | N/A | N/A | 1.07 (1.69c) / 0.76 (1.19c) | N/A | 1.52 / N/A ms |
| `anytls`¹ | **1020.7 MB/s (963–1507)** | N/A | N/A | **1889.5 MB/s (1725–1952)** | N/A | N/A | 0.78 (1.45c) / 0.76 (1.41c) | N/A | 1.31 / N/A ms |
| `tuic`¹ | **189.0 MB/s (175–202)** | N/A | N/A | **208.5 MB/s (205–230)** | N/A | N/A | 4.25 (0.90c) / 5.27 (1.12c) | N/A | 1.61 / N/A ms |
| `http` | **1317.5 MB/s (1268–2435)** | N/A | N/A | **2745.9 MB/s (2638–3318)** | N/A | N/A | 0.32 (0.91c) / 0.29 (0.84c) | N/A | 1.57 / N/A ms |
| `socks` | **1350.2 MB/s (1271–2372)** | N/A | N/A | **2995.0 MB/s (2768–3239)** | N/A | N/A | 0.41 (1.25c) / 0.22 (0.66c) | N/A | 1.81 / N/A ms |
| `trusttunnel-h2` | **807.2 MB/s (667–908)** | N/A | N/A | **1239.1 MB/s (1179–1288)** | N/A | N/A | 1.47 (1.81c) / 0.83 (1.03c) | N/A | 1.38 / N/A ms |
| `trusttunnel-h3` | **205.3 MB/s (198–223)** | N/A | N/A | **193.3 MB/s (192–196)** | N/A | N/A | 7.50 (1.46c) / 5.08 (0.99c) | N/A | 1.73 / N/A ms |
| `vless-reality-vision` | **884.2 MB/s (860–1339)** | N/A | N/A | **1758.0 MB/s (1555–1902)** | N/A | N/A | 1.00 (1.74c) / 0.59 (1.02c) | N/A | 2.54 / N/A ms |
| `naive` | **984.5 MB/s (756–1056)** | N/A | N/A | **1116.0 MB/s (1031–1161)** | N/A | N/A | 1.27 (1.41c) / 0.93 (1.03c) | N/A | 1.59 / N/A ms |
| `shadowtls` | **526.3 MB/s (491–540)** | N/A | N/A | **768.8 MB/s (705–819)** | N/A | N/A | 1.78 (1.37c) / 2.52 (1.94c) | N/A | 3.69 / N/A ms |
| `shadowtls-ss2022` | **464.9 MB/s (425–553)** | N/A | N/A | **785.9 MB/s (700–808)** | N/A | N/A | 1.61 (1.24c) / 2.29 (1.77c) | N/A | 3.77 / N/A ms |
| `shadowtls-snell-v6` | **498.4 MB/s (428–500)** | N/A | N/A | **739.9 MB/s (665–783)** | N/A | N/A | 1.66 (1.20c) / 2.71 (1.96c) | N/A | 3.92 / N/A ms |
| `shadowtls-vless-plain` | **352.7 MB/s (337–353)** | N/A | N/A | **482.6 MB/s (391–621)** | N/A | N/A | 2.73 (1.31c) / 2.44 (1.17c) | N/A | 3.56 / N/A ms |
| `shadowtls-vmess` | **465.1 MB/s (403–485)** | N/A | N/A | **703.2 MB/s (634–747)** | N/A | N/A | 1.98 (1.37c) / 2.49 (1.73c) | N/A | 3.52 / N/A ms |
| `shadowtls-trojan` | **484.7 MB/s (478–527)** | N/A | N/A | **776.4 MB/s (681–801)** | N/A | N/A | 1.81 (1.35c) / 2.54 (1.89c) | N/A | 9.62 / N/A ms |
