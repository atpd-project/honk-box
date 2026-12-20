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
| `ss-aes256` | **1475.8 MB/s (1298–1552)** | 418.1 MB/s (384–455) | +253.0% | **1932.8 MB/s (1741–2041)** | 808.6 MB/s (782–861) | +139.0% | 4.54 / 5.16 ms |
| `ss-chacha20` | **1035.3 MB/s (781–1079)** | 380.8 MB/s (370–430) | +171.9% | **1161.7 MB/s (1016–1330)** | 712.5 MB/s (645–742) | +63.1% | 4.48 / 5.11 ms |
| `ss-2022` | **1566.6 MB/s (1501–1646)** | 950.6 MB/s (828–1083) | +64.8% | **1922.4 MB/s (1875–2043)** | 1433.3 MB/s (1364–1522) | +34.1% | 4.55 / 6.08 ms |
| `ss-2022-multi` | **1594.8 MB/s (1556–1698)** | 972.9 MB/s (896–1030) | +63.9% | **2034.4 MB/s (1881–2084)** | 1382.9 MB/s (1293–1404) | +47.1% | 4.02 / 4.67 ms |
| `vless-plain` | **3169.4 MB/s (3013–3220)** | 2100.2 MB/s (1950–2205) | +50.9% | **4006.8 MB/s (3901–4203)** | 2671.9 MB/s (2477–2872) | +50.0% | 4.22 / 4.53 ms |
| `vless-tls-vision` | **1271.2 MB/s (1144–1355)** | 521.8 MB/s (494–560) | +143.6% | **1819.4 MB/s (1741–1850)** | 871.3 MB/s (823–943) | +108.8% | 8.42 / 18.30 ms |
| `vless-reality-vision` | **840.6 MB/s (704–1039)** | 547.0 MB/s (516–586) | +53.7% | **1610.5 MB/s (1548–1709)** | 811.3 MB/s (767–858) | +98.5% | 9.55 / 35.97 ms |
| `trojan-tls` | **1512.5 MB/s (1340–1545)** | 532.2 MB/s (484–647) | +184.2% | **1993.8 MB/s (1943–2088)** | 893.4 MB/s (833–975) | +123.2% | 10.93 / 15.44 ms |
| `hysteria2` | **355.1 MB/s (351–398)** | 288.0 MB/s (255–293) | +23.3% | **381.0 MB/s (365–393)** | 289.8 MB/s (261–299) | +31.5% | 4.08 / 5.38 ms |
| `snell-v6` | **1126.3 MB/s (956–1377)** | 330.5 MB/s (320–394) | +240.8% | **1812.3 MB/s (1609–1852)** | 722.6 MB/s (711–751) | +150.8% | 5.17 / 9.82 ms |
| `vmess` | **1009.3 MB/s (785–1082)** | 489.4 MB/s (412–517) | +106.2% | **1514.5 MB/s (1498–1562)** | 833.6 MB/s (784–882) | +81.7% | 4.56 / 4.98 ms |
| `anytls` | **1242.1 MB/s (764–1324)** | 590.0 MB/s (557–670) | +110.5% | **1319.2 MB/s (1171–1409)** | 962.0 MB/s (934–1054) | +37.1% | 5.15 / 8.78 ms |
| `tuic` | **307.9 MB/s (271–331)** | 282.5 MB/s (271–289) | +9.0% | **335.4 MB/s (334–350)** | 268.5 MB/s (261–287) | +24.9% | 3.77 / 5.02 ms |
| `naive` | **943.7 MB/s (794–1021)** | 293.7 MB/s (282–296) | +221.3% | **937.0 MB/s (880–969)** | 379.3 MB/s (366–391) | +147.0% | 4.48 / 9.45 ms |
| `http` | **3445.4 MB/s (3074–3575)** | 2573.6 MB/s (2417–2996) | +33.9% | **4079.3 MB/s (3919–4142)** | 3019.9 MB/s (2913–3214) | +35.1% | 4.48 / 6.72 ms |
| `socks` | **3634.7 MB/s (3502–3725)** | 3210.2 MB/s (2967–3499) | +13.2% | **3975.7 MB/s (3859–4246)** | 3672.0 MB/s (3307–3857) | +8.3% | 4.05 / 6.66 ms |
| `shadowtls` | **1505.7 MB/s (1261–1515)** | 256.4 MB/s (231–269) | +487.2% | **1886.5 MB/s (1703–2022)** | 433.6 MB/s (407–451) | +335.1% | 4.81 / 57.86 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1475.8 MB/s (1298–1552) | 568.7 MB/s (563–751) | +159.5% | 1932.8 MB/s (1741–2041) | 1274.0 MB/s (1205–1310) | +51.7% |
| `ss-chacha20` | 1035.3 MB/s (781–1079) | 670.5 MB/s (540–680) | +54.4% | 1161.7 MB/s (1016–1330) | 1120.5 MB/s (1033–1149) | +3.7% |
| `ss-2022` | 1566.6 MB/s (1501–1646) | 778.9 MB/s (710–940) | +101.1% | 1922.4 MB/s (1875–2043) | 1572.7 MB/s (1474–1631) | +22.2% |
| `ss-2022-multi` | 1594.8 MB/s (1556–1698) | N/A | N/A | 2034.4 MB/s (1881–2084) | N/A | N/A |
| `vless-plain` | 3169.4 MB/s (3013–3220) | 2114.4 MB/s (2047–2207) | +49.9% | 4006.8 MB/s (3901–4203) | 3257.0 MB/s (3083–3387) | +23.0% |
| `vless-tls-vision` | 1271.2 MB/s (1144–1355) | 749.0 MB/s (722–1073) | +69.7% | 1819.4 MB/s (1741–1850) | 1481.3 MB/s (1357–1501) | +22.8% |
| `vless-reality-vision` | 840.6 MB/s (704–1039) | N/A | N/A | 1610.5 MB/s (1548–1709) | N/A | N/A |
| `trojan-tls` | 1512.5 MB/s (1340–1545) | 768.0 MB/s (748–1098) | +96.9% | 1993.8 MB/s (1943–2088) | 1494.4 MB/s (1371–1581) | +33.4% |
| `hysteria2` | 355.1 MB/s (351–398) | 257.1 MB/s (240–269) | +38.1% | 381.0 MB/s (365–393) | 311.0 MB/s (302–316) | +22.5% |
| `snell-v6` | 1126.3 MB/s (956–1377) | 867.5 MB/s (649–885) | +29.8% | 1812.3 MB/s (1609–1852) | 1321.0 MB/s (1313–1335) | +37.2% |
| `vmess` | 1009.3 MB/s (785–1082) | N/A | N/A | 1514.5 MB/s (1498–1562) | N/A | N/A |
| `anytls` | 1242.1 MB/s (764–1324) | N/A | N/A | 1319.2 MB/s (1171–1409) | N/A | N/A |
| `tuic` | 307.9 MB/s (271–331) | N/A | N/A | 335.4 MB/s (334–350) | N/A | N/A |
| `naive` | 943.7 MB/s (794–1021) | N/A | N/A | 937.0 MB/s (880–969) | N/A | N/A |
| `http` | 3445.4 MB/s (3074–3575) | N/A | N/A | 4079.3 MB/s (3919–4142) | N/A | N/A |
| `socks` | 3634.7 MB/s (3502–3725) | N/A | N/A | 3975.7 MB/s (3859–4246) | N/A | N/A |
| `shadowtls` | 1505.7 MB/s (1261–1515) | N/A | N/A | 1886.5 MB/s (1703–2022) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1475.8 MB/s (1298–1552) | 832.1 MB/s (800–883) | +77.4% | 1932.8 MB/s (1741–2041) | 1468.7 MB/s (1440–1532) | +31.6% | 4.54 / 3.99 ms |
| `ss-chacha20` | 1035.3 MB/s (781–1079) | 773.0 MB/s (748–773) | +33.9% | 1161.7 MB/s (1016–1330) | 1158.5 MB/s (1149–1173) | +0.3% | 4.48 / 5.19 ms |
| `ss-2022` | 1566.6 MB/s (1501–1646) | 1013.4 MB/s (978–1150) | +54.6% | 1922.4 MB/s (1875–2043) | 1659.3 MB/s (1622–1686) | +15.9% | 4.55 / 4.52 ms |
| `ss-2022-multi` | 1594.8 MB/s (1556–1698) | 1145.5 MB/s (1076–1149) | +39.2% | 2034.4 MB/s (1881–2084) | 1643.4 MB/s (1306–1747) | +23.8% | 4.02 / 4.87 ms |
| `vless-plain` | 3169.4 MB/s (3013–3220) | 1588.6 MB/s (1575–1601) | +99.5% | 4006.8 MB/s (3901–4203) | 2742.8 MB/s (2428–2858) | +46.1% | 4.22 / 4.15 ms |
| `vless-tls-vision` | 1271.2 MB/s (1144–1355) | 778.1 MB/s (753–785) | +63.4% | 1819.4 MB/s (1741–1850) | 1424.0 MB/s (1418–1443) | +27.8% | 8.42 / 7.57 ms |
| `vless-reality-vision` | 840.6 MB/s (704–1039) | N/A | N/A | 1610.5 MB/s (1548–1709) | N/A | N/A | 9.55 / N/A ms |
| `trojan-tls` | 1512.5 MB/s (1340–1545) | 1022.2 MB/s (993–1035) | +48.0% | 1993.8 MB/s (1943–2088) | 1596.0 MB/s (1571–1647) | +24.9% | 10.93 / 6.22 ms |
| `hysteria2` | 355.1 MB/s (351–398) | 369.7 MB/s (323–432) | -3.9% | 381.0 MB/s (365–393) | 373.5 MB/s (350–383) | +2.0% | 4.08 / 4.49 ms |
| `snell-v6` | 1126.3 MB/s (956–1377) | 817.8 MB/s (802–988) | +37.7% | 1812.3 MB/s (1609–1852) | 1420.0 MB/s (1379–1454) | +27.6% | 5.17 / 5.73 ms |
| `vmess` | 1009.3 MB/s (785–1082) | N/A | N/A | 1514.5 MB/s (1498–1562) | N/A | N/A | 4.56 / N/A ms |
| `anytls` | 1242.1 MB/s (764–1324) | N/A | N/A | 1319.2 MB/s (1171–1409) | N/A | N/A | 5.15 / N/A ms |
| `tuic` | 307.9 MB/s (271–331) | N/A | N/A | 335.4 MB/s (334–350) | N/A | N/A | 3.77 / N/A ms |
| `naive` | 943.7 MB/s (794–1021) | N/A | N/A | 937.0 MB/s (880–969) | N/A | N/A | 4.48 / N/A ms |
| `http` | 3445.4 MB/s (3074–3575) | N/A | N/A | 4079.3 MB/s (3919–4142) | N/A | N/A | 4.48 / N/A ms |
| `socks` | 3634.7 MB/s (3502–3725) | N/A | N/A | 3975.7 MB/s (3859–4246) | N/A | N/A | 4.05 / N/A ms |
| `shadowtls` | 1505.7 MB/s (1261–1515) | N/A | N/A | 1886.5 MB/s (1703–2022) | N/A | N/A | 4.81 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1475.8 MB/s (1298–1552) | 576.4 MB/s (433–641) | +156.0% | 1932.8 MB/s (1741–2041) | 1092.0 MB/s (1044–1145) | +77.0% | 4.54 / 4.14 ms |
| `ss-chacha20` | 1035.3 MB/s (781–1079) | 495.3 MB/s (457–581) | +109.0% | 1161.7 MB/s (1016–1330) | 929.8 MB/s (867–939) | +24.9% | 4.48 / 5.01 ms |
| `ss-2022` | 1566.6 MB/s (1501–1646) | 1110.0 MB/s (988–1178) | +41.1% | 1922.4 MB/s (1875–2043) | 1598.7 MB/s (1563–1679) | +20.2% | 4.55 / 4.89 ms |
| `ss-2022-multi` | 1594.8 MB/s (1556–1698) | 960.9 MB/s (872–1043) | +66.0% | 2034.4 MB/s (1881–2084) | 1591.4 MB/s (1355–1657) | +27.8% | 4.02 / 4.03 ms |
| `vless-plain` | 3169.4 MB/s (3013–3220) | 3184.1 MB/s (2886–3539) | -0.5% | 4006.8 MB/s (3901–4203) | 3798.8 MB/s (3526–4001) | +5.5% | 4.22 / 5.63 ms |
| `vless-tls-vision` | 1271.2 MB/s (1144–1355) | 518.6 MB/s (455–570) | +145.1% | 1819.4 MB/s (1741–1850) | 1139.3 MB/s (1076–1221) | +59.7% | 8.42 / 10.57 ms |
| `vless-reality-vision` | 840.6 MB/s (704–1039) | N/A | N/A | 1610.5 MB/s (1548–1709) | N/A | N/A | 9.55 / N/A ms |
| `trojan-tls` | 1512.5 MB/s (1340–1545) | 534.1 MB/s (513–655) | +183.2% | 1993.8 MB/s (1943–2088) | 1082.8 MB/s (1004–1188) | +84.1% | 10.93 / 12.97 ms |
| `hysteria2` | 355.1 MB/s (351–398) | 278.7 MB/s (261–289) | +27.4% | 381.0 MB/s (365–393) | 255.7 MB/s (254–265) | +49.0% | 4.08 / 5.50 ms |
| `snell-v6` | 1126.3 MB/s (956–1377) | 494.0 MB/s (413–539) | +128.0% | 1812.3 MB/s (1609–1852) | 1004.5 MB/s (977–1027) | +80.4% | 5.17 / 4.93 ms |
| `vmess` | 1009.3 MB/s (785–1082) | 438.1 MB/s (417–498) | +130.4% | 1514.5 MB/s (1498–1562) | 787.0 MB/s (705–828) | +92.4% | 4.56 / 8.24 ms |
| `anytls` | 1242.1 MB/s (764–1324) | 953.5 MB/s (811–980) | +30.3% | 1319.2 MB/s (1171–1409) | 1330.4 MB/s (1256–1395) | -0.8% | 5.15 / 7.74 ms |
| `tuic` | 307.9 MB/s (271–331) | 217.1 MB/s (213–220) | +41.8% | 335.4 MB/s (334–350) | 226.9 MB/s (224–244) | +47.8% | 3.77 / 5.65 ms |
| `naive` | 943.7 MB/s (794–1021) | N/A | N/A | 937.0 MB/s (880–969) | N/A | N/A | 4.48 / N/A ms |
| `http` | 3445.4 MB/s (3074–3575) | 3517.4 MB/s (3127–3643) | -2.0% | 4079.3 MB/s (3919–4142) | 3807.2 MB/s (3537–4102) | +7.1% | 4.48 / 5.68 ms |
| `socks` | 3634.7 MB/s (3502–3725) | 3435.4 MB/s (2958–3496) | +5.8% | 3975.7 MB/s (3859–4246) | 2165.9 MB/s (1872–3826) | +83.6% | 4.05 / 4.88 ms |
| `shadowtls` | 1505.7 MB/s (1261–1515) | 375.5 MB/s (359–388) | +301.0% | 1886.5 MB/s (1703–2022) | 601.1 MB/s (580–622) | +213.9% | 4.81 / 48.26 ms |
