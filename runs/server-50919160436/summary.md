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
| `ss-aes256` | **1350.4 MB/s (1241–1496)** | 439.0 MB/s (403–461) | +207.6% | **1815.4 MB/s (1628–1931)** | 828.1 MB/s (783–860) | +119.2% | 5.04 / 7.32 ms |
| `ss-chacha20` | **1004.4 MB/s (824–1056)** | 401.3 MB/s (394–422) | +150.3% | **1128.2 MB/s (1061–1266)** | 723.4 MB/s (673–741) | +56.0% | 4.47 / 5.59 ms |
| `ss-2022` | **1541.4 MB/s (1325–1613)** | 876.9 MB/s (849–916) | +75.8% | **1946.5 MB/s (1787–2044)** | 1326.9 MB/s (1261–1348) | +46.7% | 4.27 / 6.46 ms |
| `ss-2022-multi` | **1560.5 MB/s (1494–1700)** | 987.4 MB/s (858–1117) | +58.0% | **2045.5 MB/s (1902–2150)** | 1343.3 MB/s (1298–1406) | +52.3% | 4.20 / 9.80 ms |
| `vless-plain` | **3650.8 MB/s (3513–3692)** | 2032.7 MB/s (1941–2086) | +79.6% | **4120.4 MB/s (3983–4292)** | 2786.3 MB/s (2525–2966) | +47.9% | 3.93 / 6.04 ms |
| `vless-tls-vision` | **1128.6 MB/s (1038–1310)** | 503.5 MB/s (460–577) | +124.1% | **1539.6 MB/s (1413–1569)** | 867.8 MB/s (797–907) | +77.4% | 9.34 / 18.00 ms |
| `vless-reality-vision` | **1287.9 MB/s (1251–1368)** | 525.9 MB/s (492–562) | +144.9% | **1822.4 MB/s (1574–1868)** | 818.6 MB/s (781–832) | +122.6% | 9.84 / 35.36 ms |
| `trojan-tls` | **1478.5 MB/s (1331–1591)** | 564.8 MB/s (511–577) | +161.8% | **2009.6 MB/s (1938–2029)** | 921.1 MB/s (884–926) | +118.2% | 5.80 / 15.01 ms |
| `hysteria2` | **372.7 MB/s (333–404)** | 284.3 MB/s (261–299) | +31.1% | **371.6 MB/s (362–374)** | 266.5 MB/s (260–281) | +39.4% | 4.64 / 5.16 ms |
| `snell-v6` | **1378.4 MB/s (1066–1407)** | 348.3 MB/s (329–392) | +295.7% | **1753.2 MB/s (1624–1840)** | 702.0 MB/s (636–732) | +149.7% | 5.22 / 6.16 ms |
| `vmess` | **1071.5 MB/s (946–1186)** | 458.6 MB/s (390–463) | +133.6% | **1522.4 MB/s (1434–1561)** | 847.0 MB/s (807–866) | +79.7% | 4.12 / 6.68 ms |
| `anytls` | **1050.4 MB/s (749–1598)** | 547.0 MB/s (512–577) | +92.0% | **1567.9 MB/s (1444–1711)** | 938.5 MB/s (833–1022) | +67.1% | 4.37 / 7.88 ms |
| `tuic` | **280.1 MB/s (259–341)** | 281.1 MB/s (270–299) | -0.3% | **337.0 MB/s (327–344)** | 281.0 MB/s (277–286) | +19.9% | 4.13 / 5.50 ms |
| `naive` | **959.7 MB/s (907–985)** | 300.3 MB/s (295–325) | +219.6% | **890.4 MB/s (880–1009)** | 381.1 MB/s (345–394) | +133.7% | 4.33 / 11.64 ms |
| `http` | **3238.7 MB/s (3117–3506)** | 2718.1 MB/s (2535–2894) | +19.2% | **3934.9 MB/s (3820–4166)** | 3169.3 MB/s (2709–3230) | +24.2% | 4.17 / 8.37 ms |
| `socks` | **3499.4 MB/s (3249–3626)** | 3078.3 MB/s (2928–3377) | +13.7% | **4038.1 MB/s (3991–4258)** | 3762.2 MB/s (3587–3857) | +7.3% | 5.51 / 5.47 ms |
| `shadowtls` | **1357.2 MB/s (1270–1571)** | 256.7 MB/s (251–292) | +428.7% | **1972.5 MB/s (1686–1989)** | 446.0 MB/s (432–456) | +342.2% | 4.20 / 35.49 ms |
| `shadowtls-ss2022` | **1548.5 MB/s (1325–1563)** | 364.2 MB/s (337–385) | +325.2% | **2037.0 MB/s (1795–2131)** | 624.7 MB/s (598–646) | +226.1% | 4.97 / 33.75 ms |
| `shadowtls-snell-v6` | **1171.1 MB/s (1045–1400)** | 282.3 MB/s (267–306) | +314.9% | **1772.8 MB/s (1682–1865)** | 516.9 MB/s (488–530) | +243.0% | 3.92 / 36.83 ms |
| `shadowtls-vless-plain` | **3187.6 MB/s (3065–3398)** | 447.0 MB/s (393–456) | +613.1% | **4040.6 MB/s (3914–4108)** | 749.8 MB/s (738–841) | +438.9% | 4.93 / 32.69 ms |
| `shadowtls-vmess` | **957.9 MB/s (764–1133)** | 274.3 MB/s (253–295) | +249.2% | **1555.2 MB/s (1534–1584)** | 453.6 MB/s (428–471) | +242.8% | 4.55 / 32.19 ms |
| `shadowtls-trojan` | **1317.0 MB/s (1206–1600)** | 318.9 MB/s (313–328) | +313.0% | **1934.3 MB/s (1752–1997)** | 532.9 MB/s (524–554) | +263.0% | 7.80 / 41.85 ms |
| `trusttunnel-h2` | **780.1 MB/s (756–905)** | - | - | **1308.9 MB/s (1308–1377)** | - | - | 3.83 / - ms |
| `trusttunnel-h3` | **317.3 MB/s (282–328)** | - | - | **607.9 MB/s (575–616)** | - | - | 4.67 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1350.4 MB/s (1241–1496) | 679.2 MB/s (569–707) | +98.8% | 1815.4 MB/s (1628–1931) | 1278.5 MB/s (1197–1351) | +42.0% |
| `ss-chacha20` | 1004.4 MB/s (824–1056) | 502.0 MB/s (466–576) | +100.1% | 1128.2 MB/s (1061–1266) | 1083.0 MB/s (1006–1106) | +4.2% |
| `ss-2022` | 1541.4 MB/s (1325–1613) | 1012.6 MB/s (990–1062) | +52.2% | 1946.5 MB/s (1787–2044) | 1530.0 MB/s (1490–1570) | +27.2% |
| `ss-2022-multi` | 1560.5 MB/s (1494–1700) | N/A | N/A | 2045.5 MB/s (1902–2150) | N/A | N/A |
| `vless-plain` | 3650.8 MB/s (3513–3692) | 2089.4 MB/s (1965–2195) | +74.7% | 4120.4 MB/s (3983–4292) | 3221.8 MB/s (3038–3412) | +27.9% |
| `vless-tls-vision` | 1128.6 MB/s (1038–1310) | 821.3 MB/s (747–1018) | +37.4% | 1539.6 MB/s (1413–1569) | 1415.5 MB/s (1331–1447) | +8.8% |
| `vless-reality-vision` | 1287.9 MB/s (1251–1368) | 768.9 MB/s (687–895) | +67.5% | 1822.4 MB/s (1574–1868) | 1293.0 MB/s (1262–1335) | +41.0% |
| `trojan-tls` | 1478.5 MB/s (1331–1591) | 1009.2 MB/s (916–1090) | +46.5% | 2009.6 MB/s (1938–2029) | 1557.8 MB/s (1483–1591) | +29.0% |
| `hysteria2` | 372.7 MB/s (333–404) | 245.7 MB/s (222–258) | +51.7% | 371.6 MB/s (362–374) | 315.0 MB/s (300–320) | +18.0% |
| `snell-v6` | 1378.4 MB/s (1066–1407) | 857.3 MB/s (796–876) | +60.8% | 1753.2 MB/s (1624–1840) | 1257.8 MB/s (1206–1319) | +39.4% |
| `vmess` | 1071.5 MB/s (946–1186) | N/A | N/A | 1522.4 MB/s (1434–1561) | N/A | N/A |
| `anytls` | 1050.4 MB/s (749–1598) | N/A | N/A | 1567.9 MB/s (1444–1711) | N/A | N/A |
| `tuic` | 280.1 MB/s (259–341) | N/A | N/A | 337.0 MB/s (327–344) | N/A | N/A |
| `naive` | 959.7 MB/s (907–985) | N/A | N/A | 890.4 MB/s (880–1009) | N/A | N/A |
| `http` | 3238.7 MB/s (3117–3506) | N/A | N/A | 3934.9 MB/s (3820–4166) | N/A | N/A |
| `socks` | 3499.4 MB/s (3249–3626) | N/A | N/A | 4038.1 MB/s (3991–4258) | N/A | N/A |
| `shadowtls` | 1357.2 MB/s (1270–1571) | N/A | N/A | 1972.5 MB/s (1686–1989) | N/A | N/A |
| `shadowtls-ss2022` | 1548.5 MB/s (1325–1563) | N/A | N/A | 2037.0 MB/s (1795–2131) | N/A | N/A |
| `shadowtls-snell-v6` | 1171.1 MB/s (1045–1400) | N/A | N/A | 1772.8 MB/s (1682–1865) | N/A | N/A |
| `shadowtls-vless-plain` | 3187.6 MB/s (3065–3398) | N/A | N/A | 4040.6 MB/s (3914–4108) | N/A | N/A |
| `shadowtls-vmess` | 957.9 MB/s (764–1133) | N/A | N/A | 1555.2 MB/s (1534–1584) | N/A | N/A |
| `shadowtls-trojan` | 1317.0 MB/s (1206–1600) | N/A | N/A | 1934.3 MB/s (1752–1997) | N/A | N/A |
| `trusttunnel-h2` | 780.1 MB/s (756–905) | N/A | N/A | 1308.9 MB/s (1308–1377) | N/A | N/A |
| `trusttunnel-h3` | 317.3 MB/s (282–328) | N/A | N/A | 607.9 MB/s (575–616) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 780.1 MB/s (756–905) | 344.3 MB/s (321–350) | +126.6% | 1308.9 MB/s (1308–1377) | 410.6 MB/s (394–430) | +218.8% | 3.83 / 5.12 ms | 0.875 / 4.688 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1350.4 MB/s (1241–1496) | 812.4 MB/s (781–837) | +66.2% | 1815.4 MB/s (1628–1931) | 1429.4 MB/s (1346–1432) | +27.0% | 5.04 / 4.24 ms |
| `ss-chacha20` | 1004.4 MB/s (824–1056) | 794.1 MB/s (780–804) | +26.5% | 1128.2 MB/s (1061–1266) | 1124.3 MB/s (1084–1192) | +0.4% | 4.47 / 5.03 ms |
| `ss-2022` | 1541.4 MB/s (1325–1613) | 929.3 MB/s (858–1095) | +65.9% | 1946.5 MB/s (1787–2044) | 1338.5 MB/s (1268–1441) | +45.4% | 4.27 / 4.94 ms |
| `ss-2022-multi` | 1560.5 MB/s (1494–1700) | 1034.5 MB/s (981–1120) | +50.8% | 2045.5 MB/s (1902–2150) | 1657.6 MB/s (1612–1685) | +23.4% | 4.20 / 4.74 ms |
| `vless-plain` | 3650.8 MB/s (3513–3692) | 1380.3 MB/s (1329–1395) | +164.5% | 4120.4 MB/s (3983–4292) | 2279.7 MB/s (1275–2441) | +80.7% | 3.93 / 5.67 ms |
| `vless-tls-vision` | 1128.6 MB/s (1038–1310) | 781.9 MB/s (761–797) | +44.3% | 1539.6 MB/s (1413–1569) | 1444.2 MB/s (1344–1498) | +6.6% | 9.34 / 8.27 ms |
| `vless-reality-vision` | 1287.9 MB/s (1251–1368) | N/A | N/A | 1822.4 MB/s (1574–1868) | N/A | N/A | 9.84 / N/A ms |
| `trojan-tls` | 1478.5 MB/s (1331–1591) | 1004.9 MB/s (976–1042) | +47.1% | 2009.6 MB/s (1938–2029) | 1568.0 MB/s (1534–1619) | +28.2% | 5.80 / 10.32 ms |
| `hysteria2` | 372.7 MB/s (333–404) | 358.5 MB/s (344–418) | +4.0% | 371.6 MB/s (362–374) | 367.2 MB/s (358–383) | +1.2% | 4.64 / 4.82 ms |
| `snell-v6` | 1378.4 MB/s (1066–1407) | 803.4 MB/s (776–819) | +71.6% | 1753.2 MB/s (1624–1840) | 1363.7 MB/s (1339–1410) | +28.6% | 5.22 / 5.88 ms |
| `vmess` | 1071.5 MB/s (946–1186) | N/A | N/A | 1522.4 MB/s (1434–1561) | N/A | N/A | 4.12 / N/A ms |
| `anytls` | 1050.4 MB/s (749–1598) | N/A | N/A | 1567.9 MB/s (1444–1711) | N/A | N/A | 4.37 / N/A ms |
| `tuic` | 280.1 MB/s (259–341) | N/A | N/A | 337.0 MB/s (327–344) | N/A | N/A | 4.13 / N/A ms |
| `naive` | 959.7 MB/s (907–985) | N/A | N/A | 890.4 MB/s (880–1009) | N/A | N/A | 4.33 / N/A ms |
| `http` | 3238.7 MB/s (3117–3506) | N/A | N/A | 3934.9 MB/s (3820–4166) | N/A | N/A | 4.17 / N/A ms |
| `socks` | 3499.4 MB/s (3249–3626) | N/A | N/A | 4038.1 MB/s (3991–4258) | N/A | N/A | 5.51 / N/A ms |
| `shadowtls` | 1357.2 MB/s (1270–1571) | N/A | N/A | 1972.5 MB/s (1686–1989) | N/A | N/A | 4.20 / N/A ms |
| `shadowtls-ss2022` | 1548.5 MB/s (1325–1563) | N/A | N/A | 2037.0 MB/s (1795–2131) | N/A | N/A | 4.97 / N/A ms |
| `shadowtls-snell-v6` | 1171.1 MB/s (1045–1400) | N/A | N/A | 1772.8 MB/s (1682–1865) | N/A | N/A | 3.92 / N/A ms |
| `shadowtls-vless-plain` | 3187.6 MB/s (3065–3398) | N/A | N/A | 4040.6 MB/s (3914–4108) | N/A | N/A | 4.93 / N/A ms |
| `shadowtls-vmess` | 957.9 MB/s (764–1133) | N/A | N/A | 1555.2 MB/s (1534–1584) | N/A | N/A | 4.55 / N/A ms |
| `shadowtls-trojan` | 1317.0 MB/s (1206–1600) | N/A | N/A | 1934.3 MB/s (1752–1997) | N/A | N/A | 7.80 / N/A ms |
| `trusttunnel-h2` | 780.1 MB/s (756–905) | N/A | N/A | 1308.9 MB/s (1308–1377) | N/A | N/A | 3.83 / N/A ms |
| `trusttunnel-h3` | 317.3 MB/s (282–328) | N/A | N/A | 607.9 MB/s (575–616) | N/A | N/A | 4.67 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1350.4 MB/s (1241–1496) | 589.9 MB/s (551–595) | +128.9% | 1815.4 MB/s (1628–1931) | 1084.3 MB/s (1027–1146) | +67.4% | 5.04 / 5.95 ms |
| `ss-chacha20` | 1004.4 MB/s (824–1056) | 534.7 MB/s (458–559) | +87.8% | 1128.2 MB/s (1061–1266) | 860.0 MB/s (808–915) | +31.2% | 4.47 / 5.77 ms |
| `ss-2022` | 1541.4 MB/s (1325–1613) | 934.3 MB/s (908–1063) | +65.0% | 1946.5 MB/s (1787–2044) | 1589.8 MB/s (1458–1648) | +22.4% | 4.27 / 5.36 ms |
| `ss-2022-multi` | 1560.5 MB/s (1494–1700) | 945.5 MB/s (870–970) | +65.0% | 2045.5 MB/s (1902–2150) | 1539.4 MB/s (1447–1653) | +32.9% | 4.20 / 5.81 ms |
| `vless-plain` | 3650.8 MB/s (3513–3692) | 3485.4 MB/s (3419–3589) | +4.7% | 4120.4 MB/s (3983–4292) | 2271.9 MB/s (1493–2407) | +81.4% | 3.93 / 4.71 ms |
| `vless-tls-vision` | 1128.6 MB/s (1038–1310) | 518.9 MB/s (496–542) | +117.5% | 1539.6 MB/s (1413–1569) | 1050.3 MB/s (998–1108) | +46.6% | 9.34 / 12.04 ms |
| `vless-reality-vision` | 1287.9 MB/s (1251–1368) | **FAIL** | SOCKS5 reply error: b'\x05\x01\x00\x01\x00\x00\x00\x00\x00\x00' | 1822.4 MB/s (1574–1868) | **FAIL** | — | 9.84 / FAIL |
| `trojan-tls` | 1478.5 MB/s (1331–1591) | 542.5 MB/s (524–637) | +172.5% | 2009.6 MB/s (1938–2029) | 1020.1 MB/s (931–1100) | +97.0% | 5.80 / 9.28 ms |
| `hysteria2` | 372.7 MB/s (333–404) | 285.4 MB/s (273–303) | +30.6% | 371.6 MB/s (362–374) | 256.1 MB/s (238–270) | +45.1% | 4.64 / 4.84 ms |
| `snell-v6` | 1378.4 MB/s (1066–1407) | 529.5 MB/s (478–603) | +160.3% | 1753.2 MB/s (1624–1840) | 933.6 MB/s (913–967) | +87.8% | 5.22 / 6.50 ms |
| `vmess` | 1071.5 MB/s (946–1186) | 426.8 MB/s (417–586) | +151.1% | 1522.4 MB/s (1434–1561) | 948.6 MB/s (862–1001) | +60.5% | 4.12 / 6.12 ms |
| `anytls` | 1050.4 MB/s (749–1598) | 951.8 MB/s (846–993) | +10.4% | 1567.9 MB/s (1444–1711) | 1290.3 MB/s (1261–1303) | +21.5% | 4.37 / 8.38 ms |
| `tuic` | 280.1 MB/s (259–341) | 221.5 MB/s (217–225) | +26.5% | 337.0 MB/s (327–344) | 236.3 MB/s (233–243) | +42.6% | 4.13 / 5.08 ms |
| `naive` | 959.7 MB/s (907–985) | **FAIL** | timed out | 890.4 MB/s (880–1009) | **FAIL** | — | 4.33 / FAIL |
| `http` | 3238.7 MB/s (3117–3506) | 3198.2 MB/s (3074–3403) | +1.3% | 3934.9 MB/s (3820–4166) | 3737.2 MB/s (3617–4026) | +5.3% | 4.17 / 5.69 ms |
| `socks` | 3499.4 MB/s (3249–3626) | 3341.5 MB/s (3012–3449) | +4.7% | 4038.1 MB/s (3991–4258) | 1860.4 MB/s (1603–2194) | +117.1% | 5.51 / 4.85 ms |
| `shadowtls` | 1357.2 MB/s (1270–1571) | 357.6 MB/s (351–381) | +279.5% | 1972.5 MB/s (1686–1989) | 628.5 MB/s (599–635) | +213.8% | 4.20 / 30.64 ms |
| `shadowtls-ss2022` | 1548.5 MB/s (1325–1563) | 501.3 MB/s (491–520) | +208.9% | 2037.0 MB/s (1795–2131) | 723.5 MB/s (719–737) | +181.6% | 4.97 / 27.31 ms |
| `shadowtls-snell-v6` | 1171.1 MB/s (1045–1400) | 350.7 MB/s (339–379) | +234.0% | 1772.8 MB/s (1682–1865) | 579.6 MB/s (567–609) | +205.9% | 3.92 / 28.54 ms |
| `shadowtls-vless-plain` | 3187.6 MB/s (3065–3398) | 430.2 MB/s (421–461) | +640.9% | 4040.6 MB/s (3914–4108) | 688.7 MB/s (680–713) | +486.7% | 4.93 / 31.30 ms |
| `shadowtls-vmess` | 957.9 MB/s (764–1133) | 350.3 MB/s (342–371) | +173.4% | 1555.2 MB/s (1534–1584) | 559.8 MB/s (516–596) | +177.8% | 4.55 / 33.43 ms |
| `shadowtls-trojan` | 1317.0 MB/s (1206–1600) | 362.2 MB/s (361–362) | +263.6% | 1934.3 MB/s (1752–1997) | 605.0 MB/s (579–616) | +219.7% | 7.80 / 36.79 ms |
| `trusttunnel-h2` | 780.1 MB/s (756–905) | N/A | N/A | 1308.9 MB/s (1308–1377) | N/A | N/A | 3.83 / N/A ms |
| `trusttunnel-h3` | 317.3 MB/s (282–328) | N/A | N/A | 607.9 MB/s (575–616) | N/A | N/A | 4.67 / N/A ms |
