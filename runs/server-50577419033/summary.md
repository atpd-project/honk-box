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
| `ss-aes256` | **1472.1 MB/s (1307–1609)** | 411.3 MB/s (387–451) | +257.9% | **1840.8 MB/s (1611–1931)** | 819.4 MB/s (803–839) | +124.7% | 4.81 / 5.62 ms |
| `ss-chacha20` | **988.7 MB/s (785–1091)** | 431.9 MB/s (428–477) | +128.9% | **1264.4 MB/s (1126–1351)** | 716.8 MB/s (680–728) | +76.4% | 4.91 / 5.33 ms |
| `ss-2022` | **1519.0 MB/s (1343–1587)** | 927.5 MB/s (889–1070) | +63.8% | **1928.2 MB/s (1621–2018)** | 1342.2 MB/s (1251–1437) | +43.7% | 4.11 / 6.31 ms |
| `ss-2022-multi` | **1434.0 MB/s (1329–1640)** | 917.5 MB/s (865–1016) | +56.3% | **1933.4 MB/s (1667–2043)** | 1287.1 MB/s (1219–1339) | +50.2% | 3.94 / 7.80 ms |
| `vless-plain` | **3410.5 MB/s (3062–3573)** | 2133.0 MB/s (1809–2182) | +59.9% | **3953.8 MB/s (3793–4002)** | 2801.1 MB/s (2721–3032) | +41.2% | 4.87 / 5.72 ms |
| `vless-tls-vision` | **1281.7 MB/s (1114–1321)** | 557.4 MB/s (490–561) | +129.9% | **1784.1 MB/s (1667–1893)** | 835.8 MB/s (778–882) | +113.5% | 7.39 / 20.50 ms |
| `vless-reality-vision` | **874.7 MB/s (745–1075)** | 503.0 MB/s (468–593) | +73.9% | **1614.5 MB/s (1466–1646)** | 808.7 MB/s (747–871) | +99.6% | 7.38 / 36.81 ms |
| `trojan-tls` | **1414.4 MB/s (1336–1515)** | 537.9 MB/s (502–616) | +162.9% | **1986.9 MB/s (1902–2074)** | 902.2 MB/s (832–953) | +120.2% | 9.43 / 14.19 ms |
| `hysteria2` | **371.0 MB/s (322–397)** | 268.1 MB/s (256–280) | +38.4% | **361.4 MB/s (357–386)** | 268.3 MB/s (259–280) | +34.7% | 5.24 / 5.20 ms |
| `snell-v6` | **1299.9 MB/s (1016–1382)** | 340.5 MB/s (325–380) | +281.8% | **1737.8 MB/s (1723–1836)** | 573.1 MB/s (555–589) | +203.2% | 4.13 / 11.14 ms |
| `vmess` | **976.0 MB/s (827–1111)** | 497.5 MB/s (385–567) | +96.2% | **1471.6 MB/s (1462–1506)** | 867.6 MB/s (800–894) | +69.6% | 4.18 / 6.48 ms |
| `anytls` | **1205.3 MB/s (756–1658)** | 547.7 MB/s (504–585) | +120.1% | **1560.3 MB/s (1544–1714)** | 1024.5 MB/s (837–1145) | +52.3% | 4.17 / 10.34 ms |
| `tuic` | **299.2 MB/s (270–325)** | 272.1 MB/s (264–284) | +9.9% | **335.2 MB/s (327–338)** | 272.3 MB/s (259–294) | +23.1% | 4.04 / 5.04 ms |
| `naive` | **927.5 MB/s (780–964)** | 291.7 MB/s (279–297) | +218.0% | **896.6 MB/s (868–937)** | 370.0 MB/s (356–380) | +142.3% | 4.86 / 7.61 ms |
| `http` | **3551.1 MB/s (3185–3623)** | 3068.1 MB/s (3047–3421) | +15.7% | **4088.1 MB/s (3863–4103)** | 3781.2 MB/s (3388–3946) | +8.1% | 4.96 / 6.58 ms |
| `socks` | **3537.5 MB/s (3511–3601)** | 3287.4 MB/s (3022–3489) | +7.6% | **3971.4 MB/s (3484–4304)** | 3631.2 MB/s (3522–3757) | +9.4% | 4.55 / 6.10 ms |
| `shadowtls` | **1484.6 MB/s (1293–1511)** | 257.3 MB/s (232–263) | +477.1% | **1870.8 MB/s (1813–1995)** | 432.4 MB/s (419–442) | +332.7% | 4.27 / 54.40 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1472.1 MB/s (1307–1609) | 632.5 MB/s (513–782) | +132.8% | 1840.8 MB/s (1611–1931) | 1324.0 MB/s (1261–1358) | +39.0% |
| `ss-chacha20` | 988.7 MB/s (785–1091) | 674.1 MB/s (606–699) | +46.7% | 1264.4 MB/s (1126–1351) | 1071.3 MB/s (1022–1180) | +18.0% |
| `ss-2022` | 1519.0 MB/s (1343–1587) | 769.8 MB/s (738–1012) | +97.3% | 1928.2 MB/s (1621–2018) | 1562.0 MB/s (1512–1640) | +23.4% |
| `ss-2022-multi` | 1434.0 MB/s (1329–1640) | N/A | N/A | 1933.4 MB/s (1667–2043) | N/A | N/A |
| `vless-plain` | 3410.5 MB/s (3062–3573) | 2192.5 MB/s (1833–2250) | +55.6% | 3953.8 MB/s (3793–4002) | 3177.5 MB/s (2796–3331) | +24.4% |
| `vless-tls-vision` | 1281.7 MB/s (1114–1321) | 1059.2 MB/s (990–1094) | +21.0% | 1784.1 MB/s (1667–1893) | 1461.8 MB/s (1409–1495) | +22.0% |
| `vless-reality-vision` | 874.7 MB/s (745–1075) | N/A | N/A | 1614.5 MB/s (1466–1646) | N/A | N/A |
| `trojan-tls` | 1414.4 MB/s (1336–1515) | 789.8 MB/s (748–1029) | +79.1% | 1986.9 MB/s (1902–2074) | 1516.8 MB/s (1428–1548) | +31.0% |
| `hysteria2` | 371.0 MB/s (322–397) | 254.9 MB/s (243–277) | +45.6% | 361.4 MB/s (357–386) | 302.7 MB/s (298–321) | +19.4% |
| `snell-v6` | 1299.9 MB/s (1016–1382) | 705.1 MB/s (593–866) | +84.3% | 1737.8 MB/s (1723–1836) | 1273.1 MB/s (1256–1368) | +36.5% |
| `vmess` | 976.0 MB/s (827–1111) | N/A | N/A | 1471.6 MB/s (1462–1506) | N/A | N/A |
| `anytls` | 1205.3 MB/s (756–1658) | N/A | N/A | 1560.3 MB/s (1544–1714) | N/A | N/A |
| `tuic` | 299.2 MB/s (270–325) | N/A | N/A | 335.2 MB/s (327–338) | N/A | N/A |
| `naive` | 927.5 MB/s (780–964) | N/A | N/A | 896.6 MB/s (868–937) | N/A | N/A |
| `http` | 3551.1 MB/s (3185–3623) | N/A | N/A | 4088.1 MB/s (3863–4103) | N/A | N/A |
| `socks` | 3537.5 MB/s (3511–3601) | N/A | N/A | 3971.4 MB/s (3484–4304) | N/A | N/A |
| `shadowtls` | 1484.6 MB/s (1293–1511) | N/A | N/A | 1870.8 MB/s (1813–1995) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1472.1 MB/s (1307–1609) | 930.6 MB/s (867–951) | +58.2% | 1840.8 MB/s (1611–1931) | 1445.9 MB/s (1391–1503) | +27.3% | 4.81 / 5.37 ms |
| `ss-chacha20` | 988.7 MB/s (785–1091) | 759.1 MB/s (742–796) | +30.3% | 1264.4 MB/s (1126–1351) | 1132.8 MB/s (1121–1187) | +11.6% | 4.91 / 4.82 ms |
| `ss-2022` | 1519.0 MB/s (1343–1587) | 1111.9 MB/s (939–1260) | +36.6% | 1928.2 MB/s (1621–2018) | 1637.0 MB/s (1621–1706) | +17.8% | 4.11 / 4.45 ms |
| `ss-2022-multi` | 1434.0 MB/s (1329–1640) | 1124.1 MB/s (984–1150) | +27.6% | 1933.4 MB/s (1667–2043) | 1710.5 MB/s (1588–1732) | +13.0% | 3.94 / 5.36 ms |
| `vless-plain` | 3410.5 MB/s (3062–3573) | 1726.6 MB/s (1692–1742) | +97.5% | 3953.8 MB/s (3793–4002) | 2532.8 MB/s (2396–2774) | +56.1% | 4.87 / 4.54 ms |
| `vless-tls-vision` | 1281.7 MB/s (1114–1321) | 847.1 MB/s (755–862) | +51.3% | 1784.1 MB/s (1667–1893) | 1404.5 MB/s (1364–1496) | +27.0% | 7.39 / 9.58 ms |
| `vless-reality-vision` | 874.7 MB/s (745–1075) | N/A | N/A | 1614.5 MB/s (1466–1646) | N/A | N/A | 7.38 / N/A ms |
| `trojan-tls` | 1414.4 MB/s (1336–1515) | 1017.2 MB/s (913–1052) | +39.0% | 1986.9 MB/s (1902–2074) | 1571.7 MB/s (1551–1576) | +26.4% | 9.43 / 9.61 ms |
| `hysteria2` | 371.0 MB/s (322–397) | 379.8 MB/s (341–394) | -2.3% | 361.4 MB/s (357–386) | 369.5 MB/s (369–381) | -2.2% | 5.24 / 4.47 ms |
| `snell-v6` | 1299.9 MB/s (1016–1382) | 838.5 MB/s (778–924) | +55.0% | 1737.8 MB/s (1723–1836) | 1338.3 MB/s (1309–1375) | +29.9% | 4.13 / 4.77 ms |
| `vmess` | 976.0 MB/s (827–1111) | N/A | N/A | 1471.6 MB/s (1462–1506) | N/A | N/A | 4.18 / N/A ms |
| `anytls` | 1205.3 MB/s (756–1658) | N/A | N/A | 1560.3 MB/s (1544–1714) | N/A | N/A | 4.17 / N/A ms |
| `tuic` | 299.2 MB/s (270–325) | N/A | N/A | 335.2 MB/s (327–338) | N/A | N/A | 4.04 / N/A ms |
| `naive` | 927.5 MB/s (780–964) | N/A | N/A | 896.6 MB/s (868–937) | N/A | N/A | 4.86 / N/A ms |
| `http` | 3551.1 MB/s (3185–3623) | N/A | N/A | 4088.1 MB/s (3863–4103) | N/A | N/A | 4.96 / N/A ms |
| `socks` | 3537.5 MB/s (3511–3601) | N/A | N/A | 3971.4 MB/s (3484–4304) | N/A | N/A | 4.55 / N/A ms |
| `shadowtls` | 1484.6 MB/s (1293–1511) | N/A | N/A | 1870.8 MB/s (1813–1995) | N/A | N/A | 4.27 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1472.1 MB/s (1307–1609) | 517.6 MB/s (446–606) | +184.4% | 1840.8 MB/s (1611–1931) | 1070.0 MB/s (988–1131) | +72.0% | 4.81 / 5.38 ms |
| `ss-chacha20` | 988.7 MB/s (785–1091) | 492.3 MB/s (484–511) | +100.8% | 1264.4 MB/s (1126–1351) | 904.6 MB/s (829–959) | +39.8% | 4.91 / 5.05 ms |
| `ss-2022` | 1519.0 MB/s (1343–1587) | 953.8 MB/s (847–993) | +59.3% | 1928.2 MB/s (1621–2018) | 1502.7 MB/s (1437–1536) | +28.3% | 4.11 / 5.42 ms |
| `ss-2022-multi` | 1434.0 MB/s (1329–1640) | 940.1 MB/s (892–969) | +52.5% | 1933.4 MB/s (1667–2043) | 1477.0 MB/s (1352–1596) | +30.9% | 3.94 / 5.14 ms |
| `vless-plain` | 3410.5 MB/s (3062–3573) | 3026.1 MB/s (2858–3387) | +12.7% | 3953.8 MB/s (3793–4002) | 3732.2 MB/s (3687–3936) | +5.9% | 4.87 / 4.76 ms |
| `vless-tls-vision` | 1281.7 MB/s (1114–1321) | 501.8 MB/s (468–616) | +155.4% | 1784.1 MB/s (1667–1893) | 1019.3 MB/s (955–1125) | +75.0% | 7.39 / 9.43 ms |
| `vless-reality-vision` | 874.7 MB/s (745–1075) | N/A | N/A | 1614.5 MB/s (1466–1646) | N/A | N/A | 7.38 / N/A ms |
| `trojan-tls` | 1414.4 MB/s (1336–1515) | 559.1 MB/s (473–617) | +153.0% | 1986.9 MB/s (1902–2074) | 1076.1 MB/s (1023–1125) | +84.6% | 9.43 / 11.21 ms |
| `hysteria2` | 371.0 MB/s (322–397) | 279.1 MB/s (269–283) | +32.9% | 361.4 MB/s (357–386) | 248.6 MB/s (248–260) | +45.4% | 5.24 / 5.67 ms |
| `snell-v6` | 1299.9 MB/s (1016–1382) | 595.7 MB/s (465–600) | +118.2% | 1737.8 MB/s (1723–1836) | 929.9 MB/s (889–958) | +86.9% | 4.13 / 6.44 ms |
| `vmess` | 976.0 MB/s (827–1111) | 406.6 MB/s (387–482) | +140.0% | 1471.6 MB/s (1462–1506) | 928.0 MB/s (825–970) | +58.6% | 4.18 / 4.46 ms |
| `anytls` | 1205.3 MB/s (756–1658) | 949.0 MB/s (825–965) | +27.0% | 1560.3 MB/s (1544–1714) | 1302.5 MB/s (1208–1354) | +19.8% | 4.17 / 9.22 ms |
| `tuic` | 299.2 MB/s (270–325) | 220.4 MB/s (216–235) | +35.8% | 335.2 MB/s (327–338) | 227.9 MB/s (223–242) | +47.1% | 4.04 / 4.77 ms |
| `naive` | 927.5 MB/s (780–964) | N/A | N/A | 896.6 MB/s (868–937) | N/A | N/A | 4.86 / N/A ms |
| `http` | 3551.1 MB/s (3185–3623) | 3304.8 MB/s (3054–3499) | +7.5% | 4088.1 MB/s (3863–4103) | 2517.3 MB/s (2030–3931) | +62.4% | 4.96 / 5.23 ms |
| `socks` | 3537.5 MB/s (3511–3601) | 740.5 MB/s (597–775) | +377.7% | 3971.4 MB/s (3484–4304) | 3757.8 MB/s (2617–4011) | +5.7% | 4.55 / 4.91 ms |
| `shadowtls` | 1484.6 MB/s (1293–1511) | 368.2 MB/s (332–378) | +303.2% | 1870.8 MB/s (1813–1995) | 598.7 MB/s (564–606) | +212.5% | 4.27 / 49.31 ms |
