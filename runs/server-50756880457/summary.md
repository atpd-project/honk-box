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
| `ss-aes256` | **1499.1 MB/s (1310–1659)** | 419.5 MB/s (391–480) | +257.4% | **1975.8 MB/s (1612–2080)** | 820.4 MB/s (814–832) | +140.8% | 5.12 / 6.93 ms |
| `ss-chacha20` | **911.2 MB/s (796–1034)** | 407.5 MB/s (389–433) | +123.6% | **1255.1 MB/s (1120–1316)** | 720.6 MB/s (662–771) | +74.2% | 4.72 / 5.35 ms |
| `ss-2022` | **1577.5 MB/s (1344–1591)** | 892.3 MB/s (876–980) | +76.8% | **2086.6 MB/s (1999–2175)** | 1369.3 MB/s (1279–1450) | +52.4% | 4.38 / 5.90 ms |
| `ss-2022-multi` | **1598.3 MB/s (1500–1698)** | 984.3 MB/s (947–1001) | +62.4% | **1974.8 MB/s (1733–2184)** | 1364.0 MB/s (1338–1443) | +44.8% | 4.90 / 6.22 ms |
| `vless-plain` | **3494.0 MB/s (3405–3639)** | 2167.3 MB/s (1865–2282) | +61.2% | **3889.0 MB/s (3142–4234)** | 2795.3 MB/s (2456–2825) | +39.1% | 4.70 / 5.31 ms |
| `vless-tls-vision` | **1291.0 MB/s (1185–1343)** | 515.4 MB/s (491–529) | +150.5% | **1888.7 MB/s (1760–1941)** | 877.0 MB/s (789–936) | +115.4% | 8.40 / 12.38 ms |
| `vless-reality-vision` | **1289.8 MB/s (1205–1380)** | 525.7 MB/s (492–606) | +145.3% | **1815.1 MB/s (1750–1908)** | 824.0 MB/s (774–871) | +120.3% | 12.33 / 30.37 ms |
| `trojan-tls` | **1369.5 MB/s (1309–1457)** | 578.6 MB/s (533–590) | +136.7% | **2051.5 MB/s (2010–2091)** | 925.2 MB/s (837–982) | +121.7% | 6.02 / 20.19 ms |
| `hysteria2` | **393.9 MB/s (345–420)** | 273.9 MB/s (266–284) | +43.8% | **374.2 MB/s (364–399)** | 268.0 MB/s (252–293) | +39.6% | 4.69 / 6.68 ms |
| `snell-v6` | **1341.8 MB/s (1135–1412)** | 381.3 MB/s (359–430) | +251.9% | **1853.4 MB/s (1831–1872)** | 721.5 MB/s (670–755) | +156.9% | 5.55 / 5.95 ms |
| `vmess` | **1022.8 MB/s (973–1050)** | 502.0 MB/s (496–524) | +103.8% | **1220.7 MB/s (1174–1335)** | 846.5 MB/s (802–918) | +44.2% | 5.19 / 7.68 ms |
| `anytls` | **1152.5 MB/s (752–1341)** | 594.4 MB/s (478–685) | +93.9% | **1583.9 MB/s (1372–1722)** | 848.8 MB/s (788–883) | +86.6% | 4.93 / 13.85 ms |
| `tuic` | **299.8 MB/s (271–307)** | 281.3 MB/s (276–285) | +6.6% | **352.7 MB/s (342–364)** | 281.6 MB/s (274–306) | +25.2% | 3.91 / 5.29 ms |
| `naive` | **968.8 MB/s (758–979)** | 304.3 MB/s (280–306) | +218.4% | **951.3 MB/s (884–1016)** | 391.2 MB/s (364–397) | +143.2% | 4.23 / 9.48 ms |
| `http` | **3629.5 MB/s (3447–3720)** | 3187.5 MB/s (3075–3514) | +13.9% | **4055.3 MB/s (3678–4218)** | 3704.3 MB/s (3499–3935) | +9.5% | 5.26 / 5.46 ms |
| `socks` | **3472.5 MB/s (3248–3642)** | 3157.2 MB/s (2885–3419) | +10.0% | **4043.0 MB/s (3609–4097)** | 3815.9 MB/s (3746–3972) | +6.0% | 4.57 / 6.44 ms |
| `shadowtls` | **1405.2 MB/s (1308–1550)** | 255.6 MB/s (244–287) | +449.8% | **1867.6 MB/s (1724–1960)** | 443.1 MB/s (440–449) | +321.5% | 4.17 / 35.12 ms |
| `shadowtls-ss2022` | **1553.3 MB/s (1454–1725)** | 365.1 MB/s (360–392) | +325.5% | **2014.8 MB/s (1796–2141)** | 627.2 MB/s (616–650) | +221.2% | 5.11 / 36.38 ms |
| `shadowtls-snell-v6` | **1078.0 MB/s (1058–1210)** | 288.5 MB/s (274–312) | +273.6% | **1796.1 MB/s (1743–1833)** | 517.3 MB/s (496–530) | +247.2% | 5.21 / 36.31 ms |
| `shadowtls-vless-plain` | **3582.9 MB/s (3066–3786)** | 422.7 MB/s (394–473) | +747.6% | **3738.5 MB/s (3660–3983)** | 783.0 MB/s (753–824) | +377.4% | 4.50 / 29.13 ms |
| `shadowtls-vmess` | **1082.2 MB/s (963–1173)** | 278.9 MB/s (255–284) | +288.0% | **1541.7 MB/s (1471–1572)** | 480.5 MB/s (466–484) | +220.9% | 4.27 / 36.53 ms |
| `shadowtls-trojan` | **1371.7 MB/s (1298–1487)** | 323.1 MB/s (310–335) | +324.5% | **2054.8 MB/s (1951–2093)** | 558.2 MB/s (552–571) | +268.1% | 9.62 / 45.43 ms |
| `trusttunnel-h2` | **808.4 MB/s (660–897)** | - | - | **1339.5 MB/s (1291–1398)** | - | - | 4.28 / - ms |
| `trusttunnel-h3` | **332.0 MB/s (286–347)** | - | - | **614.3 MB/s (538–642)** | - | - | 4.38 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1499.1 MB/s (1310–1659) | 580.4 MB/s (578–621) | +158.3% | 1975.8 MB/s (1612–2080) | 1323.3 MB/s (1320–1379) | +49.3% |
| `ss-chacha20` | 911.2 MB/s (796–1034) | 485.7 MB/s (479–707) | +87.6% | 1255.1 MB/s (1120–1316) | 1105.2 MB/s (1085–1108) | +13.6% |
| `ss-2022` | 1577.5 MB/s (1344–1591) | 771.7 MB/s (753–927) | +104.4% | 2086.6 MB/s (1999–2175) | 1547.9 MB/s (1433–1605) | +34.8% |
| `ss-2022-multi` | 1598.3 MB/s (1500–1698) | N/A | N/A | 1974.8 MB/s (1733–2184) | N/A | N/A |
| `vless-plain` | 3494.0 MB/s (3405–3639) | 2052.1 MB/s (1897–2194) | +70.3% | 3889.0 MB/s (3142–4234) | 3446.1 MB/s (2910–3476) | +12.9% |
| `vless-tls-vision` | 1291.0 MB/s (1185–1343) | 825.9 MB/s (768–1065) | +56.3% | 1888.7 MB/s (1760–1941) | 1421.4 MB/s (1394–1539) | +32.9% |
| `vless-reality-vision` | 1289.8 MB/s (1205–1380) | 951.5 MB/s (889–986) | +35.6% | 1815.1 MB/s (1750–1908) | 1290.6 MB/s (1255–1361) | +40.6% |
| `trojan-tls` | 1369.5 MB/s (1309–1457) | 792.4 MB/s (771–1042) | +72.8% | 2051.5 MB/s (2010–2091) | 1522.4 MB/s (1439–1585) | +34.8% |
| `hysteria2` | 393.9 MB/s (345–420) | 262.9 MB/s (238–266) | +49.8% | 374.2 MB/s (364–399) | 310.8 MB/s (303–320) | +20.4% |
| `snell-v6` | 1341.8 MB/s (1135–1412) | 845.8 MB/s (802–863) | +58.6% | 1853.4 MB/s (1831–1872) | 1331.1 MB/s (1243–1352) | +39.2% |
| `vmess` | 1022.8 MB/s (973–1050) | N/A | N/A | 1220.7 MB/s (1174–1335) | N/A | N/A |
| `anytls` | 1152.5 MB/s (752–1341) | N/A | N/A | 1583.9 MB/s (1372–1722) | N/A | N/A |
| `tuic` | 299.8 MB/s (271–307) | N/A | N/A | 352.7 MB/s (342–364) | N/A | N/A |
| `naive` | 968.8 MB/s (758–979) | N/A | N/A | 951.3 MB/s (884–1016) | N/A | N/A |
| `http` | 3629.5 MB/s (3447–3720) | N/A | N/A | 4055.3 MB/s (3678–4218) | N/A | N/A |
| `socks` | 3472.5 MB/s (3248–3642) | N/A | N/A | 4043.0 MB/s (3609–4097) | N/A | N/A |
| `shadowtls` | 1405.2 MB/s (1308–1550) | N/A | N/A | 1867.6 MB/s (1724–1960) | N/A | N/A |
| `shadowtls-ss2022` | 1553.3 MB/s (1454–1725) | N/A | N/A | 2014.8 MB/s (1796–2141) | N/A | N/A |
| `shadowtls-snell-v6` | 1078.0 MB/s (1058–1210) | N/A | N/A | 1796.1 MB/s (1743–1833) | N/A | N/A |
| `shadowtls-vless-plain` | 3582.9 MB/s (3066–3786) | N/A | N/A | 3738.5 MB/s (3660–3983) | N/A | N/A |
| `shadowtls-vmess` | 1082.2 MB/s (963–1173) | N/A | N/A | 1541.7 MB/s (1471–1572) | N/A | N/A |
| `shadowtls-trojan` | 1371.7 MB/s (1298–1487) | N/A | N/A | 2054.8 MB/s (1951–2093) | N/A | N/A |
| `trusttunnel-h2` | 808.4 MB/s (660–897) | N/A | N/A | 1339.5 MB/s (1291–1398) | N/A | N/A |
| `trusttunnel-h3` | 332.0 MB/s (286–347) | N/A | N/A | 614.3 MB/s (538–642) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 808.4 MB/s (660–897) | 331.6 MB/s (290–349) | +143.8% | 1339.5 MB/s (1291–1398) | 431.6 MB/s (405–443) | +210.3% | 4.28 / 4.77 ms | 0.875 / 4.594 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1499.1 MB/s (1310–1659) | 818.7 MB/s (792–838) | +83.1% | 1975.8 MB/s (1612–2080) | 1460.0 MB/s (1438–1515) | +35.3% | 5.12 / 4.48 ms |
| `ss-chacha20` | 911.2 MB/s (796–1034) | 784.2 MB/s (688–824) | +16.2% | 1255.1 MB/s (1120–1316) | 1159.0 MB/s (1137–1189) | +8.3% | 4.72 / 4.50 ms |
| `ss-2022` | 1577.5 MB/s (1344–1591) | 1055.3 MB/s (1016–1088) | +49.5% | 2086.6 MB/s (1999–2175) | 1749.1 MB/s (1628–1784) | +19.3% | 4.38 / 4.57 ms |
| `ss-2022-multi` | 1598.3 MB/s (1500–1698) | 1217.7 MB/s (1087–1257) | +31.3% | 1974.8 MB/s (1733–2184) | 1694.3 MB/s (1649–1742) | +16.6% | 4.90 / 4.29 ms |
| `vless-plain` | 3494.0 MB/s (3405–3639) | 1575.4 MB/s (1501–1705) | +121.8% | 3889.0 MB/s (3142–4234) | 2560.3 MB/s (2326–2670) | +51.9% | 4.70 / 4.38 ms |
| `vless-tls-vision` | 1291.0 MB/s (1185–1343) | 744.8 MB/s (668–843) | +73.3% | 1888.7 MB/s (1760–1941) | 1138.6 MB/s (1122–1312) | +65.9% | 8.40 / 11.01 ms |
| `vless-reality-vision` | 1289.8 MB/s (1205–1380) | N/A | N/A | 1815.1 MB/s (1750–1908) | N/A | N/A | 12.33 / N/A ms |
| `trojan-tls` | 1369.5 MB/s (1309–1457) | 1035.4 MB/s (1006–1045) | +32.3% | 2051.5 MB/s (2010–2091) | 1573.6 MB/s (1544–1632) | +30.4% | 6.02 / 8.26 ms |
| `hysteria2` | 393.9 MB/s (345–420) | 396.0 MB/s (346–424) | -0.5% | 374.2 MB/s (364–399) | 368.1 MB/s (340–384) | +1.7% | 4.69 / 4.67 ms |
| `snell-v6` | 1341.8 MB/s (1135–1412) | 809.9 MB/s (784–905) | +65.7% | 1853.4 MB/s (1831–1872) | 1399.2 MB/s (1320–1432) | +32.5% | 5.55 / 4.62 ms |
| `vmess` | 1022.8 MB/s (973–1050) | N/A | N/A | 1220.7 MB/s (1174–1335) | N/A | N/A | 5.19 / N/A ms |
| `anytls` | 1152.5 MB/s (752–1341) | N/A | N/A | 1583.9 MB/s (1372–1722) | N/A | N/A | 4.93 / N/A ms |
| `tuic` | 299.8 MB/s (271–307) | N/A | N/A | 352.7 MB/s (342–364) | N/A | N/A | 3.91 / N/A ms |
| `naive` | 968.8 MB/s (758–979) | N/A | N/A | 951.3 MB/s (884–1016) | N/A | N/A | 4.23 / N/A ms |
| `http` | 3629.5 MB/s (3447–3720) | N/A | N/A | 4055.3 MB/s (3678–4218) | N/A | N/A | 5.26 / N/A ms |
| `socks` | 3472.5 MB/s (3248–3642) | N/A | N/A | 4043.0 MB/s (3609–4097) | N/A | N/A | 4.57 / N/A ms |
| `shadowtls` | 1405.2 MB/s (1308–1550) | N/A | N/A | 1867.6 MB/s (1724–1960) | N/A | N/A | 4.17 / N/A ms |
| `shadowtls-ss2022` | 1553.3 MB/s (1454–1725) | N/A | N/A | 2014.8 MB/s (1796–2141) | N/A | N/A | 5.11 / N/A ms |
| `shadowtls-snell-v6` | 1078.0 MB/s (1058–1210) | N/A | N/A | 1796.1 MB/s (1743–1833) | N/A | N/A | 5.21 / N/A ms |
| `shadowtls-vless-plain` | 3582.9 MB/s (3066–3786) | N/A | N/A | 3738.5 MB/s (3660–3983) | N/A | N/A | 4.50 / N/A ms |
| `shadowtls-vmess` | 1082.2 MB/s (963–1173) | N/A | N/A | 1541.7 MB/s (1471–1572) | N/A | N/A | 4.27 / N/A ms |
| `shadowtls-trojan` | 1371.7 MB/s (1298–1487) | N/A | N/A | 2054.8 MB/s (1951–2093) | N/A | N/A | 9.62 / N/A ms |
| `trusttunnel-h2` | 808.4 MB/s (660–897) | N/A | N/A | 1339.5 MB/s (1291–1398) | N/A | N/A | 4.28 / N/A ms |
| `trusttunnel-h3` | 332.0 MB/s (286–347) | N/A | N/A | 614.3 MB/s (538–642) | N/A | N/A | 4.38 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1499.1 MB/s (1310–1659) | 551.0 MB/s (443–613) | +172.1% | 1975.8 MB/s (1612–2080) | 1069.7 MB/s (940–1152) | +84.7% | 5.12 / 4.88 ms |
| `ss-chacha20` | 911.2 MB/s (796–1034) | 444.7 MB/s (405–559) | +104.9% | 1255.1 MB/s (1120–1316) | 905.0 MB/s (877–945) | +38.7% | 4.72 / 5.01 ms |
| `ss-2022` | 1577.5 MB/s (1344–1591) | 952.7 MB/s (913–965) | +65.6% | 2086.6 MB/s (1999–2175) | 1546.9 MB/s (1363–1673) | +34.9% | 4.38 / 5.73 ms |
| `ss-2022-multi` | 1598.3 MB/s (1500–1698) | 1001.4 MB/s (901–1014) | +59.6% | 1974.8 MB/s (1733–2184) | 1545.2 MB/s (1495–1658) | +27.8% | 4.90 / 5.20 ms |
| `vless-plain` | 3494.0 MB/s (3405–3639) | 3133.3 MB/s (3013–3514) | +11.5% | 3889.0 MB/s (3142–4234) | 3503.4 MB/s (3430–3860) | +11.0% | 4.70 / 4.95 ms |
| `vless-tls-vision` | 1291.0 MB/s (1185–1343) | 553.0 MB/s (506–562) | +133.5% | 1888.7 MB/s (1760–1941) | 1108.1 MB/s (1043–1121) | +70.4% | 8.40 / 16.68 ms |
| `vless-reality-vision` | 1289.8 MB/s (1205–1380) | N/A | N/A | 1815.1 MB/s (1750–1908) | N/A | N/A | 12.33 / N/A ms |
| `trojan-tls` | 1369.5 MB/s (1309–1457) | 567.0 MB/s (537–631) | +141.5% | 2051.5 MB/s (2010–2091) | 1103.0 MB/s (1016–1181) | +86.0% | 6.02 / 14.05 ms |
| `hysteria2` | 393.9 MB/s (345–420) | 286.9 MB/s (264–296) | +37.3% | 374.2 MB/s (364–399) | 258.1 MB/s (250–266) | +45.0% | 4.69 / 4.85 ms |
| `snell-v6` | 1341.8 MB/s (1135–1412) | 451.7 MB/s (395–532) | +197.0% | 1853.4 MB/s (1831–1872) | 968.9 MB/s (955–1002) | +91.3% | 5.55 / 5.05 ms |
| `vmess` | 1022.8 MB/s (973–1050) | 477.2 MB/s (405–533) | +114.4% | 1220.7 MB/s (1174–1335) | 918.7 MB/s (895–946) | +32.9% | 5.19 / 4.77 ms |
| `anytls` | 1152.5 MB/s (752–1341) | 963.7 MB/s (805–1007) | +19.6% | 1583.9 MB/s (1372–1722) | 1288.9 MB/s (1205–1327) | +22.9% | 4.93 / 7.72 ms |
| `tuic` | 299.8 MB/s (271–307) | 221.5 MB/s (213–234) | +35.3% | 352.7 MB/s (342–364) | 241.3 MB/s (233–243) | +46.2% | 3.91 / 5.76 ms |
| `naive` | 968.8 MB/s (758–979) | N/A | N/A | 951.3 MB/s (884–1016) | N/A | N/A | 4.23 / N/A ms |
| `http` | 3629.5 MB/s (3447–3720) | 3386.8 MB/s (3217–3674) | +7.2% | 4055.3 MB/s (3678–4218) | 3740.8 MB/s (3067–4019) | +8.4% | 5.26 / 5.66 ms |
| `socks` | 3472.5 MB/s (3248–3642) | 656.6 MB/s (546–793) | +428.8% | 4043.0 MB/s (3609–4097) | 1859.5 MB/s (1808–2317) | +117.4% | 4.57 / 5.88 ms |
| `shadowtls` | 1405.2 MB/s (1308–1550) | 366.2 MB/s (353–376) | +283.8% | 1867.6 MB/s (1724–1960) | 612.5 MB/s (598–626) | +204.9% | 4.17 / 31.19 ms |
| `shadowtls-ss2022` | 1553.3 MB/s (1454–1725) | 495.0 MB/s (480–510) | +213.8% | 2014.8 MB/s (1796–2141) | 731.2 MB/s (710–740) | +175.5% | 5.11 / 29.08 ms |
| `shadowtls-snell-v6` | 1078.0 MB/s (1058–1210) | 349.2 MB/s (322–375) | +208.7% | 1796.1 MB/s (1743–1833) | 583.5 MB/s (571–598) | +207.8% | 5.21 / 31.56 ms |
| `shadowtls-vless-plain` | 3582.9 MB/s (3066–3786) | 433.4 MB/s (427–452) | +726.7% | 3738.5 MB/s (3660–3983) | 692.7 MB/s (664–765) | +439.7% | 4.50 / 31.95 ms |
| `shadowtls-vmess` | 1082.2 MB/s (963–1173) | 364.4 MB/s (352–387) | +197.0% | 1541.7 MB/s (1471–1572) | 577.8 MB/s (566–589) | +166.8% | 4.27 / 31.99 ms |
| `shadowtls-trojan` | 1371.7 MB/s (1298–1487) | 351.9 MB/s (341–394) | +289.8% | 2054.8 MB/s (1951–2093) | 610.3 MB/s (579–639) | +236.7% | 9.62 / 40.07 ms |
| `trusttunnel-h2` | 808.4 MB/s (660–897) | N/A | N/A | 1339.5 MB/s (1291–1398) | N/A | N/A | 4.28 / N/A ms |
| `trusttunnel-h3` | 332.0 MB/s (286–347) | N/A | N/A | 614.3 MB/s (538–642) | N/A | N/A | 4.38 / N/A ms |
