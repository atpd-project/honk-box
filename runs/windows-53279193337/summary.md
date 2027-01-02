## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `31.24 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **1478.0 MB/s (997–1613)** | 486.5 MB/s (341–515) | +203.8% | **1735.4 MB/s (1629–1898)** | 835.6 MB/s (786–889) | +107.7% | 0.66 (1.16c) / 0.56 (0.99c) | 2.83 (2.38c) / 0.41 (0.35c) | 1.53 / 11.89 ms |
| `ss-chacha20` | **900.7 MB/s (716–926)** | 399.6 MB/s (298–429) | +125.4% | **1047.6 MB/s (1024–1152)** | 660.4 MB/s (606–681) | +58.6% | 1.37 (1.46c) / 1.20 (1.28c) | 3.30 (2.16c) / 1.22 (0.80c) | 1.53 / 6.96 ms |
| `ss-2022` | **1305.2 MB/s (1086–1822)** | 795.9 MB/s (548–898) | +64.0% | **2030.8 MB/s (1899–2159)** | 1382.6 MB/s (1253–1414) | +46.9% | 0.61 (1.24c) / 0.46 (0.94c) | 1.32 (1.78c) / 0.54 (0.73c) | 1.83 / 12.05 ms |
| `ss-2022-multi` | **1687.4 MB/s (1122–1875)** | 531.9 MB/s (431–1033) | +217.3% | **2136.5 MB/s (1976–2242)** | 1433.8 MB/s (1299–1437) | +49.0% | 0.61 (1.29c) / 0.49 (1.03c) | 1.25 (1.72c) / 0.49 (0.67c) | 1.56 / 11.80 ms |
| `vless-plain` | **1724.3 MB/s (1113–1963)** | 1167.0 MB/s (758–1631) | +47.8% | **2158.1 MB/s (2036–2277)** | 1847.6 MB/s (1845–2202) | +16.8% | 0.56 (1.22c) / 0.34 (0.74c) | 0.78 (1.50c) / 0.29 (0.56c) | 1.46 / 2.24 ms |
| `vless-tls-vision` | **1058.2 MB/s (1018–1588)** | 560.8 MB/s (469–571) | +88.7% | **1959.7 MB/s (1644–2071)** | 881.8 MB/s (786–905) | +122.2% | 0.78 (1.48c) / 0.49 (0.92c) | 2.54 (2.18c) / 0.59 (0.50c) | 2.36 / 13.12 ms |
| `trojan-tls` | **1661.9 MB/s (1107–1721)** | 319.2 MB/s (179–632) | +420.7% | **2064.7 MB/s (1897–2099)** | 886.9 MB/s (837–897) | +132.8% | 0.64 (1.28c) / 0.59 (1.18c) | 2.47 (2.15c) / 0.37 (0.32c) | 2.32 / 12.44 ms |
| `hysteria2`¹ | **337.1 MB/s (298–388)** | 282.5 MB/s (279–289) | +19.3% | **353.7 MB/s (338–368)** | 295.5 MB/s (295–306) | +19.7% ⚠️ | 2.59 (0.92c) / 3.00 (1.06c) | 7.25 (2.16c) / 3.49 (1.04c) | 6.39 / 1.89 ms |
| `snell-v6` | **1037.4 MB/s (1030–1586)** | 508.5 MB/s (329–542) | +104.0% | **1698.4 MB/s (1516–1747)** | 777.5 MB/s (722–791) | +118.4% | 0.90 (1.48c) / 0.73 (1.20c) | 2.88 (2.19c) / 0.83 (0.63c) | 1.66 / 12.10 ms |
| `vmess` | **1241.0 MB/s (1203–1324)** | 462.8 MB/s (420–485) | +168.1% | **1523.0 MB/s (1403–1546)** | 718.1 MB/s (601–726) | +112.1% | 1.02 (1.53c) / 0.73 (1.09c) | 3.08 (2.11c) / 0.83 (0.57c) | 1.58 / 2.29 ms |
| `anytls`¹ | **1222.8 MB/s (902–1395)** | 510.2 MB/s (444–821) | +139.7% | **1505.8 MB/s (1413–1645)** | 1128.3 MB/s (863–1211) | +33.5% | 0.76 (1.15c) / 1.00 (1.52c) | 1.78 (1.93c) / 0.85 (0.92c) | 1.38 / 1.65 ms |
| `tuic`¹ | **214.1 MB/s (203–221)** | 199.9 MB/s (182–213) | +7.1% | **257.3 MB/s (214–292)** | 248.1 MB/s (228–265) | +3.7% ⚠️ | 3.30 (0.84c) / 4.44 (1.13c) | 7.93 (1.97c) / 4.83 (1.20c) | 1.70 / 1.91 ms |
| `http` | **1156.4 MB/s (1074–1832)** | 1119.5 MB/s (880–1340) | +3.3% | **1911.2 MB/s (1748–2037)** | 2029.0 MB/s (1788–2111) | -5.8% | 0.51 (0.97c) / 0.24 (0.46c) | 0.83 (1.62c) / 0.17 (0.33c) | 1.61 / 12.02 ms |
| `socks` | **1917.5 MB/s (1076–2001)** | 1156.5 MB/s (1015–1766) | +65.8% | **1815.0 MB/s (1716–2344)** | 2078.8 MB/s (1712–2184) | -12.7% | 0.51 (0.98c) / 0.39 (0.74c) | 0.73 (1.47c) / 0.37 (0.73c) | 1.82 / 11.97 ms |
| `trusttunnel-h2` | **889.7 MB/s (756–1077)** | N/A | N/A | **1313.9 MB/s (1285–1349)** | N/A | N/A | 1.42 (1.87c) / 0.98 (1.29c) | N/A | 1.68 / N/A ms |
| `trusttunnel-h3` | **291.4 MB/s (257–309)** | N/A | N/A | **177.5 MB/s (176–195)** | N/A | N/A | 8.42 (1.54c) / 4.32 (0.79c) | N/A | 2.02 / N/A ms |
| `vless-reality-vision` | **884.9 MB/s (869–1227)** | 549.2 MB/s (290–569) | +61.1% | **1462.1 MB/s (1304–1700)** | 881.1 MB/s (799–890) | +65.9% | 0.78 (1.14c) / 0.61 (0.89c) | 2.42 (2.09c) / 0.61 (0.53c) | 3.05 / 13.36 ms |
| `naive` | **896.4 MB/s (748–952)** | 429.9 MB/s (368–481) | +108.5% | **1210.4 MB/s (1142–1379)** | 332.0 MB/s (328–346) | +264.5% | 1.27 (1.56c) / 0.76 (0.93c) | 4.57 (1.53c) / 2.44 (0.82c) | 1.67 / 12.35 ms |
| `shadowtls` | **417.8 MB/s (380–504)** | 307.7 MB/s (283–328) | +35.8% | **710.4 MB/s (681–745)** | 417.7 MB/s (392–438) | +70.1% | 1.90 (1.35c) / 2.29 (1.62c) | 4.57 (1.90c) / 2.93 (1.22c) | 3.81 / 14.22 ms |
| `shadowtls-ss2022` | **495.2 MB/s (399–554)** | 372.9 MB/s (333–408) | +32.8% | **714.7 MB/s (654–758)** | 603.9 MB/s (578–613) | +18.3% | 1.69 (1.20c) / 2.61 (1.86c) | 2.76 (1.65c) / 2.93 (1.75c) | 3.91 / 14.14 ms |
| `shadowtls-snell-v6` | **404.4 MB/s (373–480)** | 246.2 MB/s (223–264) | +64.2% | **691.8 MB/s (678–717)** | 394.3 MB/s (389–410) | +75.4% | 2.03 (1.41c) / 2.44 (1.70c) | 5.05 (2.00c) / 3.03 (1.20c) | 4.09 / 14.39 ms |
| `shadowtls-vless-plain` | **360.1 MB/s (331–378)** | 322.7 MB/s (301–381) | +11.6% | **513.3 MB/s (409–564)** | 465.5 MB/s (456–489) | +10.3% ⚠️ | 2.22 (1.09c) / 2.39 (1.17c) | 3.71 (1.74c) / 3.17 (1.49c) | 3.91 / 14.05 ms |
| `shadowtls-vmess` | **491.7 MB/s (450–502)** | 294.9 MB/s (273–323) | +66.8% | **717.8 MB/s (652–736)** | 384.5 MB/s (378–404) | +86.7% | 1.88 (1.32c) / 2.59 (1.82c) | 5.20 (2.01c) / 2.95 (1.14c) | 3.81 / 14.40 ms |
| `shadowtls-trojan` | **444.6 MB/s (418–491)** | 269.4 MB/s (250–291) | +65.0% | **701.6 MB/s (677–743)** | 408.2 MB/s (387–432) | +71.9% | 1.98 (1.40c) / 2.34 (1.66c) | 4.61 (1.90c) / 2.88 (1.19c) | 4.81 / 15.21 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.64 / 10.75 ms | 1.53 / 11.89 ms | 12.04 / 12.82 ms |
| `ss-chacha20` | 0.65 / 5.91 ms | 1.53 / 6.96 ms | 12.54 / 12.48 ms |
| `ss-2022` | 0.81 / 11.00 ms | 1.83 / 12.05 ms | 12.49 / 12.63 ms |
| `ss-2022-multi` | 0.66 / 10.86 ms | 1.56 / 11.80 ms | 12.45 / 12.24 ms |
| `vless-plain` | 0.61 / 1.01 ms | 1.46 / 2.24 ms | 11.96 / 12.21 ms |
| `vless-tls-vision` | 1.44 / 11.97 ms | 2.36 / 13.12 ms | 13.11 / 13.68 ms |
| `trojan-tls` | 1.40 / 11.40 ms | 2.32 / 12.44 ms | 13.17 / 13.25 ms |
| `hysteria2` | 5.09 / 0.54 ms | 6.39 / 1.89 ms | 12.63 / 11.81 ms |
| `snell-v6` | 0.68 / 10.65 ms | 1.66 / 12.10 ms | 12.27 / 12.93 ms |
| `vmess` | 0.65 / 0.89 ms | 1.58 / 2.29 ms | 12.38 / 12.63 ms |
| `anytls` | 0.41 / 0.53 ms | 1.38 / 1.65 ms | 12.14 / 12.26 ms |
| `tuic` | 0.50 / 0.56 ms | 1.70 / 1.91 ms | 11.84 / 12.56 ms |
| `http` | 1.02 / 11.27 ms | 1.61 / 12.02 ms | 12.59 / 12.33 ms |
| `socks` | 1.10 / 11.29 ms | 1.82 / 11.97 ms | 13.02 / 12.14 ms |
| `trusttunnel-h2` | 0.99 / N/A ms | 1.68 / N/A ms | 12.62 / N/A ms |
| `trusttunnel-h3` | 1.14 / N/A ms | 2.02 / N/A ms | 12.45 / N/A ms |
| `vless-reality-vision` | 1.95 / 12.09 ms | 3.05 / 13.36 ms | 14.01 / 14.14 ms |
| `naive` | 1.02 / 10.51 ms | 1.67 / 12.35 ms | 12.57 / 12.95 ms |
| `shadowtls` | 2.42 / 12.72 ms | 3.81 / 14.22 ms | 14.45 / 15.30 ms |
| `shadowtls-ss2022` | 2.46 / 12.66 ms | 3.91 / 14.14 ms | 14.39 / 14.81 ms |
| `shadowtls-snell-v6` | 2.59 / 12.55 ms | 4.09 / 14.39 ms | 14.78 / 15.40 ms |
| `shadowtls-vless-plain` | 2.47 / 12.60 ms | 3.91 / 14.05 ms | 14.58 / 14.61 ms |
| `shadowtls-vmess` | 2.38 / 12.70 ms | 3.81 / 14.40 ms | 14.81 / 15.05 ms |
| `shadowtls-trojan` | 3.71 / 14.00 ms | 4.81 / 15.21 ms | 15.68 / 16.61 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1478.0 MB/s (997–1613)** | 822.5 MB/s (422–1026) | +79.7% | **1735.4 MB/s (1629–1898)** | 1495.3 MB/s (1362–1532) | +16.1% | 0.66 (1.16c) / 0.56 (0.99c) | 1.37 (2.01c) / 0.44 (0.65c) | 1.53 / 1.61 ms |
| `ss-chacha20` | **900.7 MB/s (716–926)** | 770.7 MB/s (609–831) | +16.9% | **1047.6 MB/s (1024–1152)** | 1029.2 MB/s (987–1071) | +1.8% | 1.37 (1.46c) / 1.20 (1.28c) | 1.76 (1.81c) / 1.27 (1.30c) | 1.53 / 6.53 ms |
| `ss-2022` | **1305.2 MB/s (1086–1822)** | 749.0 MB/s (609–895) | +74.3% | **2030.8 MB/s (1899–2159)** | 1689.8 MB/s (1432–1770) | +20.2% | 0.61 (1.24c) / 0.46 (0.94c) | 0.88 (1.41c) / 0.64 (1.02c) | 1.83 / 1.60 ms |
| `ss-2022-multi` | **1687.4 MB/s (1122–1875)** | 1030.6 MB/s (738–1163) | +63.7% | **2136.5 MB/s (1976–2242)** | 1650.0 MB/s (1437–1718) | +29.5% | 0.61 (1.29c) / 0.49 (1.03c) | 0.95 (1.53c) / 0.71 (1.13c) | 1.56 / 1.66 ms |
| `vless-plain` | **1724.3 MB/s (1113–1963)** | 1483.8 MB/s (992–1774) | +16.2% | **2158.1 MB/s (2036–2277)** | 2444.8 MB/s (2236–2603) | -11.7% | 0.56 (1.22c) / 0.34 (0.74c) | 0.44 (1.07c) / 0.44 (1.07c) | 1.46 / 1.56 ms |
| `vless-tls-vision` | **1058.2 MB/s (1018–1588)** | 819.0 MB/s (357–1000) | +29.2% | **1959.7 MB/s (1644–2071)** | 1456.7 MB/s (1238–1486) | +34.5% | 0.78 (1.48c) / 0.49 (0.92c) | 1.15 (1.60c) / 0.68 (0.95c) | 2.36 / 2.46 ms |
| `trojan-tls` | **1661.9 MB/s (1107–1721)** | 468.1 MB/s (277–721) | +255.1% | **2064.7 MB/s (1897–2099)** | 1555.0 MB/s (1013–1647) | +32.8% | 0.64 (1.28c) / 0.59 (1.18c) | 1.05 (1.49c) / 0.83 (1.18c) | 2.32 / 2.48 ms |
| `hysteria2`¹ | **337.1 MB/s (298–388)** | 280.3 MB/s (257–308) | +20.2% | **353.7 MB/s (338–368)** | 212.8 MB/s (202–220) | +66.2% | 2.59 (0.92c) / 3.00 (1.06c) | 7.03 (1.48c) / 4.20 (0.88c) | 6.39 / 11.17 ms |
| `snell-v6` | **1037.4 MB/s (1030–1586)** | 479.0 MB/s (182–999) | +116.6% | **1698.4 MB/s (1516–1747)** | 1343.6 MB/s (938–1352) | +26.4% | 0.90 (1.48c) / 0.73 (1.20c) | 1.27 (1.57c) / 0.81 (0.99c) | 1.66 / 1.73 ms |
| `vmess` | **1241.0 MB/s (1203–1324)** | N/A | N/A | **1523.0 MB/s (1403–1546)** | N/A | N/A | 1.02 (1.53c) / 0.73 (1.09c) | N/A | 1.58 / N/A ms |
| `anytls`¹ | **1222.8 MB/s (902–1395)** | N/A | N/A | **1505.8 MB/s (1413–1645)** | N/A | N/A | 0.76 (1.15c) / 1.00 (1.52c) | N/A | 1.38 / N/A ms |
| `tuic`¹ | **214.1 MB/s (203–221)** | N/A | N/A | **257.3 MB/s (214–292)** | N/A | N/A | 3.30 (0.84c) / 4.44 (1.13c) | N/A | 1.70 / N/A ms |
| `http` | **1156.4 MB/s (1074–1832)** | N/A | N/A | **1911.2 MB/s (1748–2037)** | N/A | N/A | 0.51 (0.97c) / 0.24 (0.46c) | N/A | 1.61 / N/A ms |
| `socks` | **1917.5 MB/s (1076–2001)** | N/A | N/A | **1815.0 MB/s (1716–2344)** | N/A | N/A | 0.51 (0.98c) / 0.39 (0.74c) | N/A | 1.82 / N/A ms |
| `trusttunnel-h2` | **889.7 MB/s (756–1077)** | N/A | N/A | **1313.9 MB/s (1285–1349)** | N/A | N/A | 1.42 (1.87c) / 0.98 (1.29c) | N/A | 1.68 / N/A ms |
| `trusttunnel-h3` | **291.4 MB/s (257–309)** | N/A | N/A | **177.5 MB/s (176–195)** | N/A | N/A | 8.42 (1.54c) / 4.32 (0.79c) | N/A | 2.02 / N/A ms |
| `vless-reality-vision` | **884.9 MB/s (869–1227)** | N/A | N/A | **1462.1 MB/s (1304–1700)** | N/A | N/A | 0.78 (1.14c) / 0.61 (0.89c) | N/A | 3.05 / N/A ms |
| `naive` | **896.4 MB/s (748–952)** | N/A | N/A | **1210.4 MB/s (1142–1379)** | N/A | N/A | 1.27 (1.56c) / 0.76 (0.93c) | N/A | 1.67 / N/A ms |
| `shadowtls` | **417.8 MB/s (380–504)** | N/A | N/A | **710.4 MB/s (681–745)** | N/A | N/A | 1.90 (1.35c) / 2.29 (1.62c) | N/A | 3.81 / N/A ms |
| `shadowtls-ss2022` | **495.2 MB/s (399–554)** | N/A | N/A | **714.7 MB/s (654–758)** | N/A | N/A | 1.69 (1.20c) / 2.61 (1.86c) | N/A | 3.91 / N/A ms |
| `shadowtls-snell-v6` | **404.4 MB/s (373–480)** | N/A | N/A | **691.8 MB/s (678–717)** | N/A | N/A | 2.03 (1.41c) / 2.44 (1.70c) | N/A | 4.09 / N/A ms |
| `shadowtls-vless-plain` | **360.1 MB/s (331–378)** | N/A | N/A | **513.3 MB/s (409–564)** | N/A | N/A | 2.22 (1.09c) / 2.39 (1.17c) | N/A | 3.91 / N/A ms |
| `shadowtls-vmess` | **491.7 MB/s (450–502)** | N/A | N/A | **717.8 MB/s (652–736)** | N/A | N/A | 1.88 (1.32c) / 2.59 (1.82c) | N/A | 3.81 / N/A ms |
| `shadowtls-trojan` | **444.6 MB/s (418–491)** | N/A | N/A | **701.6 MB/s (677–743)** | N/A | N/A | 1.98 (1.40c) / 2.34 (1.66c) | N/A | 4.81 / N/A ms |
