## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **3199.1 MB/s (2970–3316)** | 813.6 MB/s (793–880) | +293.2% | **3487.6 MB/s (3369–3930)** | 1519.2 MB/s (1429–1559) | +129.6% | 2.36 / 3.30 ms |
| `ss-chacha20` | **1447.7 MB/s (1369–1608)** | 728.1 MB/s (685–759) | +98.8% | **1899.6 MB/s (1815–2100)** | 1358.3 MB/s (1232–1441) | +39.8% | 3.01 / 3.51 ms |
| `ss-2022` | **3087.0 MB/s (2977–3400)** | 1638.6 MB/s (1492–1810) | +88.4% | **3710.9 MB/s (3278–3944)** | 2195.9 MB/s (2026–2258) | +69.0% | 2.19 / 3.17 ms |
| `ss-2022-multi` | **3016.6 MB/s (2831–3345)** | 1564.8 MB/s (1467–1836) | +92.8% | **3772.7 MB/s (3444–3843)** | 2205.9 MB/s (2129–2327) | +71.0% | 2.12 / 3.33 ms |
| `vless-plain` | **5448.8 MB/s (4956–5899)** | 3648.7 MB/s (3496–3766) | +49.3% | **6429.8 MB/s (6009–6593)** | 4615.2 MB/s (3604–5281) | +39.3% | 2.20 / 3.96 ms |
| `vless-tls-vision` | **2987.3 MB/s (2840–3012)** | 1005.0 MB/s (961–1033) | +197.2% | **3677.7 MB/s (3657–3810)** | 1632.5 MB/s (1487–1668) | +125.3% | 4.01 / 10.69 ms |
| `vless-reality-vision` | **2625.2 MB/s (2554–2697)** | 974.0 MB/s (931–1109) | +169.5% | **3239.1 MB/s (3107–3500)** | 1480.3 MB/s (1410–1615) | +118.8% | 7.05 / 22.20 ms |
| `trojan-tls` | **2921.2 MB/s (2691–2976)** | 1040.1 MB/s (981–1112) | +180.9% | **3591.0 MB/s (3512–3645)** | 1659.3 MB/s (1308–1758) | +116.4% | 5.46 / 7.75 ms |
| `hysteria2` | **792.7 MB/s (672–924)** | 584.1 MB/s (563–609) | +35.7% | **775.7 MB/s (745–817)** | 543.5 MB/s (533–551) | +42.7% | 2.21 / 3.55 ms |
| `snell-v6` | **2448.4 MB/s (2211–2619)** | 645.2 MB/s (620–709) | +279.5% | **3329.5 MB/s (2984–3434)** | 1270.5 MB/s (1178–1324) | +162.1% | 2.51 / 4.91 ms |
| `vmess` | **1639.5 MB/s (1599–2108)** | 846.6 MB/s (791–884) | +93.7% | **2818.7 MB/s (2807–2904)** | 1450.6 MB/s (1379–1546) | +94.3% | 3.32 / 4.64 ms |
| `anytls` | **1926.4 MB/s (1523–2887)** | 1108.9 MB/s (1052–1138) | +73.7% | **2859.5 MB/s (2308–2928)** | 1867.6 MB/s (1633–2010) | +53.1% | 1.99 / 7.21 ms |
| `tuic` | **657.2 MB/s (608–700)** | 547.4 MB/s (527–631) | +20.1% | **708.1 MB/s (690–717)** | 560.4 MB/s (542–572) | +26.4% | 2.47 / 2.94 ms |
| `naive` | **1998.0 MB/s (1786–2157)** | 653.0 MB/s (638–677) | +206.0% | **1577.5 MB/s (1476–1893)** | 786.7 MB/s (758–811) | +100.5% | 2.47 / 4.55 ms |
| `http` | **5668.5 MB/s (5155–5890)** | 5473.6 MB/s (5319–5663) | +3.6% | **6243.6 MB/s (6150–6569)** | 5397.8 MB/s (4423–5662) | +15.7% | 2.26 / 2.89 ms |
| `socks` | **5282.8 MB/s (5192–5802)** | 5535.9 MB/s (5210–5798) | -4.6% | **6063.1 MB/s (5850–6305)** | 5832.6 MB/s (5384–5918) | +4.0% | 2.70 / 3.52 ms |
| `shadowtls` | **849.9 MB/s (834–920)** | 456.5 MB/s (427–471) | +86.2% | **1395.9 MB/s (1296–1450)** | 759.0 MB/s (751–815) | +83.9% | 18.09 / 17.64 ms |
| `shadowtls-ss2022` | **861.7 MB/s (844–985)** | 615.6 MB/s (583–621) | +40.0% | **1369.4 MB/s (1321–1385)** | 998.2 MB/s (877–1111) | +37.2% | 15.52 / 13.88 ms |
| `shadowtls-snell-v6` | **812.3 MB/s (805–837)** | 497.8 MB/s (469–514) | +63.2% | **1339.7 MB/s (1278–1423)** | 872.8 MB/s (844–910) | +53.5% | 17.60 / 20.68 ms |
| `shadowtls-vless-plain` | **763.0 MB/s (749–768)** | 750.7 MB/s (750–754) | +1.6% | **1267.4 MB/s (1215–1321)** | 1291.9 MB/s (1256–1392) | -1.9% | 15.98 / 15.14 ms |
| `shadowtls-vmess` | **856.4 MB/s (842–1066)** | 456.0 MB/s (442–472) | +87.8% | **1368.5 MB/s (1332–1413)** | 818.1 MB/s (676–835) | +67.3% | 15.60 / 18.57 ms |
| `shadowtls-trojan` | **832.7 MB/s (792–842)** | 582.3 MB/s (519–589) | +43.0% | **1396.1 MB/s (1225–1417)** | 943.6 MB/s (927–962) | +48.0% | 20.43 / 16.70 ms |
| `trusttunnel-h2` | **1586.0 MB/s (1518–1661)** | - | - | **2434.4 MB/s (2258–2544)** | - | - | 2.40 / - ms |
| `trusttunnel-h3` | **697.2 MB/s (618–704)** | - | - | **1170.6 MB/s (1106–1224)** | - | - | 2.63 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3199.1 MB/s (2970–3316) | 1290.3 MB/s (1251–1294) | +147.9% | 3487.6 MB/s (3369–3930) | 2676.8 MB/s (2590–3026) | +30.3% |
| `ss-chacha20` | 1447.7 MB/s (1369–1608) | 921.0 MB/s (881–965) | +57.2% | 1899.6 MB/s (1815–2100) | 1886.6 MB/s (1857–1937) | +0.7% |
| `ss-2022` | 3087.0 MB/s (2977–3400) | 1790.4 MB/s (1688–2138) | +72.4% | 3710.9 MB/s (3278–3944) | 3397.0 MB/s (3214–3512) | +9.2% |
| `ss-2022-multi` | 3016.6 MB/s (2831–3345) | N/A | N/A | 3772.7 MB/s (3444–3843) | N/A | N/A |
| `vless-plain` | 5448.8 MB/s (4956–5899) | 3204.4 MB/s (3060–3497) | +70.0% | 6429.8 MB/s (6009–6593) | 5086.3 MB/s (4987–5419) | +26.4% |
| `vless-tls-vision` | 2987.3 MB/s (2840–3012) | 2187.1 MB/s (1914–2243) | +36.6% | 3677.7 MB/s (3657–3810) | 3307.1 MB/s (3030–3467) | +11.2% |
| `vless-reality-vision` | 2625.2 MB/s (2554–2697) | 1572.3 MB/s (1560–1689) | +67.0% | 3239.1 MB/s (3107–3500) | 2662.0 MB/s (2528–2770) | +21.7% |
| `trojan-tls` | 2921.2 MB/s (2691–2976) | 1944.6 MB/s (1813–2070) | +50.2% | 3591.0 MB/s (3512–3645) | 3376.2 MB/s (3211–3510) | +6.4% |
| `hysteria2` | 792.7 MB/s (672–924) | 642.7 MB/s (620–652) | +23.3% | 775.7 MB/s (745–817) | 707.5 MB/s (702–729) | +9.6% |
| `snell-v6` | 2448.4 MB/s (2211–2619) | 1291.0 MB/s (1250–1475) | +89.6% | 3329.5 MB/s (2984–3434) | 2718.6 MB/s (2598–2836) | +22.5% |
| `vmess` | 1639.5 MB/s (1599–2108) | N/A | N/A | 2818.7 MB/s (2807–2904) | N/A | N/A |
| `anytls` | 1926.4 MB/s (1523–2887) | N/A | N/A | 2859.5 MB/s (2308–2928) | N/A | N/A |
| `tuic` | 657.2 MB/s (608–700) | N/A | N/A | 708.1 MB/s (690–717) | N/A | N/A |
| `naive` | 1998.0 MB/s (1786–2157) | N/A | N/A | 1577.5 MB/s (1476–1893) | N/A | N/A |
| `http` | 5668.5 MB/s (5155–5890) | N/A | N/A | 6243.6 MB/s (6150–6569) | N/A | N/A |
| `socks` | 5282.8 MB/s (5192–5802) | N/A | N/A | 6063.1 MB/s (5850–6305) | N/A | N/A |
| `shadowtls` | 849.9 MB/s (834–920) | N/A | N/A | 1395.9 MB/s (1296–1450) | N/A | N/A |
| `shadowtls-ss2022` | 861.7 MB/s (844–985) | N/A | N/A | 1369.4 MB/s (1321–1385) | N/A | N/A |
| `shadowtls-snell-v6` | 812.3 MB/s (805–837) | N/A | N/A | 1339.7 MB/s (1278–1423) | N/A | N/A |
| `shadowtls-vless-plain` | 763.0 MB/s (749–768) | N/A | N/A | 1267.4 MB/s (1215–1321) | N/A | N/A |
| `shadowtls-vmess` | 856.4 MB/s (842–1066) | N/A | N/A | 1368.5 MB/s (1332–1413) | N/A | N/A |
| `shadowtls-trojan` | 832.7 MB/s (792–842) | N/A | N/A | 1396.1 MB/s (1225–1417) | N/A | N/A |
| `trusttunnel-h2` | 1586.0 MB/s (1518–1661) | N/A | N/A | 2434.4 MB/s (2258–2544) | N/A | N/A |
| `trusttunnel-h3` | 697.2 MB/s (618–704) | N/A | N/A | 1170.6 MB/s (1106–1224) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1586.0 MB/s (1518–1661) | 621.5 MB/s (562–652) | +155.2% | 2434.4 MB/s (2258–2544) | 814.3 MB/s (547–844) | +199.0% | 2.40 / 3.17 ms | 0.406 / 2.562 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3199.1 MB/s (2970–3316) | 1817.4 MB/s (1740–1841) | +76.0% | 3487.6 MB/s (3369–3930) | 3034.9 MB/s (2837–3090) | +14.9% | 2.36 / 2.67 ms |
| `ss-chacha20` | 1447.7 MB/s (1369–1608) | 1157.2 MB/s (1132–1245) | +25.1% | 1899.6 MB/s (1815–2100) | 1895.4 MB/s (1882–1979) | +0.2% | 3.01 / 2.89 ms |
| `ss-2022` | 3087.0 MB/s (2977–3400) | 2544.6 MB/s (2156–2682) | +21.3% | 3710.9 MB/s (3278–3944) | 3471.2 MB/s (3434–3579) | +6.9% | 2.19 / 2.66 ms |
| `ss-2022-multi` | 3016.6 MB/s (2831–3345) | 2643.2 MB/s (2519–2688) | +14.1% | 3772.7 MB/s (3444–3843) | 3543.3 MB/s (3399–3608) | +6.5% | 2.12 / 2.77 ms |
| `vless-plain` | 5448.8 MB/s (4956–5899) | 1040.1 MB/s (948–1113) | +423.9% | 6429.8 MB/s (6009–6593) | 3386.5 MB/s (1902–3689) | +89.9% | 2.20 / 2.53 ms |
| `vless-tls-vision` | 2987.3 MB/s (2840–3012) | 1738.8 MB/s (1679–1810) | +71.8% | 3677.7 MB/s (3657–3810) | 2862.2 MB/s (2740–2907) | +28.5% | 4.01 / 4.18 ms |
| `vless-reality-vision` | 2625.2 MB/s (2554–2697) | N/A | N/A | 3239.1 MB/s (3107–3500) | N/A | N/A | 7.05 / N/A ms |
| `trojan-tls` | 2921.2 MB/s (2691–2976) | 2367.3 MB/s (2260–2399) | +23.4% | 3591.0 MB/s (3512–3645) | 3267.8 MB/s (3103–3370) | +9.9% | 5.46 / 3.09 ms |
| `hysteria2` | 792.7 MB/s (672–924) | 802.3 MB/s (712–880) | -1.2% | 775.7 MB/s (745–817) | 758.4 MB/s (730–781) | +2.3% | 2.21 / 2.97 ms |
| `snell-v6` | 2448.4 MB/s (2211–2619) | 1871.8 MB/s (1731–2133) | +30.8% | 3329.5 MB/s (2984–3434) | 2974.8 MB/s (2721–3009) | +11.9% | 2.51 / 3.31 ms |
| `vmess` | 1639.5 MB/s (1599–2108) | N/A | N/A | 2818.7 MB/s (2807–2904) | N/A | N/A | 3.32 / N/A ms |
| `anytls` | 1926.4 MB/s (1523–2887) | N/A | N/A | 2859.5 MB/s (2308–2928) | N/A | N/A | 1.99 / N/A ms |
| `tuic` | 657.2 MB/s (608–700) | N/A | N/A | 708.1 MB/s (690–717) | N/A | N/A | 2.47 / N/A ms |
| `naive` | 1998.0 MB/s (1786–2157) | N/A | N/A | 1577.5 MB/s (1476–1893) | N/A | N/A | 2.47 / N/A ms |
| `http` | 5668.5 MB/s (5155–5890) | N/A | N/A | 6243.6 MB/s (6150–6569) | N/A | N/A | 2.26 / N/A ms |
| `socks` | 5282.8 MB/s (5192–5802) | N/A | N/A | 6063.1 MB/s (5850–6305) | N/A | N/A | 2.70 / N/A ms |
| `shadowtls` | 849.9 MB/s (834–920) | N/A | N/A | 1395.9 MB/s (1296–1450) | N/A | N/A | 18.09 / N/A ms |
| `shadowtls-ss2022` | 861.7 MB/s (844–985) | N/A | N/A | 1369.4 MB/s (1321–1385) | N/A | N/A | 15.52 / N/A ms |
| `shadowtls-snell-v6` | 812.3 MB/s (805–837) | N/A | N/A | 1339.7 MB/s (1278–1423) | N/A | N/A | 17.60 / N/A ms |
| `shadowtls-vless-plain` | 763.0 MB/s (749–768) | N/A | N/A | 1267.4 MB/s (1215–1321) | N/A | N/A | 15.98 / N/A ms |
| `shadowtls-vmess` | 856.4 MB/s (842–1066) | N/A | N/A | 1368.5 MB/s (1332–1413) | N/A | N/A | 15.60 / N/A ms |
| `shadowtls-trojan` | 832.7 MB/s (792–842) | N/A | N/A | 1396.1 MB/s (1225–1417) | N/A | N/A | 20.43 / N/A ms |
| `trusttunnel-h2` | 1586.0 MB/s (1518–1661) | N/A | N/A | 2434.4 MB/s (2258–2544) | N/A | N/A | 2.40 / N/A ms |
| `trusttunnel-h3` | 697.2 MB/s (618–704) | N/A | N/A | 1170.6 MB/s (1106–1224) | N/A | N/A | 2.63 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3199.1 MB/s (2970–3316) | 891.9 MB/s (851–920) | +258.7% | 3487.6 MB/s (3369–3930) | 1851.6 MB/s (1838–1934) | +88.4% | 2.36 / 2.58 ms |
| `ss-chacha20` | 1447.7 MB/s (1369–1608) | 768.8 MB/s (736–830) | +88.3% | 1899.6 MB/s (1815–2100) | 1546.4 MB/s (1423–1690) | +22.8% | 3.01 / 2.90 ms |
| `ss-2022` | 3087.0 MB/s (2977–3400) | 1807.6 MB/s (1625–1851) | +70.8% | 3710.9 MB/s (3278–3944) | 2799.7 MB/s (2611–2930) | +32.5% | 2.19 / 2.65 ms |
| `ss-2022-multi` | 3016.6 MB/s (2831–3345) | 1664.4 MB/s (1627–1790) | +81.2% | 3772.7 MB/s (3444–3843) | 2805.2 MB/s (2520–2912) | +34.5% | 2.12 / 2.84 ms |
| `vless-plain` | 5448.8 MB/s (4956–5899) | 987.8 MB/s (913–1042) | +451.6% | 6429.8 MB/s (6009–6593) | 1949.0 MB/s (1654–3229) | +229.9% | 2.20 / 3.10 ms |
| `vless-tls-vision` | 2987.3 MB/s (2840–3012) | 985.7 MB/s (966–1103) | +203.1% | 3677.7 MB/s (3657–3810) | 1881.6 MB/s (1772–1993) | +95.5% | 4.01 / 6.54 ms |
| `vless-reality-vision` | 2625.2 MB/s (2554–2697) | 1005.9 MB/s (956–1011) | +161.0% | 3239.1 MB/s (3107–3500) | 1874.3 MB/s (1672–2068) | +72.8% | 7.05 / 12.79 ms |
| `trojan-tls` | 2921.2 MB/s (2691–2976) | 1038.0 MB/s (979–1064) | +181.4% | 3591.0 MB/s (3512–3645) | 1969.5 MB/s (1766–2128) | +82.3% | 5.46 / 4.61 ms |
| `hysteria2` | 792.7 MB/s (672–924) | 572.5 MB/s (546–593) | +38.5% | 775.7 MB/s (745–817) | 482.2 MB/s (457–491) | +60.9% | 2.21 / 3.25 ms |
| `snell-v6` | 2448.4 MB/s (2211–2619) | 712.6 MB/s (709–749) | +243.6% | 3329.5 MB/s (2984–3434) | 1591.4 MB/s (1579–1650) | +109.2% | 2.51 / 4.61 ms |
| `vmess` | 1639.5 MB/s (1599–2108) | 835.9 MB/s (718–897) | +96.1% | 2818.7 MB/s (2807–2904) | 1566.1 MB/s (1332–1771) | +80.0% | 3.32 / 4.06 ms |
| `anytls` | 1926.4 MB/s (1523–2887) | 1703.9 MB/s (1555–1770) | +13.1% | 2859.5 MB/s (2308–2928) | 2216.3 MB/s (1984–2322) | +29.0% | 1.99 / 4.31 ms |
| `tuic` | 657.2 MB/s (608–700) | 448.8 MB/s (448–482) | +46.4% | 708.1 MB/s (690–717) | 458.5 MB/s (449–473) | +54.4% | 2.47 / 2.53 ms |
| `naive` | 1998.0 MB/s (1786–2157) | 1008.7 MB/s (956–1139) | +98.1% | 1577.5 MB/s (1476–1893) | 851.5 MB/s (562–917) | +85.3% | 2.47 / 5.00 ms |
| `http` | 5668.5 MB/s (5155–5890) | 1000.4 MB/s (871–1034) | +466.6% | 6243.6 MB/s (6150–6569) | 5907.4 MB/s (3238–6221) | +5.7% | 2.26 / 3.08 ms |
| `socks` | 5282.8 MB/s (5192–5802) | 5422.1 MB/s (5063–5608) | -2.6% | 6063.1 MB/s (5850–6305) | 2769.3 MB/s (1974–3102) | +118.9% | 2.70 / 2.80 ms |
| `shadowtls` | 849.9 MB/s (834–920) | 629.8 MB/s (611–657) | +34.9% | 1395.9 MB/s (1296–1450) | 1047.8 MB/s (984–1078) | +33.2% | 18.09 / 17.99 ms |
| `shadowtls-ss2022` | 861.7 MB/s (844–985) | 817.4 MB/s (770–824) | +5.4% | 1369.4 MB/s (1321–1385) | 1222.8 MB/s (1180–1243) | +12.0% | 15.52 / 14.00 ms |
| `shadowtls-snell-v6` | 812.3 MB/s (805–837) | 599.9 MB/s (591–610) | +35.4% | 1339.7 MB/s (1278–1423) | 987.3 MB/s (969–999) | +35.7% | 17.60 / 18.08 ms |
| `shadowtls-vless-plain` | 763.0 MB/s (749–768) | 704.5 MB/s (678–726) | +8.3% | 1267.4 MB/s (1215–1321) | 1076.3 MB/s (1015–1160) | +17.7% | 15.98 / 17.68 ms |
| `shadowtls-vmess` | 856.4 MB/s (842–1066) | 601.8 MB/s (595–629) | +42.3% | 1368.5 MB/s (1332–1413) | 979.3 MB/s (945–1045) | +39.7% | 15.60 / 17.84 ms |
| `shadowtls-trojan` | 832.7 MB/s (792–842) | 624.6 MB/s (605–632) | +33.3% | 1396.1 MB/s (1225–1417) | 1001.9 MB/s (950–1048) | +39.3% | 20.43 / 24.75 ms |
| `trusttunnel-h2` | 1586.0 MB/s (1518–1661) | N/A | N/A | 2434.4 MB/s (2258–2544) | N/A | N/A | 2.40 / N/A ms |
| `trusttunnel-h3` | 697.2 MB/s (618–704) | N/A | N/A | 1170.6 MB/s (1106–1224) | N/A | N/A | 2.63 / N/A ms |
