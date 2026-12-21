## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

### 1. Functional Interop & Fallback Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `mixed-http` | **PASS** | 64 KiB SHA-256 verified |
| `mixed-socks5` | **PASS** | 64 KiB SHA-256 verified |
| `ss-aes256` | **PASS** | 64 KiB SHA-256 verified |
| `ss-chacha20` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022-multi` | **PASS** | 64 KiB SHA-256 verified |
| `vless-plain` | **PASS** | 64 KiB SHA-256 verified |
| `vless-tls-vision` | **PASS** | 64 KiB SHA-256 verified |
| `vless-reality-vision` | **PASS** | 64 KiB SHA-256 verified |
| `trojan-tls` | **PASS** | 64 KiB SHA-256 verified |
| `hysteria2` | **PASS** | 64 KiB SHA-256 verified |
| `snell-v6` | **PASS** | 64 KiB SHA-256 verified |
| `vmess` | **PASS** | 64 KiB SHA-256 verified |
| `anytls` | **PASS** | 64 KiB SHA-256 verified |
| `tuic` | **PASS** | 64 KiB SHA-256 verified |
| `naive` | **PASS** | 64 KiB SHA-256 verified |
| `http` | **PASS** | 64 KiB SHA-256 verified |
| `socks` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-ss2022` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-snell-v6` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-vless-plain` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-vmess` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-trojan` | **PASS** | 64 KiB SHA-256 verified |
| `trusttunnel-h2` | **PASS** | 64 KiB SHA-256 verified |
| `trusttunnel-h3` | **PASS** | 64 KiB SHA-256 verified |
| `mixed-udp` | **PASS** | SOCKS5 UDP echo verified |
| `ss-aes256-udp` | **PASS** | SOCKS5 UDP echo verified |
| `ss-2022-udp` | **PASS** | SOCKS5 UDP echo verified |
| `vless-plain-udp` | **PASS** | SOCKS5 UDP echo verified |
| `trojan-tls-udp` | **PASS** | SOCKS5 UDP echo verified |
| `hysteria2-udp` | **PASS** | SOCKS5 UDP echo verified |
| `vmess-udp` | **PASS** | SOCKS5 UDP echo verified |
| `anytls-udp` | **PASS** | SOCKS5 UDP echo verified |
| `tuic-udp` | **PASS** | SOCKS5 UDP echo verified |
| `routing-block` | **PASS** | domain(suffix: blocked.invalid) rejected |
| `vless-reality-fallback` | **PASS** | unauthorized TLS spliced to fallback_dest |
| `shadowtls-v3-fallback` | **PASS** | unauthorized TLS spliced to handshake_dest |

### 2. End-to-End Speed Comparison (`honk↔honk` vs `sing-box↔sing-box`)

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1369.8 MB/s (1173–1537)** | 416.1 MB/s (396–436) | +229.2% | **1778.2 MB/s (1688–1862)** | 811.6 MB/s (698–826) | +119.1% | 4.62 / 6.82 ms |
| `ss-chacha20` | **951.1 MB/s (783–1071)** | 375.2 MB/s (362–429) | +153.5% | **1224.1 MB/s (1140–1272)** | 718.1 MB/s (686–759) | +70.5% | 4.57 / 6.18 ms |
| `ss-2022` | **1356.0 MB/s (1082–1504)** | 890.4 MB/s (874–1058) | +52.3% | **1885.6 MB/s (1696–1959)** | 1291.1 MB/s (1142–1387) | +46.0% | 5.09 / 6.10 ms |
| `ss-2022-multi` | **1445.1 MB/s (1306–1545)** | 952.2 MB/s (872–1002) | +51.8% | **1915.4 MB/s (1909–2007)** | 1281.6 MB/s (1239–1399) | +49.5% | 4.20 / 7.84 ms |
| `vless-plain` | **3019.7 MB/s (2918–3398)** | 1939.5 MB/s (1780–2014) | +55.7% | **3865.1 MB/s (3837–4130)** | 2698.9 MB/s (2623–2819) | +43.2% | 4.57 / 7.38 ms |
| `vless-tls-vision` | **1185.9 MB/s (1139–1286)** | 532.4 MB/s (487–635) | +122.7% | **1716.1 MB/s (1697–1736)** | 847.8 MB/s (770–869) | +102.4% | 10.81 / 17.33 ms |
| `vless-reality-vision` | **1255.4 MB/s (1139–1341)** | 528.8 MB/s (451–619) | +137.4% | **1745.3 MB/s (1639–1814)** | 810.9 MB/s (774–823) | +115.2% | 9.18 / 28.42 ms |
| `trojan-tls` | **1274.3 MB/s (1250–1511)** | 534.1 MB/s (503–613) | +138.6% | **1932.3 MB/s (1825–2009)** | 898.8 MB/s (864–934) | +115.0% | 9.02 / 16.24 ms |
| `hysteria2` | **366.1 MB/s (329–394)** | 279.5 MB/s (272–292) | +31.0% | **379.7 MB/s (361–391)** | 278.5 MB/s (268–299) | +36.4% | 4.45 / 4.69 ms |
| `snell-v6` | **1320.9 MB/s (1051–1337)** | 372.1 MB/s (323–406) | +255.0% | **1792.4 MB/s (1700–1835)** | 709.0 MB/s (683–715) | +152.8% | 5.73 / 8.83 ms |
| `vmess` | **1030.6 MB/s (805–1134)** | 463.1 MB/s (416–539) | +122.6% | **1439.1 MB/s (1352–1506)** | 781.9 MB/s (736–875) | +84.1% | 4.56 / 7.94 ms |
| `anytls` | **1161.7 MB/s (774–1243)** | 544.1 MB/s (509–566) | +113.5% | **1437.2 MB/s (1258–1478)** | 877.0 MB/s (820–1030) | +63.9% | 3.92 / 8.51 ms |
| `tuic` | **290.0 MB/s (266–341)** | 282.1 MB/s (226–296) | +2.8% | **327.8 MB/s (323–332)** | 274.8 MB/s (271–283) | +19.3% | 4.10 / 4.86 ms |
| `naive` | **917.3 MB/s (740–956)** | 302.9 MB/s (270–305) | +202.9% | **874.2 MB/s (851–960)** | 386.5 MB/s (384–390) | +126.2% | 4.88 / 6.41 ms |
| `http` | **3240.1 MB/s (3124–3338)** | 3101.3 MB/s (2954–3162) | +4.5% | **3754.5 MB/s (3584–4006)** | 3526.3 MB/s (3212–3721) | +6.5% | 4.64 / 6.55 ms |
| `socks` | **3314.4 MB/s (3158–3562)** | 2930.4 MB/s (2381–3068) | +13.1% | **3705.4 MB/s (3565–3868)** | 3545.5 MB/s (3176–3745) | +4.5% | 4.49 / 5.62 ms |
| `shadowtls` | **1474.5 MB/s (1207–1516)** | 255.5 MB/s (249–306) | +477.1% | **1942.5 MB/s (1837–2001)** | 418.3 MB/s (407–446) | +364.4% | 4.66 / 32.01 ms |
| `shadowtls-ss2022` | **1335.0 MB/s (1287–1561)** | 348.3 MB/s (323–353) | +283.3% | **1991.4 MB/s (1825–2034)** | 598.2 MB/s (593–616) | +232.9% | 4.21 / 34.71 ms |
| `shadowtls-snell-v6` | **1041.1 MB/s (1015–1074)** | 277.3 MB/s (250–303) | +275.4% | **1794.3 MB/s (1658–1808)** | 507.3 MB/s (499–514) | +253.7% | 4.99 / 38.38 ms |
| `shadowtls-vless-plain` | **3253.6 MB/s (2950–3337)** | 424.8 MB/s (400–458) | +666.0% | **2882.1 MB/s (1883–3885)** | 758.4 MB/s (733–789) | +280.0% | 4.86 / 34.38 ms |
| `shadowtls-vmess` | **1005.3 MB/s (880–1147)** | 278.5 MB/s (266–284) | +260.9% | **1432.1 MB/s (1405–1559)** | 473.2 MB/s (430–483) | +202.6% | 4.82 / 35.52 ms |
| `shadowtls-trojan` | **1431.5 MB/s (1354–1478)** | 313.5 MB/s (312–331) | +356.6% | **1908.8 MB/s (1796–1968)** | 539.4 MB/s (499–553) | +253.9% | 9.26 / 44.88 ms |
| `trusttunnel-h2` | **814.2 MB/s (749–890)** | - | - | **1258.9 MB/s (1249–1335)** | - | - | 4.49 / - ms |
| `trusttunnel-h3` | **302.8 MB/s (289–318)** | - | - | **574.7 MB/s (556–620)** | - | - | 4.58 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1369.8 MB/s (1173–1537) | 778.0 MB/s (764–784) | +76.1% | 1778.2 MB/s (1688–1862) | 1213.9 MB/s (1149–1294) | +46.5% |
| `ss-chacha20` | 951.1 MB/s (783–1071) | 579.7 MB/s (527–618) | +64.1% | 1224.1 MB/s (1140–1272) | 982.7 MB/s (856–1139) | +24.6% |
| `ss-2022` | 1356.0 MB/s (1082–1504) | 901.1 MB/s (710–1035) | +50.5% | 1885.6 MB/s (1696–1959) | 1522.3 MB/s (1477–1569) | +23.9% |
| `ss-2022-multi` | 1445.1 MB/s (1306–1545) | N/A | N/A | 1915.4 MB/s (1909–2007) | N/A | N/A |
| `vless-plain` | 3019.7 MB/s (2918–3398) | 2049.7 MB/s (1890–2120) | +47.3% | 3865.1 MB/s (3837–4130) | 3135.1 MB/s (3034–3307) | +23.3% |
| `vless-tls-vision` | 1185.9 MB/s (1139–1286) | 934.6 MB/s (791–1007) | +26.9% | 1716.1 MB/s (1697–1736) | 1407.0 MB/s (1387–1482) | +22.0% |
| `vless-reality-vision` | 1255.4 MB/s (1139–1341) | 717.3 MB/s (657–785) | +75.0% | 1745.3 MB/s (1639–1814) | 1261.9 MB/s (1222–1323) | +38.3% |
| `trojan-tls` | 1274.3 MB/s (1250–1511) | 1032.3 MB/s (782–1048) | +23.4% | 1932.3 MB/s (1825–2009) | 1503.4 MB/s (1472–1598) | +28.5% |
| `hysteria2` | 366.1 MB/s (329–394) | 252.1 MB/s (217–263) | +45.2% | 379.7 MB/s (361–391) | 305.6 MB/s (302–311) | +24.2% |
| `snell-v6` | 1320.9 MB/s (1051–1337) | 747.3 MB/s (649–871) | +76.7% | 1792.4 MB/s (1700–1835) | 1313.0 MB/s (1296–1339) | +36.5% |
| `vmess` | 1030.6 MB/s (805–1134) | N/A | N/A | 1439.1 MB/s (1352–1506) | N/A | N/A |
| `anytls` | 1161.7 MB/s (774–1243) | N/A | N/A | 1437.2 MB/s (1258–1478) | N/A | N/A |
| `tuic` | 290.0 MB/s (266–341) | N/A | N/A | 327.8 MB/s (323–332) | N/A | N/A |
| `naive` | 917.3 MB/s (740–956) | N/A | N/A | 874.2 MB/s (851–960) | N/A | N/A |
| `http` | 3240.1 MB/s (3124–3338) | N/A | N/A | 3754.5 MB/s (3584–4006) | N/A | N/A |
| `socks` | 3314.4 MB/s (3158–3562) | N/A | N/A | 3705.4 MB/s (3565–3868) | N/A | N/A |
| `shadowtls` | 1474.5 MB/s (1207–1516) | N/A | N/A | 1942.5 MB/s (1837–2001) | N/A | N/A |
| `shadowtls-ss2022` | 1335.0 MB/s (1287–1561) | N/A | N/A | 1991.4 MB/s (1825–2034) | N/A | N/A |
| `shadowtls-snell-v6` | 1041.1 MB/s (1015–1074) | N/A | N/A | 1794.3 MB/s (1658–1808) | N/A | N/A |
| `shadowtls-vless-plain` | 3253.6 MB/s (2950–3337) | N/A | N/A | 2882.1 MB/s (1883–3885) | N/A | N/A |
| `shadowtls-vmess` | 1005.3 MB/s (880–1147) | N/A | N/A | 1432.1 MB/s (1405–1559) | N/A | N/A |
| `shadowtls-trojan` | 1431.5 MB/s (1354–1478) | N/A | N/A | 1908.8 MB/s (1796–1968) | N/A | N/A |
| `trusttunnel-h2` | 814.2 MB/s (749–890) | N/A | N/A | 1258.9 MB/s (1249–1335) | N/A | N/A |
| `trusttunnel-h3` | 302.8 MB/s (289–318) | N/A | N/A | 574.7 MB/s (556–620) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 814.2 MB/s (749–890) | 314.1 MB/s (284–345) | +159.2% | 1258.9 MB/s (1249–1335) | 365.3 MB/s (358–405) | +244.6% | 4.49 / 6.06 ms | 0.844 / 4.531 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1369.8 MB/s (1173–1537) | 822.7 MB/s (777–876) | +66.5% | 1778.2 MB/s (1688–1862) | 1409.8 MB/s (1383–1464) | +26.1% | 4.62 / 4.14 ms |
| `ss-chacha20` | 951.1 MB/s (783–1071) | 673.7 MB/s (664–683) | +41.2% | 1224.1 MB/s (1140–1272) | 1115.9 MB/s (1080–1175) | +9.7% | 4.57 / 5.57 ms |
| `ss-2022` | 1356.0 MB/s (1082–1504) | 1098.5 MB/s (1033–1232) | +23.4% | 1885.6 MB/s (1696–1959) | 1694.1 MB/s (1632–1709) | +11.3% | 5.09 / 4.66 ms |
| `ss-2022-multi` | 1445.1 MB/s (1306–1545) | 1100.6 MB/s (1053–1154) | +31.3% | 1915.4 MB/s (1909–2007) | 1684.7 MB/s (1581–1710) | +13.7% | 4.20 / 4.70 ms |
| `vless-plain` | 3019.7 MB/s (2918–3398) | 761.5 MB/s (584–814) | +296.5% | 3865.1 MB/s (3837–4130) | 2211.1 MB/s (1255–2355) | +74.8% | 4.57 / 4.45 ms |
| `vless-tls-vision` | 1185.9 MB/s (1139–1286) | 741.4 MB/s (739–866) | +60.0% | 1716.1 MB/s (1697–1736) | 1325.6 MB/s (1304–1400) | +29.5% | 10.81 / 7.93 ms |
| `vless-reality-vision` | 1255.4 MB/s (1139–1341) | N/A | N/A | 1745.3 MB/s (1639–1814) | N/A | N/A | 9.18 / N/A ms |
| `trojan-tls` | 1274.3 MB/s (1250–1511) | 1001.1 MB/s (956–1028) | +27.3% | 1932.3 MB/s (1825–2009) | 1467.6 MB/s (1451–1497) | +31.7% | 9.02 / 8.08 ms |
| `hysteria2` | 366.1 MB/s (329–394) | 367.5 MB/s (313–400) | -0.4% | 379.7 MB/s (361–391) | 361.8 MB/s (347–382) | +5.0% | 4.45 / 4.58 ms |
| `snell-v6` | 1320.9 MB/s (1051–1337) | 839.9 MB/s (752–927) | +57.3% | 1792.4 MB/s (1700–1835) | 1336.8 MB/s (1316–1370) | +34.1% | 5.73 / 5.02 ms |
| `vmess` | 1030.6 MB/s (805–1134) | N/A | N/A | 1439.1 MB/s (1352–1506) | N/A | N/A | 4.56 / N/A ms |
| `anytls` | 1161.7 MB/s (774–1243) | N/A | N/A | 1437.2 MB/s (1258–1478) | N/A | N/A | 3.92 / N/A ms |
| `tuic` | 290.0 MB/s (266–341) | N/A | N/A | 327.8 MB/s (323–332) | N/A | N/A | 4.10 / N/A ms |
| `naive` | 917.3 MB/s (740–956) | N/A | N/A | 874.2 MB/s (851–960) | N/A | N/A | 4.88 / N/A ms |
| `http` | 3240.1 MB/s (3124–3338) | N/A | N/A | 3754.5 MB/s (3584–4006) | N/A | N/A | 4.64 / N/A ms |
| `socks` | 3314.4 MB/s (3158–3562) | N/A | N/A | 3705.4 MB/s (3565–3868) | N/A | N/A | 4.49 / N/A ms |
| `shadowtls` | 1474.5 MB/s (1207–1516) | N/A | N/A | 1942.5 MB/s (1837–2001) | N/A | N/A | 4.66 / N/A ms |
| `shadowtls-ss2022` | 1335.0 MB/s (1287–1561) | N/A | N/A | 1991.4 MB/s (1825–2034) | N/A | N/A | 4.21 / N/A ms |
| `shadowtls-snell-v6` | 1041.1 MB/s (1015–1074) | N/A | N/A | 1794.3 MB/s (1658–1808) | N/A | N/A | 4.99 / N/A ms |
| `shadowtls-vless-plain` | 3253.6 MB/s (2950–3337) | N/A | N/A | 2882.1 MB/s (1883–3885) | N/A | N/A | 4.86 / N/A ms |
| `shadowtls-vmess` | 1005.3 MB/s (880–1147) | N/A | N/A | 1432.1 MB/s (1405–1559) | N/A | N/A | 4.82 / N/A ms |
| `shadowtls-trojan` | 1431.5 MB/s (1354–1478) | N/A | N/A | 1908.8 MB/s (1796–1968) | N/A | N/A | 9.26 / N/A ms |
| `trusttunnel-h2` | 814.2 MB/s (749–890) | N/A | N/A | 1258.9 MB/s (1249–1335) | N/A | N/A | 4.49 / N/A ms |
| `trusttunnel-h3` | 302.8 MB/s (289–318) | N/A | N/A | 574.7 MB/s (556–620) | N/A | N/A | 4.58 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1369.8 MB/s (1173–1537) | 483.8 MB/s (435–539) | +183.2% | 1778.2 MB/s (1688–1862) | 1074.2 MB/s (953–1104) | +65.5% | 4.62 / 5.08 ms |
| `ss-chacha20` | 951.1 MB/s (783–1071) | 398.7 MB/s (390–432) | +138.5% | 1224.1 MB/s (1140–1272) | 853.6 MB/s (822–906) | +43.4% | 4.57 / 6.08 ms |
| `ss-2022` | 1356.0 MB/s (1082–1504) | 979.9 MB/s (873–1045) | +38.4% | 1885.6 MB/s (1696–1959) | 1528.9 MB/s (1487–1662) | +23.3% | 5.09 / 5.95 ms |
| `ss-2022-multi` | 1445.1 MB/s (1306–1545) | 1010.8 MB/s (934–1035) | +43.0% | 1915.4 MB/s (1909–2007) | 1498.3 MB/s (1299–1662) | +27.8% | 4.20 / 5.11 ms |
| `vless-plain` | 3019.7 MB/s (2918–3398) | 3129.0 MB/s (2989–3142) | -3.5% | 3865.1 MB/s (3837–4130) | 1972.5 MB/s (1318–2280) | +95.9% | 4.57 / 4.73 ms |
| `vless-tls-vision` | 1185.9 MB/s (1139–1286) | 492.2 MB/s (437–597) | +140.9% | 1716.1 MB/s (1697–1736) | 1067.6 MB/s (943–1170) | +60.7% | 10.81 / 11.26 ms |
| `vless-reality-vision` | 1255.4 MB/s (1139–1341) | N/A | N/A | 1745.3 MB/s (1639–1814) | N/A | N/A | 9.18 / N/A ms |
| `trojan-tls` | 1274.3 MB/s (1250–1511) | 525.8 MB/s (480–647) | +142.4% | 1932.3 MB/s (1825–2009) | 1051.4 MB/s (1011–1122) | +83.8% | 9.02 / 14.93 ms |
| `hysteria2` | 366.1 MB/s (329–394) | 264.2 MB/s (252–278) | +38.5% | 379.7 MB/s (361–391) | 252.3 MB/s (242–258) | +50.5% | 4.45 / 5.04 ms |
| `snell-v6` | 1320.9 MB/s (1051–1337) | 397.6 MB/s (377–511) | +232.2% | 1792.4 MB/s (1700–1835) | 930.6 MB/s (897–1001) | +92.6% | 5.73 / 6.36 ms |
| `vmess` | 1030.6 MB/s (805–1134) | 417.8 MB/s (375–440) | +146.7% | 1439.1 MB/s (1352–1506) | 942.5 MB/s (870–963) | +52.7% | 4.56 / 4.97 ms |
| `anytls` | 1161.7 MB/s (774–1243) | 915.6 MB/s (750–948) | +26.9% | 1437.2 MB/s (1258–1478) | 1245.3 MB/s (1177–1249) | +15.4% | 3.92 / 7.86 ms |
| `tuic` | 290.0 MB/s (266–341) | 216.7 MB/s (215–235) | +33.8% | 327.8 MB/s (323–332) | 226.1 MB/s (225–241) | +45.0% | 4.10 / 5.76 ms |
| `naive` | 917.3 MB/s (740–956) | N/A | N/A | 874.2 MB/s (851–960) | N/A | N/A | 4.88 / N/A ms |
| `http` | 3240.1 MB/s (3124–3338) | 3152.2 MB/s (2798–3188) | +2.8% | 3754.5 MB/s (3584–4006) | 3614.1 MB/s (3594–3829) | +3.9% | 4.64 / 4.83 ms |
| `socks` | 3314.4 MB/s (3158–3562) | 3257.0 MB/s (3021–3477) | +1.8% | 3705.4 MB/s (3565–3868) | 2074.4 MB/s (1909–2327) | +78.6% | 4.49 / 5.92 ms |
| `shadowtls` | 1474.5 MB/s (1207–1516) | 361.0 MB/s (338–374) | +308.4% | 1942.5 MB/s (1837–2001) | 596.9 MB/s (553–638) | +225.4% | 4.66 / 33.74 ms |
| `shadowtls-ss2022` | 1335.0 MB/s (1287–1561) | 488.4 MB/s (465–503) | +173.3% | 1991.4 MB/s (1825–2034) | 722.9 MB/s (699–742) | +175.5% | 4.21 / 30.11 ms |
| `shadowtls-snell-v6` | 1041.1 MB/s (1015–1074) | 341.8 MB/s (330–373) | +204.6% | 1794.3 MB/s (1658–1808) | 578.3 MB/s (565–597) | +210.3% | 4.99 / 31.70 ms |
| `shadowtls-vless-plain` | 3253.6 MB/s (2950–3337) | 413.9 MB/s (371–427) | +686.2% | 2882.1 MB/s (1883–3885) | 667.1 MB/s (649–684) | +332.0% | 4.86 / 32.06 ms |
| `shadowtls-vmess` | 1005.3 MB/s (880–1147) | 341.3 MB/s (324–347) | +194.5% | 1432.1 MB/s (1405–1559) | 561.9 MB/s (552–593) | +154.9% | 4.82 / 29.81 ms |
| `shadowtls-trojan` | 1431.5 MB/s (1354–1478) | 349.2 MB/s (327–367) | +310.0% | 1908.8 MB/s (1796–1968) | 589.5 MB/s (541–601) | +223.8% | 9.26 / 36.22 ms |
| `trusttunnel-h2` | 814.2 MB/s (749–890) | N/A | N/A | 1258.9 MB/s (1249–1335) | N/A | N/A | 4.49 / N/A ms |
| `trusttunnel-h3` | 302.8 MB/s (289–318) | N/A | N/A | 574.7 MB/s (556–620) | N/A | N/A | 4.58 / N/A ms |
