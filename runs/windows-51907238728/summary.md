## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.00 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **1496.4 MB/s (1466–1527)** | 375.4 MB/s (293–420) | +298.6% | **1943.2 MB/s (1724–2037)** | 700.5 MB/s (655–711) | +177.4% | 0.73 (1.38c) / 0.56 (1.06c) | 3.88 (2.66c) / 0.44 (0.30c) | 1.46 / 1.89 ms |
| `ss-chacha20` | **983.7 MB/s (763–1046)** | 401.1 MB/s (350–417) | +145.3% | **1354.9 MB/s (1044–1392)** | 628.4 MB/s (583–635) | +115.6% | 1.12 (1.44c) / 1.07 (1.38c) | 3.64 (2.25c) / 0.90 (0.56c) | 1.45 / 1.91 ms |
| `ss-2022` | **1778.3 MB/s (1023–1886)** | 665.8 MB/s (374–837) | +167.1% | **2105.4 MB/s (1952–2246)** | 1293.7 MB/s (1116–1362) | +62.7% | 0.59 (1.23c) / 0.54 (1.13c) | 1.78 (2.25c) / 0.56 (0.71c) | 1.64 / 1.83 ms |
| `ss-2022-multi` | **1554.9 MB/s (1122–1852)** | 659.6 MB/s (428–804) | +135.7% | **2103.4 MB/s (1901–2262)** | 1262.0 MB/s (1122–1354) | +66.7% | 0.71 (1.48c) / 0.54 (1.12c) | 1.81 (2.23c) / 0.41 (0.51c) | 1.53 / 1.80 ms |
| `vless-plain` | **2291.9 MB/s (2118–2307)** | 1423.2 MB/s (600–1718) | +61.0% | **2971.9 MB/s (2622–2991)** | 2444.2 MB/s (2131–2530) | +21.6% | 0.41 (1.19c) / 0.27 (0.77c) | 0.59 (1.40c) / 0.34 (0.82c) | 1.54 / 1.83 ms |
| `vless-tls-vision` | **1060.7 MB/s (1022–1445)** | 443.9 MB/s (412–491) | +138.9% | **2035.7 MB/s (1951–2188)** | 714.4 MB/s (656–733) | +185.0% | 0.66 (1.35c) / 0.54 (1.10c) | 3.47 (2.43c) / 0.64 (0.45c) | 2.36 / 3.07 ms |
| `trojan-tls` | **1555.2 MB/s (1097–1664)** | 394.8 MB/s (113–476) | +293.9% | **2010.3 MB/s (1825–2243)** | 732.2 MB/s (674–734) | +174.6% | 0.59 (1.19c) / 0.66 (1.34c) | 3.00 (2.13c) / 0.46 (0.33c) | 2.47 / 2.99 ms |
| `hysteria2`¹ | **286.5 MB/s (264–304)** | 193.8 MB/s (186–199) | +47.8% | **271.5 MB/s (267–275)** | 189.2 MB/s (186–192) | +43.5% ⚠️ | 3.49 (0.95c) / 3.71 (1.01c) | 11.74 (2.22c) / 5.25 (0.99c) | 1.59 / 1.80 ms |
| `snell-v6` | **1297.5 MB/s (1181–1456)** | 392.8 MB/s (158–412) | +230.3% | **1686.8 MB/s (1557–1789)** | 623.6 MB/s (588–630) | +170.5% | 0.73 (1.24c) / 0.78 (1.32c) | 4.15 (2.54c) / 0.51 (0.31c) | 1.62 / 2.17 ms |
| `vmess` | **864.5 MB/s (835–1135)** | 337.9 MB/s (299–362) | +155.8% | **1530.3 MB/s (1345–1646)** | 559.7 MB/s (530–563) | +173.4% | 1.32 (1.99c) / 0.78 (1.18c) | 3.86 (2.12c) / 1.05 (0.58c) | 1.56 / 1.99 ms |
| `anytls`¹ | **1072.0 MB/s (846–1404)** | 515.3 MB/s (368–727) | +108.0% | **1827.7 MB/s (1619–1914)** | 974.3 MB/s (838–1165) | +87.6% | 0.95 (1.70c) / 0.93 (1.66c) | 1.73 (1.70c) / 0.95 (0.93c) | 1.32 / 1.58 ms |
| `tuic`¹ | **186.0 MB/s (177–196)** | 134.3 MB/s (126–138) | +38.5% | **209.2 MB/s (187–232)** | 172.1 MB/s (161–188) | +21.6% ⚠️ | 4.39 (0.92c) / 5.86 (1.23c) | 11.57 (1.98c) / 6.64 (1.14c) | 1.61 / 1.83 ms |
| `http` | **1823.6 MB/s (1302–2249)** | 1150.1 MB/s (480–1559) | +58.6% | **2680.8 MB/s (2324–2853)** | 2415.4 MB/s (2151–2517) | +11.0% | 0.37 (0.94c) / 0.34 (0.88c) | 0.61 (1.44c) / 0.37 (0.86c) | 1.68 / 1.75 ms |
| `socks` | **2289.4 MB/s (1233–2336)** | 1631.1 MB/s (1074–2101) | +40.4% | **2853.0 MB/s (2737–2931)** | 2360.6 MB/s (2044–2448) | +20.9% | 0.46 (1.31c) / 0.32 (0.90c) | 0.64 (1.46c) / 0.22 (0.50c) | 1.55 / 1.80 ms |
| `trusttunnel-h2` | **799.9 MB/s (686–885)** | N/A | N/A | **1247.9 MB/s (1104–1278)** | N/A | N/A | 1.49 (1.82c) / 1.00 (1.22c) | N/A | 1.47 / N/A ms |
| `trusttunnel-h3` | **200.6 MB/s (183–214)** | N/A | N/A | **190.9 MB/s (189–197)** | N/A | N/A | 7.50 (1.44c) / 5.15 (0.99c) | N/A | 1.76 / N/A ms |
| `vless-reality-vision` | **873.5 MB/s (829–1211)** | 450.1 MB/s (353–460) | +94.1% | **1558.3 MB/s (1332–1725)** | 701.3 MB/s (672–719) | +122.2% | 0.85 (1.28c) / 0.68 (1.02c) | 3.12 (2.18c) / 0.54 (0.37c) | 2.58 / 3.26 ms |
| `naive` | **870.8 MB/s (691–924)** | 331.9 MB/s (298–346) | +162.3% | **455.0 MB/s (446–524)** | 272.6 MB/s (241–274) | +66.9% | 3.32 (1.57c) / 2.42 (1.14c) | 6.86 (1.79c) / 3.30 (0.86c) | 1.53 / 2.52 ms |
| `shadowtls` | **489.8 MB/s (410–526)** | 226.2 MB/s (215–233) | +116.5% | **767.2 MB/s (680–794)** | 372.6 MB/s (368–396) | +105.9% | 1.85 (1.40c) / 2.59 (1.95c) | 4.93 (1.86c) / 3.42 (1.29c) | 3.65 / 3.94 ms |
| `shadowtls-ss2022` | **496.3 MB/s (426–530)** | 385.3 MB/s (308–435) | +28.8% | **747.9 MB/s (720–757)** | 596.8 MB/s (555–622) | +25.3% | 1.76 (1.31c) / 2.34 (1.74c) | 2.73 (1.63c) / 2.71 (1.61c) | 3.48 / 3.94 ms |
| `shadowtls-snell-v6` | **453.6 MB/s (396–494)** | 222.6 MB/s (199–227) | +103.8% | **714.7 MB/s (664–778)** | 348.2 MB/s (322–355) | +105.3% | 1.81 (1.28c) / 2.66 (1.89c) | 5.10 (1.76c) / 4.22 (1.45c) | 3.62 / 4.37 ms |
| `shadowtls-vless-plain` | **342.4 MB/s (304–349)** | 259.4 MB/s (243–282) | +32.0% | **455.2 MB/s (422–534)** | 426.3 MB/s (410–442) | +6.8% | 2.93 (1.36c) / 2.64 (1.22c) | 3.98 (1.70c) / 3.30 (1.41c) | 3.56 / 3.89 ms |
| `shadowtls-vmess` | **452.1 MB/s (388–485)** | 212.1 MB/s (203–219) | +113.2% | **681.6 MB/s (643–739)** | 333.0 MB/s (327–341) | +104.7% | 1.90 (1.31c) / 2.93 (2.01c) | 5.91 (1.97c) / 3.93 (1.31c) | 3.96 / 4.03 ms |
| `shadowtls-trojan` | **510.7 MB/s (448–534)** | 224.1 MB/s (207–233) | +127.9% | **742.2 MB/s (682–812)** | 373.4 MB/s (365–382) | +98.8% | 1.93 (1.42c) / 2.32 (1.71c) | 4.91 (1.84c) / 3.81 (1.42c) | 4.57 / 5.12 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.64 / 0.81 ms | 1.46 / 1.89 ms | 1.52 / 2.08 ms |
| `ss-chacha20` | 0.63 / 0.82 ms | 1.45 / 1.91 ms | 1.56 / 12.18 ms |
| `ss-2022` | 0.73 / 0.88 ms | 1.64 / 1.83 ms | 12.33 / 12.20 ms |
| `ss-2022-multi` | 0.67 / 0.88 ms | 1.53 / 1.80 ms | 1.90 / 1.88 ms |
| `vless-plain` | 0.65 / 0.80 ms | 1.54 / 1.83 ms | 12.23 / 11.92 ms |
| `vless-tls-vision` | 1.49 / 1.96 ms | 2.36 / 3.07 ms | 2.46 / 13.86 ms |
| `trojan-tls` | 1.58 / 1.90 ms | 2.47 / 2.99 ms | 13.35 / 13.12 ms |
| `hysteria2` | 0.44 / 0.52 ms | 1.59 / 1.80 ms | 11.79 / 1.92 ms |
| `snell-v6` | 0.66 / 0.82 ms | 1.62 / 2.17 ms | 1.71 / 12.72 ms |
| `vmess` | 0.66 / 0.82 ms | 1.56 / 1.99 ms | 12.41 / 12.32 ms |
| `anytls` | 0.41 / 0.52 ms | 1.32 / 1.58 ms | 11.65 / 11.83 ms |
| `tuic` | 0.50 / 0.56 ms | 1.61 / 1.83 ms | 12.03 / 12.17 ms |
| `http` | 1.07 / 1.14 ms | 1.68 / 1.75 ms | 12.27 / 2.36 ms |
| `socks` | 0.98 / 1.20 ms | 1.55 / 1.80 ms | 12.29 / 12.01 ms |
| `trusttunnel-h2` | 0.87 / N/A ms | 1.47 / N/A ms | 11.90 / N/A ms |
| `trusttunnel-h3` | 1.04 / N/A ms | 1.76 / N/A ms | 2.37 / N/A ms |
| `vless-reality-vision` | 1.69 / 2.20 ms | 2.58 / 3.26 ms | 13.80 / 13.57 ms |
| `naive` | 0.91 / 0.59 ms | 1.53 / 2.52 ms | 12.14 / 12.88 ms |
| `shadowtls` | 2.30 / 2.42 ms | 3.65 / 3.94 ms | 14.13 / 4.87 ms |
| `shadowtls-ss2022` | 2.22 / 2.50 ms | 3.48 / 3.94 ms | 13.66 / 14.40 ms |
| `shadowtls-snell-v6` | 2.25 / 2.48 ms | 3.62 / 4.37 ms | 13.84 / 14.96 ms |
| `shadowtls-vless-plain` | 2.23 / 2.40 ms | 3.56 / 3.89 ms | 14.97 / 14.16 ms |
| `shadowtls-vmess` | 2.51 / 2.39 ms | 3.96 / 4.03 ms | 14.91 / 4.79 ms |
| `shadowtls-trojan` | 3.56 / 4.02 ms | 4.57 / 5.12 ms | 15.40 / 15.42 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1496.4 MB/s (1466–1527)** | 745.6 MB/s (561–861) | +100.7% | **1943.2 MB/s (1724–2037)** | 1347.3 MB/s (1288–1397) | +44.2% | 0.73 (1.38c) / 0.56 (1.06c) | 1.42 (1.91c) / 0.54 (0.73c) | 1.46 / 1.60 ms |
| `ss-chacha20` | **983.7 MB/s (763–1046)** | 615.9 MB/s (144–699) | +59.7% | **1354.9 MB/s (1044–1392)** | 1084.2 MB/s (977–1171) | +25.0% | 1.12 (1.44c) / 1.07 (1.38c) | 1.51 (1.61c) / 1.10 (1.17c) | 1.45 / 1.58 ms |
| `ss-2022` | **1778.3 MB/s (1023–1886)** | 701.4 MB/s (243–840) | +153.5% | **2105.4 MB/s (1952–2246)** | 1605.1 MB/s (1484–1661) | +31.2% | 0.59 (1.23c) / 0.54 (1.13c) | 1.07 (1.71c) / 0.61 (0.97c) | 1.64 / 1.73 ms |
| `ss-2022-multi` | **1554.9 MB/s (1122–1852)** | 1042.0 MB/s (951–1069) | +49.2% | **2103.4 MB/s (1901–2262)** | 1664.6 MB/s (1419–1761) | +26.4% | 0.71 (1.48c) / 0.54 (1.12c) | 1.10 (1.77c) / 0.49 (0.79c) | 1.53 / 1.58 ms |
| `vless-plain` | **2291.9 MB/s (2118–2307)** | 1029.8 MB/s (677–1172) | +122.6% | **2971.9 MB/s (2622–2991)** | 2437.5 MB/s (2043–2689) | +21.9% | 0.41 (1.19c) / 0.27 (0.77c) | 0.61 (1.42c) / 0.37 (0.85c) | 1.54 / 1.58 ms |
| `vless-tls-vision` | **1060.7 MB/s (1022–1445)** | 647.1 MB/s (150–837) | +63.9% | **2035.7 MB/s (1951–2188)** | 1266.5 MB/s (1196–1381) | +60.7% | 0.66 (1.35c) / 0.54 (1.10c) | 1.49 (1.90c) / 0.56 (0.72c) | 2.36 / 2.53 ms |
| `trojan-tls` | **1555.2 MB/s (1097–1664)** | 708.9 MB/s (340–859) | +119.4% | **2010.3 MB/s (1825–2243)** | 1499.0 MB/s (1454–1549) | +34.1% | 0.59 (1.19c) / 0.66 (1.34c) | 1.37 (2.06c) / 0.51 (0.77c) | 2.47 / 2.50 ms |
| `hysteria2`¹ | **286.5 MB/s (264–304)** | 212.2 MB/s (179–230) | +35.0% | **271.5 MB/s (267–275)** | 138.4 MB/s (131–144) | +96.2% | 3.49 (0.95c) / 3.71 (1.01c) | 12.65 (1.75c) / 5.30 (0.73c) | 1.59 / 1.62 ms |
| `snell-v6` | **1297.5 MB/s (1181–1456)** | 608.4 MB/s (592–708) | +113.3% | **1686.8 MB/s (1557–1789)** | 1258.5 MB/s (933–1403) | +34.0% | 0.73 (1.24c) / 0.78 (1.32c) | 1.56 (1.88c) / 0.68 (0.82c) | 1.62 / 1.58 ms |
| `vmess` | **864.5 MB/s (835–1135)** | N/A | N/A | **1530.3 MB/s (1345–1646)** | N/A | N/A | 1.32 (1.99c) / 0.78 (1.18c) | N/A | 1.56 / N/A ms |
| `anytls`¹ | **1072.0 MB/s (846–1404)** | N/A | N/A | **1827.7 MB/s (1619–1914)** | N/A | N/A | 0.95 (1.70c) / 0.93 (1.66c) | N/A | 1.32 / N/A ms |
| `tuic`¹ | **186.0 MB/s (177–196)** | N/A | N/A | **209.2 MB/s (187–232)** | N/A | N/A | 4.39 (0.92c) / 5.86 (1.23c) | N/A | 1.61 / N/A ms |
| `http` | **1823.6 MB/s (1302–2249)** | N/A | N/A | **2680.8 MB/s (2324–2853)** | N/A | N/A | 0.37 (0.94c) / 0.34 (0.88c) | N/A | 1.68 / N/A ms |
| `socks` | **2289.4 MB/s (1233–2336)** | N/A | N/A | **2853.0 MB/s (2737–2931)** | N/A | N/A | 0.46 (1.31c) / 0.32 (0.90c) | N/A | 1.55 / N/A ms |
| `trusttunnel-h2` | **799.9 MB/s (686–885)** | N/A | N/A | **1247.9 MB/s (1104–1278)** | N/A | N/A | 1.49 (1.82c) / 1.00 (1.22c) | N/A | 1.47 / N/A ms |
| `trusttunnel-h3` | **200.6 MB/s (183–214)** | N/A | N/A | **190.9 MB/s (189–197)** | N/A | N/A | 7.50 (1.44c) / 5.15 (0.99c) | N/A | 1.76 / N/A ms |
| `vless-reality-vision` | **873.5 MB/s (829–1211)** | N/A | N/A | **1558.3 MB/s (1332–1725)** | N/A | N/A | 0.85 (1.28c) / 0.68 (1.02c) | N/A | 2.58 / N/A ms |
| `naive` | **870.8 MB/s (691–924)** | N/A | N/A | **455.0 MB/s (446–524)** | N/A | N/A | 3.32 (1.57c) / 2.42 (1.14c) | N/A | 1.53 / N/A ms |
| `shadowtls` | **489.8 MB/s (410–526)** | N/A | N/A | **767.2 MB/s (680–794)** | N/A | N/A | 1.85 (1.40c) / 2.59 (1.95c) | N/A | 3.65 / N/A ms |
| `shadowtls-ss2022` | **496.3 MB/s (426–530)** | N/A | N/A | **747.9 MB/s (720–757)** | N/A | N/A | 1.76 (1.31c) / 2.34 (1.74c) | N/A | 3.48 / N/A ms |
| `shadowtls-snell-v6` | **453.6 MB/s (396–494)** | N/A | N/A | **714.7 MB/s (664–778)** | N/A | N/A | 1.81 (1.28c) / 2.66 (1.89c) | N/A | 3.62 / N/A ms |
| `shadowtls-vless-plain` | **342.4 MB/s (304–349)** | N/A | N/A | **455.2 MB/s (422–534)** | N/A | N/A | 2.93 (1.36c) / 2.64 (1.22c) | N/A | 3.56 / N/A ms |
| `shadowtls-vmess` | **452.1 MB/s (388–485)** | N/A | N/A | **681.6 MB/s (643–739)** | N/A | N/A | 1.90 (1.31c) / 2.93 (2.01c) | N/A | 3.96 / N/A ms |
| `shadowtls-trojan` | **510.7 MB/s (448–534)** | N/A | N/A | **742.2 MB/s (682–812)** | N/A | N/A | 1.93 (1.42c) / 2.32 (1.71c) | N/A | 4.57 / N/A ms |
