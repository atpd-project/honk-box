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
| `ss-aes256` | **1612.7 MB/s (1247–1658)** | 436.4 MB/s (425–452) | +269.6% | **1899.1 MB/s (1827–1967)** | 767.5 MB/s (738–787) | +147.4% | 6.33 / 7.25 ms |
| `ss-chacha20` | **1011.0 MB/s (778–1042)** | 411.6 MB/s (408–486) | +145.6% | **1127.7 MB/s (1113–1251)** | 674.4 MB/s (667–762) | +67.2% | 4.09 / 8.77 ms |
| `ss-2022` | **1546.6 MB/s (1300–1593)** | 910.9 MB/s (675–1064) | +69.8% | **1990.5 MB/s (1737–2175)** | 1326.7 MB/s (1307–1409) | +50.0% | 4.80 / 7.32 ms |
| `ss-2022-multi` | **1638.2 MB/s (1352–1678)** | 898.5 MB/s (862–980) | +82.3% | **1974.7 MB/s (1880–2116)** | 1317.1 MB/s (1251–1324) | +49.9% | 4.35 / 9.24 ms |
| `vless-plain` | **3484.1 MB/s (3336–3524)** | 2028.1 MB/s (1939–2048) | +71.8% | **3968.9 MB/s (3661–4024)** | 2627.1 MB/s (2265–2853) | +51.1% | 4.54 / 6.97 ms |
| `vless-tls-vision` | **1447.4 MB/s (1313–1499)** | 542.1 MB/s (483–644) | +167.0% | **1907.6 MB/s (1831–2023)** | 777.6 MB/s (746–833) | +145.3% | 10.71 / 21.41 ms |
| `vless-reality-vision` | **1226.5 MB/s (1146–1304)** | 525.6 MB/s (496–537) | +133.3% | **1737.2 MB/s (1629–1788)** | 784.9 MB/s (718–852) | +121.3% | 10.75 / 43.97 ms |
| `trojan-tls` | **1414.6 MB/s (1412–1516)** | 532.9 MB/s (495–598) | +165.4% | **1837.1 MB/s (1710–1977)** | 842.8 MB/s (809–950) | +118.0% | 10.65 / 21.77 ms |
| `hysteria2` | **315.8 MB/s (275–325)** | 262.8 MB/s (248–268) | +20.2% | **336.2 MB/s (315–344)** | 248.4 MB/s (236–257) | +35.3% | 4.18 / 6.07 ms |
| `snell-v6` | **1044.3 MB/s (1013–1302)** | 360.5 MB/s (349–376) | +189.7% | **1655.3 MB/s (1563–1679)** | 663.0 MB/s (617–672) | +149.7% | 5.51 / 7.51 ms |
| `vmess` | **910.9 MB/s (816–1039)** | 387.6 MB/s (376–475) | +135.0% | **1393.7 MB/s (1123–1412)** | 800.4 MB/s (788–820) | +74.1% | 5.50 / 10.33 ms |
| `anytls` | **1190.6 MB/s (704–1297)** | 491.5 MB/s (478–513) | +142.2% | **1515.4 MB/s (1356–1660)** | 881.3 MB/s (801–909) | +72.0% | 4.83 / 11.73 ms |
| `tuic` | **273.0 MB/s (252–280)** | 236.7 MB/s (205–257) | +15.3% | **306.4 MB/s (274–309)** | 255.8 MB/s (247–276) | +19.8% | 4.42 / 5.76 ms |
| `naive` | **856.6 MB/s (780–889)** | 292.2 MB/s (272–306) | +193.2% | **636.9 MB/s (605–762)** | 376.1 MB/s (368–387) | +69.3% | 4.38 / 10.02 ms |
| `http` | **3130.8 MB/s (2712–3547)** | 3177.7 MB/s (2954–3370) | -1.5% | **3934.7 MB/s (3753–3995)** | 3523.8 MB/s (3354–3603) | +11.7% | 5.51 / 7.75 ms |
| `socks` | **3451.9 MB/s (3177–3598)** | 2422.8 MB/s (2086–2660) | +42.5% | **3752.8 MB/s (3421–3930)** | 2508.0 MB/s (2436–2532) | +49.6% | 5.40 / 7.87 ms |
| `shadowtls` | **529.0 MB/s (520–585)** | 239.6 MB/s (219–258) | +120.8% | **835.7 MB/s (783–864)** | 420.3 MB/s (399–438) | +98.8% | 28.63 / 37.99 ms |
| `shadowtls-ss2022` | **513.6 MB/s (497–534)** | 341.0 MB/s (327–395) | +50.6% | **768.4 MB/s (759–795)** | 606.0 MB/s (561–641) | +26.8% | 29.41 / 36.47 ms |
| `shadowtls-snell-v6` | **503.4 MB/s (471–536)** | 282.8 MB/s (269–293) | +78.0% | **758.6 MB/s (679–794)** | 493.2 MB/s (463–529) | +53.8% | 26.73 / 41.41 ms |
| `shadowtls-vless-plain` | **442.0 MB/s (414–488)** | 411.3 MB/s (383–446) | +7.5% | **756.8 MB/s (675–839)** | 745.9 MB/s (711–792) | +1.5% | 28.52 / 39.02 ms |
| `shadowtls-vmess` | **517.8 MB/s (499–535)** | 265.2 MB/s (253–294) | +95.3% | **768.2 MB/s (754–775)** | 436.4 MB/s (401–458) | +76.0% | 27.86 / 35.96 ms |
| `shadowtls-trojan` | **509.8 MB/s (484–530)** | 315.9 MB/s (307–350) | +61.4% | **783.4 MB/s (774–811)** | 537.8 MB/s (513–542) | +45.7% | 36.81 / 51.49 ms |
| `trusttunnel-h2` | **779.3 MB/s (734–821)** | - | - | **1225.2 MB/s (1204–1266)** | - | - | 4.78 / - ms |
| `trusttunnel-h3` | **302.1 MB/s (274–309)** | - | - | **546.7 MB/s (533–554)** | - | - | 4.66 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1612.7 MB/s (1247–1658) | 612.3 MB/s (493–761) | +163.4% | 1899.1 MB/s (1827–1967) | 1252.9 MB/s (1139–1332) | +51.6% |
| `ss-chacha20` | 1011.0 MB/s (778–1042) | 677.7 MB/s (661–682) | +49.2% | 1127.7 MB/s (1113–1251) | 1059.6 MB/s (1036–1091) | +6.4% |
| `ss-2022` | 1546.6 MB/s (1300–1593) | 993.8 MB/s (799–1050) | +55.6% | 1990.5 MB/s (1737–2175) | 1554.7 MB/s (1461–1566) | +28.0% |
| `ss-2022-multi` | 1638.2 MB/s (1352–1678) | N/A | N/A | 1974.7 MB/s (1880–2116) | N/A | N/A |
| `vless-plain` | 3484.1 MB/s (3336–3524) | 1846.9 MB/s (1580–1978) | +88.6% | 3968.9 MB/s (3661–4024) | 3097.6 MB/s (2818–3288) | +28.1% |
| `vless-tls-vision` | 1447.4 MB/s (1313–1499) | 975.2 MB/s (865–1005) | +48.4% | 1907.6 MB/s (1831–2023) | 1490.4 MB/s (1412–1503) | +28.0% |
| `vless-reality-vision` | 1226.5 MB/s (1146–1304) | 707.6 MB/s (692–776) | +73.3% | 1737.2 MB/s (1629–1788) | 1237.4 MB/s (1186–1285) | +40.4% |
| `trojan-tls` | 1414.6 MB/s (1412–1516) | 730.9 MB/s (672–963) | +93.5% | 1837.1 MB/s (1710–1977) | 1463.7 MB/s (1421–1576) | +25.5% |
| `hysteria2` | 315.8 MB/s (275–325) | 257.5 MB/s (244–259) | +22.6% | 336.2 MB/s (315–344) | 303.2 MB/s (294–314) | +10.9% |
| `snell-v6` | 1044.3 MB/s (1013–1302) | 641.7 MB/s (598–886) | +62.7% | 1655.3 MB/s (1563–1679) | 1273.7 MB/s (1256–1336) | +30.0% |
| `vmess` | 910.9 MB/s (816–1039) | N/A | N/A | 1393.7 MB/s (1123–1412) | N/A | N/A |
| `anytls` | 1190.6 MB/s (704–1297) | N/A | N/A | 1515.4 MB/s (1356–1660) | N/A | N/A |
| `tuic` | 273.0 MB/s (252–280) | N/A | N/A | 306.4 MB/s (274–309) | N/A | N/A |
| `naive` | 856.6 MB/s (780–889) | N/A | N/A | 636.9 MB/s (605–762) | N/A | N/A |
| `http` | 3130.8 MB/s (2712–3547) | N/A | N/A | 3934.7 MB/s (3753–3995) | N/A | N/A |
| `socks` | 3451.9 MB/s (3177–3598) | N/A | N/A | 3752.8 MB/s (3421–3930) | N/A | N/A |
| `shadowtls` | 529.0 MB/s (520–585) | N/A | N/A | 835.7 MB/s (783–864) | N/A | N/A |
| `shadowtls-ss2022` | 513.6 MB/s (497–534) | N/A | N/A | 768.4 MB/s (759–795) | N/A | N/A |
| `shadowtls-snell-v6` | 503.4 MB/s (471–536) | N/A | N/A | 758.6 MB/s (679–794) | N/A | N/A |
| `shadowtls-vless-plain` | 442.0 MB/s (414–488) | N/A | N/A | 756.8 MB/s (675–839) | N/A | N/A |
| `shadowtls-vmess` | 517.8 MB/s (499–535) | N/A | N/A | 768.2 MB/s (754–775) | N/A | N/A |
| `shadowtls-trojan` | 509.8 MB/s (484–530) | N/A | N/A | 783.4 MB/s (774–811) | N/A | N/A |
| `trusttunnel-h2` | 779.3 MB/s (734–821) | N/A | N/A | 1225.2 MB/s (1204–1266) | N/A | N/A |
| `trusttunnel-h3` | 302.1 MB/s (274–309) | N/A | N/A | 546.7 MB/s (533–554) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 779.3 MB/s (734–821) | 326.9 MB/s (314–334) | +138.4% | 1225.2 MB/s (1204–1266) | 407.5 MB/s (399–431) | +200.6% | 4.78 / 4.95 ms | 0.938 / 4.625 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1612.7 MB/s (1247–1658) | 889.3 MB/s (763–979) | +81.3% | 1899.1 MB/s (1827–1967) | 1355.9 MB/s (1320–1439) | +40.1% | 6.33 / 4.06 ms |
| `ss-chacha20` | 1011.0 MB/s (778–1042) | 720.9 MB/s (711–764) | +40.2% | 1127.7 MB/s (1113–1251) | 1124.5 MB/s (1097–1161) | +0.3% | 4.09 / 4.64 ms |
| `ss-2022` | 1546.6 MB/s (1300–1593) | 1023.4 MB/s (969–1211) | +51.1% | 1990.5 MB/s (1737–2175) | 1652.7 MB/s (1568–1688) | +20.4% | 4.80 / 4.67 ms |
| `ss-2022-multi` | 1638.2 MB/s (1352–1678) | 1153.2 MB/s (1090–1180) | +42.1% | 1974.7 MB/s (1880–2116) | 1674.1 MB/s (1627–1691) | +18.0% | 4.35 / 5.19 ms |
| `vless-plain` | 3484.1 MB/s (3336–3524) | 1475.6 MB/s (1392–1500) | +136.1% | 3968.9 MB/s (3661–4024) | 2060.5 MB/s (1880–2113) | +92.6% | 4.54 / 4.80 ms |
| `vless-tls-vision` | 1447.4 MB/s (1313–1499) | 770.3 MB/s (737–820) | +87.9% | 1907.6 MB/s (1831–2023) | 1333.9 MB/s (1329–1400) | +43.0% | 10.71 / 6.85 ms |
| `vless-reality-vision` | 1226.5 MB/s (1146–1304) | N/A | N/A | 1737.2 MB/s (1629–1788) | N/A | N/A | 10.75 / N/A ms |
| `trojan-tls` | 1414.6 MB/s (1412–1516) | 991.3 MB/s (980–1000) | +42.7% | 1837.1 MB/s (1710–1977) | 1484.9 MB/s (1378–1576) | +23.7% | 10.65 / 6.36 ms |
| `hysteria2` | 315.8 MB/s (275–325) | 323.4 MB/s (311–340) | -2.3% | 336.2 MB/s (315–344) | 325.4 MB/s (317–336) | +3.3% | 4.18 / 5.25 ms |
| `snell-v6` | 1044.3 MB/s (1013–1302) | 840.2 MB/s (796–903) | +24.3% | 1655.3 MB/s (1563–1679) | 1371.7 MB/s (1312–1403) | +20.7% | 5.51 / 5.10 ms |
| `vmess` | 910.9 MB/s (816–1039) | N/A | N/A | 1393.7 MB/s (1123–1412) | N/A | N/A | 5.50 / N/A ms |
| `anytls` | 1190.6 MB/s (704–1297) | N/A | N/A | 1515.4 MB/s (1356–1660) | N/A | N/A | 4.83 / N/A ms |
| `tuic` | 273.0 MB/s (252–280) | N/A | N/A | 306.4 MB/s (274–309) | N/A | N/A | 4.42 / N/A ms |
| `naive` | 856.6 MB/s (780–889) | N/A | N/A | 636.9 MB/s (605–762) | N/A | N/A | 4.38 / N/A ms |
| `http` | 3130.8 MB/s (2712–3547) | N/A | N/A | 3934.7 MB/s (3753–3995) | N/A | N/A | 5.51 / N/A ms |
| `socks` | 3451.9 MB/s (3177–3598) | N/A | N/A | 3752.8 MB/s (3421–3930) | N/A | N/A | 5.40 / N/A ms |
| `shadowtls` | 529.0 MB/s (520–585) | N/A | N/A | 835.7 MB/s (783–864) | N/A | N/A | 28.63 / N/A ms |
| `shadowtls-ss2022` | 513.6 MB/s (497–534) | N/A | N/A | 768.4 MB/s (759–795) | N/A | N/A | 29.41 / N/A ms |
| `shadowtls-snell-v6` | 503.4 MB/s (471–536) | N/A | N/A | 758.6 MB/s (679–794) | N/A | N/A | 26.73 / N/A ms |
| `shadowtls-vless-plain` | 442.0 MB/s (414–488) | N/A | N/A | 756.8 MB/s (675–839) | N/A | N/A | 28.52 / N/A ms |
| `shadowtls-vmess` | 517.8 MB/s (499–535) | N/A | N/A | 768.2 MB/s (754–775) | N/A | N/A | 27.86 / N/A ms |
| `shadowtls-trojan` | 509.8 MB/s (484–530) | N/A | N/A | 783.4 MB/s (774–811) | N/A | N/A | 36.81 / N/A ms |
| `trusttunnel-h2` | 779.3 MB/s (734–821) | N/A | N/A | 1225.2 MB/s (1204–1266) | N/A | N/A | 4.78 / N/A ms |
| `trusttunnel-h3` | 302.1 MB/s (274–309) | N/A | N/A | 546.7 MB/s (533–554) | N/A | N/A | 4.66 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1612.7 MB/s (1247–1658) | 492.2 MB/s (423–558) | +227.6% | 1899.1 MB/s (1827–1967) | 1024.0 MB/s (965–1197) | +85.5% | 6.33 / 5.30 ms |
| `ss-chacha20` | 1011.0 MB/s (778–1042) | 481.8 MB/s (452–537) | +109.8% | 1127.7 MB/s (1113–1251) | 891.0 MB/s (859–949) | +26.6% | 4.09 / 4.19 ms |
| `ss-2022` | 1546.6 MB/s (1300–1593) | 993.6 MB/s (868–1045) | +55.7% | 1990.5 MB/s (1737–2175) | 1470.3 MB/s (1346–1578) | +35.4% | 4.80 / 4.53 ms |
| `ss-2022-multi` | 1638.2 MB/s (1352–1678) | 903.4 MB/s (847–968) | +81.3% | 1974.7 MB/s (1880–2116) | 1414.6 MB/s (1307–1587) | +39.6% | 4.35 / 7.38 ms |
| `vless-plain` | 3484.1 MB/s (3336–3524) | 3181.6 MB/s (2121–3465) | +9.5% | 3968.9 MB/s (3661–4024) | 3750.4 MB/s (3335–3963) | +5.8% | 4.54 / 5.80 ms |
| `vless-tls-vision` | 1447.4 MB/s (1313–1499) | 555.5 MB/s (549–588) | +160.6% | 1907.6 MB/s (1831–2023) | 1065.8 MB/s (1000–1152) | +79.0% | 10.71 / 11.50 ms |
| `vless-reality-vision` | 1226.5 MB/s (1146–1304) | 546.1 MB/s (472–565) | +124.6% | 1737.2 MB/s (1629–1788) | 1100.9 MB/s (1047–1147) | +57.8% | 10.75 / 16.86 ms |
| `trojan-tls` | 1414.6 MB/s (1412–1516) | 517.9 MB/s (476–595) | +173.2% | 1837.1 MB/s (1710–1977) | 1095.2 MB/s (1081–1163) | +67.7% | 10.65 / 11.11 ms |
| `hysteria2` | 315.8 MB/s (275–325) | 256.3 MB/s (247–259) | +23.2% | 336.2 MB/s (315–344) | 233.4 MB/s (225–235) | +44.0% | 4.18 / 5.00 ms |
| `snell-v6` | 1044.3 MB/s (1013–1302) | 495.4 MB/s (381–544) | +110.8% | 1655.3 MB/s (1563–1679) | 941.0 MB/s (851–969) | +75.9% | 5.51 / 8.20 ms |
| `vmess` | 910.9 MB/s (816–1039) | 540.9 MB/s (459–576) | +68.4% | 1393.7 MB/s (1123–1412) | 918.7 MB/s (900–1029) | +51.7% | 5.50 / 5.66 ms |
| `anytls` | 1190.6 MB/s (704–1297) | 944.6 MB/s (928–983) | +26.0% | 1515.4 MB/s (1356–1660) | 1293.6 MB/s (1275–1310) | +17.1% | 4.83 / 4.18 ms |
| `tuic` | 273.0 MB/s (252–280) | 209.2 MB/s (207–222) | +30.5% | 306.4 MB/s (274–309) | 219.8 MB/s (219–226) | +39.4% | 4.42 / 4.87 ms |
| `naive` | 856.6 MB/s (780–889) | 477.5 MB/s (455–503) | +79.4% | 636.9 MB/s (605–762) | 442.5 MB/s (344–501) | +43.9% | 4.38 / 6.57 ms |
| `http` | 3130.8 MB/s (2712–3547) | 3185.1 MB/s (1937–3471) | -1.7% | 3934.7 MB/s (3753–3995) | 3344.0 MB/s (1375–3710) | +17.7% | 5.51 / 4.97 ms |
| `socks` | 3451.9 MB/s (3177–3598) | 3195.5 MB/s (3073–3397) | +8.0% | 3752.8 MB/s (3421–3930) | 1996.5 MB/s (1678–3644) | +88.0% | 5.40 / 6.20 ms |
| `shadowtls` | 529.0 MB/s (520–585) | 369.7 MB/s (349–381) | +43.1% | 835.7 MB/s (783–864) | 625.3 MB/s (570–634) | +33.6% | 28.63 / 32.32 ms |
| `shadowtls-ss2022` | 513.6 MB/s (497–534) | 489.9 MB/s (482–501) | +4.8% | 768.4 MB/s (759–795) | 730.6 MB/s (715–740) | +5.2% | 29.41 / 28.43 ms |
| `shadowtls-snell-v6` | 503.4 MB/s (471–536) | 352.1 MB/s (343–380) | +43.0% | 758.6 MB/s (679–794) | 587.8 MB/s (555–598) | +29.1% | 26.73 / 32.02 ms |
| `shadowtls-vless-plain` | 442.0 MB/s (414–488) | 408.8 MB/s (395–420) | +8.1% | 756.8 MB/s (675–839) | 698.9 MB/s (685–718) | +8.3% | 28.52 / 23.14 ms |
| `shadowtls-vmess` | 517.8 MB/s (499–535) | 336.1 MB/s (332–351) | +54.1% | 768.2 MB/s (754–775) | 459.7 MB/s (437–473) | +67.1% | 27.86 / 34.37 ms |
| `shadowtls-trojan` | 509.8 MB/s (484–530) | 351.0 MB/s (328–370) | +45.2% | 783.4 MB/s (774–811) | 609.1 MB/s (593–613) | +28.6% | 36.81 / 32.36 ms |
| `trusttunnel-h2` | 779.3 MB/s (734–821) | N/A | N/A | 1225.2 MB/s (1204–1266) | N/A | N/A | 4.78 / N/A ms |
| `trusttunnel-h3` | 302.1 MB/s (274–309) | N/A | N/A | 546.7 MB/s (533–554) | N/A | N/A | 4.66 / N/A ms |
