## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `Intel(R) Xeon(R) 6975P-C` (4 vCPU, 15.3 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2423.7 MB/s (2208–2533)** | 1195.0 MB/s (1047–1260) | +102.8% | **2987.1 MB/s (2684–3078)** | 1729.7 MB/s (1641–1774) | +72.7% | 2.34 / 3.27 ms |
| `ss-chacha20` | **1125.5 MB/s (992–1316)** | 876.1 MB/s (852–969) | +28.5% | **1511.9 MB/s (1382–1673)** | 1274.4 MB/s (1193–1325) | +18.6% | 2.56 / 3.06 ms |
| `ss-2022` | **1782.7 MB/s (1758–1802)** | 1769.3 MB/s (1435–1969) | +0.8% | **2535.3 MB/s (2381–2628)** | 2148.0 MB/s (2139–2333) | +18.0% | 2.35 / 5.14 ms |
| `ss-2022-multi` | **2132.3 MB/s (1608–2195)** | 1535.5 MB/s (1421–1840) | +38.9% | **2673.6 MB/s (2210–2768)** | 2351.7 MB/s (2242–2443) | +13.7% | 2.21 / 3.28 ms |
| `vless-plain` | **5077.9 MB/s (4974–5432)** | 3037.7 MB/s (2397–3428) | +67.2% | **5797.9 MB/s (4924–6283)** | 3939.7 MB/s (3648–4140) | +47.2% | 2.31 / 3.32 ms |
| `vless-tls-vision` | **2189.8 MB/s (2050–2251)** | 1293.1 MB/s (1255–1359) | +69.4% | **2675.9 MB/s (2572–2766)** | 1753.8 MB/s (1596–1815) | +52.6% | 5.86 / 11.24 ms |
| `vless-reality-vision` | **2257.9 MB/s (1941–2387)** | 1248.6 MB/s (1120–1290) | +80.8% | **2629.1 MB/s (2367–2780)** | 1551.1 MB/s (1479–1644) | +69.5% | 6.17 / 26.16 ms |
| `trojan-tls` | **2234.0 MB/s (2007–2391)** | 1424.8 MB/s (1212–1476) | +56.8% | **2912.0 MB/s (2593–3054)** | 1816.6 MB/s (1790–1884) | +60.3% | 6.35 / 6.78 ms |
| `hysteria2` | **849.6 MB/s (766–893)** | 537.1 MB/s (513–551) | +58.2% | **804.3 MB/s (788–819)** | 458.7 MB/s (448–472) | +75.4% | 2.68 / 3.39 ms |
| `snell-v6` | **1988.8 MB/s (1960–2120)** | 1002.1 MB/s (936–1032) | +98.5% | **2693.0 MB/s (2317–2796)** | 1484.9 MB/s (1389–1522) | +81.4% | 2.69 / 3.31 ms |
| `vmess` | **1643.1 MB/s (1448–1759)** | 1167.2 MB/s (1072–1357) | +40.8% | **2319.4 MB/s (2299–2362)** | 1755.0 MB/s (1735–1824) | +32.2% | 2.45 / 5.60 ms |
| `anytls` | **1552.0 MB/s (1040–1783)** | 1210.9 MB/s (1124–1340) | +28.2% | **2108.1 MB/s (1705–2124)** | 1939.5 MB/s (1786–2024) | +8.7% | 2.51 / 2.90 ms |
| `tuic` | **664.3 MB/s (631–715)** | 531.1 MB/s (489–562) | +25.1% | **662.3 MB/s (627–696)** | 463.6 MB/s (458–475) | +42.8% | 2.20 / 2.90 ms |
| `naive` | **1582.5 MB/s (1432–1637)** | 837.1 MB/s (789–855) | +89.1% | **1617.1 MB/s (1526–1644)** | 991.0 MB/s (953–1024) | +63.2% | 2.47 / 4.60 ms |
| `http` | **4932.9 MB/s (4283–5289)** | 4469.9 MB/s (3922–4752) | +10.4% | **5841.5 MB/s (5272–6263)** | 5770.1 MB/s (5069–5786) | +1.2% | 2.66 / 3.39 ms |
| `socks` | **4743.5 MB/s (4268–4909)** | 4604.5 MB/s (4074–4762) | +3.0% | **5769.5 MB/s (5381–6090)** | 5054.5 MB/s (4637–5492) | +14.1% | 2.28 / 2.95 ms |
| `shadowtls` | **879.2 MB/s (827–902)** | 606.6 MB/s (482–612) | +45.0% | **1112.5 MB/s (1098–1137)** | 783.2 MB/s (781–824) | +42.1% | 17.59 / 24.11 ms |
| `shadowtls-ss2022` | **761.1 MB/s (713–780)** | 708.8 MB/s (684–758) | +7.4% | **986.0 MB/s (954–1009)** | 967.2 MB/s (915–1014) | +1.9% | 17.50 / 20.02 ms |
| `shadowtls-snell-v6` | **800.9 MB/s (767–870)** | 575.6 MB/s (518–611) | +39.1% | **1052.9 MB/s (1029–1061)** | 834.9 MB/s (797–864) | +26.1% | 17.91 / 23.99 ms |
| `shadowtls-vless-plain` | **826.8 MB/s (780–901)** | 739.9 MB/s (680–872) | +11.7% | **1177.5 MB/s (1164–1201)** | 1143.5 MB/s (1131–1206) | +3.0% | 16.06 / 20.81 ms |
| `shadowtls-vmess` | **817.5 MB/s (791–832)** | 571.8 MB/s (484–602) | +43.0% | **1061.7 MB/s (985–1077)** | 837.1 MB/s (788–856) | +26.8% | 16.89 / 21.94 ms |
| `shadowtls-trojan` | **829.8 MB/s (775–867)** | 635.9 MB/s (630–686) | +30.5% | **1104.1 MB/s (1088–1148)** | 908.7 MB/s (881–939) | +21.5% | 22.60 / 28.57 ms |
| `trusttunnel-h2` | **1642.5 MB/s (1550–1708)** | - | - | **2354.2 MB/s (2222–2438)** | - | - | 2.27 / - ms |
| `trusttunnel-h3` | **709.8 MB/s (590–746)** | - | - | **1079.4 MB/s (1038–1149)** | - | - | 2.67 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2423.7 MB/s (2208–2533) | 1260.3 MB/s (1248–1380) | +92.3% | 2987.1 MB/s (2684–3078) | 2498.8 MB/s (2355–2615) | +19.5% |
| `ss-chacha20` | 1125.5 MB/s (992–1316) | 919.8 MB/s (894–943) | +22.4% | 1511.9 MB/s (1382–1673) | 1488.1 MB/s (1376–1515) | +1.6% |
| `ss-2022` | 1782.7 MB/s (1758–1802) | 1812.6 MB/s (1673–2040) | -1.6% | 2535.3 MB/s (2381–2628) | 2466.2 MB/s (2400–2535) | +2.8% |
| `ss-2022-multi` | 2132.3 MB/s (1608–2195) | N/A | N/A | 2673.6 MB/s (2210–2768) | N/A | N/A |
| `vless-plain` | 5077.9 MB/s (4974–5432) | 3569.1 MB/s (3246–3711) | +42.3% | 5797.9 MB/s (4924–6283) | 5192.1 MB/s (4945–5496) | +11.7% |
| `vless-tls-vision` | 2189.8 MB/s (2050–2251) | 1789.4 MB/s (1701–1928) | +22.4% | 2675.9 MB/s (2572–2766) | 2442.7 MB/s (2368–2581) | +9.5% |
| `vless-reality-vision` | 2257.9 MB/s (1941–2387) | 1485.4 MB/s (1350–1569) | +52.0% | 2629.1 MB/s (2367–2780) | 2107.0 MB/s (2039–2168) | +24.8% |
| `trojan-tls` | 2234.0 MB/s (2007–2391) | 1855.5 MB/s (1640–1917) | +20.4% | 2912.0 MB/s (2593–3054) | 2657.3 MB/s (2407–2695) | +9.6% |
| `hysteria2` | 849.6 MB/s (766–893) | 620.2 MB/s (598–648) | +37.0% | 804.3 MB/s (788–819) | 658.6 MB/s (646–672) | +22.1% |
| `snell-v6` | 1988.8 MB/s (1960–2120) | 1245.9 MB/s (1235–1275) | +59.6% | 2693.0 MB/s (2317–2796) | 2112.8 MB/s (2019–2187) | +27.5% |
| `vmess` | 1643.1 MB/s (1448–1759) | N/A | N/A | 2319.4 MB/s (2299–2362) | N/A | N/A |
| `anytls` | 1552.0 MB/s (1040–1783) | N/A | N/A | 2108.1 MB/s (1705–2124) | N/A | N/A |
| `tuic` | 664.3 MB/s (631–715) | N/A | N/A | 662.3 MB/s (627–696) | N/A | N/A |
| `naive` | 1582.5 MB/s (1432–1637) | N/A | N/A | 1617.1 MB/s (1526–1644) | N/A | N/A |
| `http` | 4932.9 MB/s (4283–5289) | N/A | N/A | 5841.5 MB/s (5272–6263) | N/A | N/A |
| `socks` | 4743.5 MB/s (4268–4909) | N/A | N/A | 5769.5 MB/s (5381–6090) | N/A | N/A |
| `shadowtls` | 879.2 MB/s (827–902) | N/A | N/A | 1112.5 MB/s (1098–1137) | N/A | N/A |
| `shadowtls-ss2022` | 761.1 MB/s (713–780) | N/A | N/A | 986.0 MB/s (954–1009) | N/A | N/A |
| `shadowtls-snell-v6` | 800.9 MB/s (767–870) | N/A | N/A | 1052.9 MB/s (1029–1061) | N/A | N/A |
| `shadowtls-vless-plain` | 826.8 MB/s (780–901) | N/A | N/A | 1177.5 MB/s (1164–1201) | N/A | N/A |
| `shadowtls-vmess` | 817.5 MB/s (791–832) | N/A | N/A | 1061.7 MB/s (985–1077) | N/A | N/A |
| `shadowtls-trojan` | 829.8 MB/s (775–867) | N/A | N/A | 1104.1 MB/s (1088–1148) | N/A | N/A |
| `trusttunnel-h2` | 1642.5 MB/s (1550–1708) | N/A | N/A | 2354.2 MB/s (2222–2438) | N/A | N/A |
| `trusttunnel-h3` | 709.8 MB/s (590–746) | N/A | N/A | 1079.4 MB/s (1038–1149) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1642.5 MB/s (1550–1708) | 791.3 MB/s (721–827) | +107.6% | 2354.2 MB/s (2222–2438) | 938.7 MB/s (906–954) | +150.8% | 2.27 / 2.36 ms | 0.531 / 2.094 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2423.7 MB/s (2208–2533) | 1658.5 MB/s (1563–1671) | +46.1% | 2987.1 MB/s (2684–3078) | 2626.5 MB/s (2487–2798) | +13.7% | 2.34 / 2.89 ms |
| `ss-chacha20` | 1125.5 MB/s (992–1316) | 1043.3 MB/s (834–1052) | +7.9% | 1511.9 MB/s (1382–1673) | 1487.9 MB/s (1335–1557) | +1.6% | 2.56 / 2.49 ms |
| `ss-2022` | 1782.7 MB/s (1758–1802) | 1993.0 MB/s (1905–2199) | -10.6% | 2535.3 MB/s (2381–2628) | 2956.2 MB/s (2722–3059) | -14.2% | 2.35 / 2.34 ms |
| `ss-2022-multi` | 2132.3 MB/s (1608–2195) | 2169.0 MB/s (1975–2186) | -1.7% | 2673.6 MB/s (2210–2768) | 2998.0 MB/s (2732–3164) | -10.8% | 2.21 / 2.36 ms |
| `vless-plain` | 5077.9 MB/s (4974–5432) | 2099.6 MB/s (2035–2419) | +141.9% | 5797.9 MB/s (4924–6283) | 3928.3 MB/s (3557–4177) | +47.6% | 2.31 / 2.73 ms |
| `vless-tls-vision` | 2189.8 MB/s (2050–2251) | 1877.3 MB/s (1558–1936) | +16.7% | 2675.9 MB/s (2572–2766) | 2512.7 MB/s (2465–2586) | +6.5% | 5.86 / 6.26 ms |
| `vless-reality-vision` | 2257.9 MB/s (1941–2387) | N/A | N/A | 2629.1 MB/s (2367–2780) | N/A | N/A | 6.17 / N/A ms |
| `trojan-tls` | 2234.0 MB/s (2007–2391) | 2089.7 MB/s (1770–2372) | +6.9% | 2912.0 MB/s (2593–3054) | 2623.0 MB/s (2409–2750) | +11.0% | 6.35 / 4.07 ms |
| `hysteria2` | 849.6 MB/s (766–893) | 807.4 MB/s (773–832) | +5.2% | 804.3 MB/s (788–819) | 793.8 MB/s (781–803) | +1.3% | 2.68 / 2.55 ms |
| `snell-v6` | 1988.8 MB/s (1960–2120) | 1596.9 MB/s (1465–2119) | +24.5% | 2693.0 MB/s (2317–2796) | 2386.2 MB/s (2268–2414) | +12.9% | 2.69 / 2.27 ms |
| `vmess` | 1643.1 MB/s (1448–1759) | N/A | N/A | 2319.4 MB/s (2299–2362) | N/A | N/A | 2.45 / N/A ms |
| `anytls` | 1552.0 MB/s (1040–1783) | N/A | N/A | 2108.1 MB/s (1705–2124) | N/A | N/A | 2.51 / N/A ms |
| `tuic` | 664.3 MB/s (631–715) | N/A | N/A | 662.3 MB/s (627–696) | N/A | N/A | 2.20 / N/A ms |
| `naive` | 1582.5 MB/s (1432–1637) | N/A | N/A | 1617.1 MB/s (1526–1644) | N/A | N/A | 2.47 / N/A ms |
| `http` | 4932.9 MB/s (4283–5289) | N/A | N/A | 5841.5 MB/s (5272–6263) | N/A | N/A | 2.66 / N/A ms |
| `socks` | 4743.5 MB/s (4268–4909) | N/A | N/A | 5769.5 MB/s (5381–6090) | N/A | N/A | 2.28 / N/A ms |
| `shadowtls` | 879.2 MB/s (827–902) | N/A | N/A | 1112.5 MB/s (1098–1137) | N/A | N/A | 17.59 / N/A ms |
| `shadowtls-ss2022` | 761.1 MB/s (713–780) | N/A | N/A | 986.0 MB/s (954–1009) | N/A | N/A | 17.50 / N/A ms |
| `shadowtls-snell-v6` | 800.9 MB/s (767–870) | N/A | N/A | 1052.9 MB/s (1029–1061) | N/A | N/A | 17.91 / N/A ms |
| `shadowtls-vless-plain` | 826.8 MB/s (780–901) | N/A | N/A | 1177.5 MB/s (1164–1201) | N/A | N/A | 16.06 / N/A ms |
| `shadowtls-vmess` | 817.5 MB/s (791–832) | N/A | N/A | 1061.7 MB/s (985–1077) | N/A | N/A | 16.89 / N/A ms |
| `shadowtls-trojan` | 829.8 MB/s (775–867) | N/A | N/A | 1104.1 MB/s (1088–1148) | N/A | N/A | 22.60 / N/A ms |
| `trusttunnel-h2` | 1642.5 MB/s (1550–1708) | N/A | N/A | 2354.2 MB/s (2222–2438) | N/A | N/A | 2.27 / N/A ms |
| `trusttunnel-h3` | 709.8 MB/s (590–746) | N/A | N/A | 1079.4 MB/s (1038–1149) | N/A | N/A | 2.67 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2423.7 MB/s (2208–2533) | 1218.1 MB/s (1166–1436) | +99.0% | 2987.1 MB/s (2684–3078) | 1996.6 MB/s (1748–2127) | +49.6% | 2.34 / 2.62 ms |
| `ss-chacha20` | 1125.5 MB/s (992–1316) | 809.3 MB/s (757–993) | +39.1% | 1511.9 MB/s (1382–1673) | 1325.1 MB/s (1303–1390) | +14.1% | 2.56 / 3.31 ms |
| `ss-2022` | 1782.7 MB/s (1758–1802) | 1654.9 MB/s (1633–1811) | +7.7% | 2535.3 MB/s (2381–2628) | 2716.6 MB/s (2539–2877) | -6.7% | 2.35 / 2.80 ms |
| `ss-2022-multi` | 2132.3 MB/s (1608–2195) | 1671.7 MB/s (1587–1820) | +27.6% | 2673.6 MB/s (2210–2768) | 2631.8 MB/s (2561–2719) | +1.6% | 2.21 / 2.69 ms |
| `vless-plain` | 5077.9 MB/s (4974–5432) | 4863.2 MB/s (4030–4924) | +4.4% | 5797.9 MB/s (4924–6283) | 5704.2 MB/s (5325–5772) | +1.6% | 2.31 / 2.63 ms |
| `vless-tls-vision` | 2189.8 MB/s (2050–2251) | 1296.2 MB/s (1281–1345) | +68.9% | 2675.9 MB/s (2572–2766) | 2007.2 MB/s (1996–2152) | +33.3% | 5.86 / 6.07 ms |
| `vless-reality-vision` | 2257.9 MB/s (1941–2387) | 1322.3 MB/s (1228–1412) | +70.7% | 2629.1 MB/s (2367–2780) | 2144.9 MB/s (1839–2248) | +22.6% | 6.17 / 12.20 ms |
| `trojan-tls` | 2234.0 MB/s (2007–2391) | 1359.2 MB/s (1323–1462) | +64.4% | 2912.0 MB/s (2593–3054) | 2062.2 MB/s (1967–2247) | +41.2% | 6.35 / 7.13 ms |
| `hysteria2` | 849.6 MB/s (766–893) | 575.2 MB/s (542–604) | +47.7% | 804.3 MB/s (788–819) | 516.0 MB/s (508–550) | +55.9% | 2.68 / 2.59 ms |
| `snell-v6` | 1988.8 MB/s (1960–2120) | 1109.2 MB/s (1084–1178) | +79.3% | 2693.0 MB/s (2317–2796) | 1859.5 MB/s (1795–1897) | +44.8% | 2.69 / 3.05 ms |
| `vmess` | 1643.1 MB/s (1448–1759) | 1199.9 MB/s (1172–1317) | +36.9% | 2319.4 MB/s (2299–2362) | 1954.8 MB/s (1886–2033) | +18.7% | 2.45 / 3.23 ms |
| `anytls` | 1552.0 MB/s (1040–1783) | 1599.1 MB/s (1311–1748) | -2.9% | 2108.1 MB/s (1705–2124) | 2060.0 MB/s (1872–2168) | +2.3% | 2.51 / 4.49 ms |
| `tuic` | 664.3 MB/s (631–715) | 485.0 MB/s (458–492) | +37.0% | 662.3 MB/s (627–696) | 464.7 MB/s (451–478) | +42.5% | 2.20 / 2.60 ms |
| `naive` | 1582.5 MB/s (1432–1637) | 1065.2 MB/s (844–1222) | +48.6% | 1617.1 MB/s (1526–1644) | 995.0 MB/s (948–1049) | +62.5% | 2.47 / 3.96 ms |
| `http` | 4932.9 MB/s (4283–5289) | 4759.6 MB/s (4613–4857) | +3.6% | 5841.5 MB/s (5272–6263) | 5923.3 MB/s (4774–6234) | -1.4% | 2.66 / 3.00 ms |
| `socks` | 4743.5 MB/s (4268–4909) | 4353.8 MB/s (4204–4930) | +9.0% | 5769.5 MB/s (5381–6090) | 4968.0 MB/s (4868–5507) | +16.1% | 2.28 / 2.98 ms |
| `shadowtls` | 879.2 MB/s (827–902) | 702.8 MB/s (635–745) | +25.1% | 1112.5 MB/s (1098–1137) | 953.4 MB/s (937–993) | +16.7% | 17.59 / 19.02 ms |
| `shadowtls-ss2022` | 761.1 MB/s (713–780) | 759.8 MB/s (734–790) | +0.2% | 986.0 MB/s (954–1009) | 1033.2 MB/s (1012–1073) | -4.6% | 17.50 / 20.60 ms |
| `shadowtls-snell-v6` | 800.9 MB/s (767–870) | 679.3 MB/s (631–707) | +17.9% | 1052.9 MB/s (1029–1061) | 920.3 MB/s (890–927) | +14.4% | 17.91 / 19.01 ms |
| `shadowtls-vless-plain` | 826.8 MB/s (780–901) | 796.5 MB/s (786–808) | +3.8% | 1177.5 MB/s (1164–1201) | 1093.9 MB/s (1065–1152) | +7.6% | 16.06 / 18.28 ms |
| `shadowtls-vmess` | 817.5 MB/s (791–832) | 690.2 MB/s (634–720) | +18.4% | 1061.7 MB/s (985–1077) | 939.8 MB/s (916–955) | +13.0% | 16.89 / 20.11 ms |
| `shadowtls-trojan` | 829.8 MB/s (775–867) | 654.9 MB/s (646–703) | +26.7% | 1104.1 MB/s (1088–1148) | 936.6 MB/s (898–963) | +17.9% | 22.60 / 23.70 ms |
| `trusttunnel-h2` | 1642.5 MB/s (1550–1708) | N/A | N/A | 2354.2 MB/s (2222–2438) | N/A | N/A | 2.27 / N/A ms |
| `trusttunnel-h3` | 709.8 MB/s (590–746) | N/A | N/A | 1079.4 MB/s (1038–1149) | N/A | N/A | 2.67 / N/A ms |
