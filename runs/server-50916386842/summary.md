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
| `ss-aes256` | **1478.7 MB/s (1363–1584)** | 428.1 MB/s (392–487) | +245.4% | **1789.8 MB/s (1738–1843)** | 813.6 MB/s (769–854) | +120.0% | 4.55 / 6.99 ms |
| `ss-chacha20` | **1030.1 MB/s (834–1047)** | 395.4 MB/s (375–427) | +160.5% | **1223.0 MB/s (1073–1357)** | 707.0 MB/s (676–748) | +73.0% | 4.56 / 7.72 ms |
| `ss-2022` | **1483.8 MB/s (1339–1653)** | 920.4 MB/s (845–1000) | +61.2% | **1865.0 MB/s (1705–2138)** | 1235.2 MB/s (1214–1281) | +51.0% | 4.76 / 6.11 ms |
| `ss-2022-multi` | **1512.3 MB/s (1306–1678)** | 899.5 MB/s (870–935) | +68.1% | **1831.1 MB/s (1707–2135)** | 1327.6 MB/s (1269–1398) | +37.9% | 4.63 / 4.60 ms |
| `vless-plain` | **3454.7 MB/s (3314–3518)** | 2100.9 MB/s (1834–2161) | +64.4% | **3931.2 MB/s (3492–4060)** | 2414.6 MB/s (2179–2723) | +62.8% | 4.57 / 4.62 ms |
| `vless-tls-vision` | **1186.2 MB/s (1068–1297)** | 503.9 MB/s (480–533) | +135.4% | **1840.1 MB/s (1721–1970)** | 868.1 MB/s (823–895) | +112.0% | 8.62 / 16.00 ms |
| `vless-reality-vision` | **1282.4 MB/s (1208–1292)** | 497.8 MB/s (481–541) | +157.6% | **1753.6 MB/s (1614–1760)** | 794.0 MB/s (785–860) | +120.8% | 10.54 / 34.76 ms |
| `trojan-tls` | **1453.0 MB/s (1406–1521)** | 500.4 MB/s (491–649) | +190.4% | **1988.9 MB/s (1906–2082)** | 900.7 MB/s (853–915) | +120.8% | 10.63 / 16.83 ms |
| `hysteria2` | **379.4 MB/s (327–405)** | 269.6 MB/s (263–274) | +40.7% | **379.4 MB/s (364–385)** | 271.1 MB/s (259–280) | +39.9% | 4.17 / 5.95 ms |
| `snell-v6` | **1297.0 MB/s (1003–1339)** | 361.1 MB/s (329–374) | +259.2% | **1807.3 MB/s (1766–1823)** | 691.4 MB/s (665–724) | +161.4% | 6.18 / 7.94 ms |
| `vmess` | **836.1 MB/s (770–1083)** | 474.3 MB/s (398–607) | +76.3% | **1483.1 MB/s (1400–1546)** | 844.8 MB/s (815–856) | +75.6% | 5.44 / 8.70 ms |
| `anytls` | **1110.3 MB/s (716–1252)** | 533.5 MB/s (504–554) | +108.1% | **1566.9 MB/s (1429–1624)** | 997.6 MB/s (914–1032) | +57.1% | 4.78 / 13.13 ms |
| `tuic` | **302.5 MB/s (269–332)** | 273.1 MB/s (267–278) | +10.8% | **338.7 MB/s (330–349)** | 275.0 MB/s (268–295) | +23.2% | 5.78 / 6.25 ms |
| `naive` | **951.3 MB/s (816–987)** | 284.6 MB/s (268–300) | +234.3% | **874.6 MB/s (845–931)** | 375.4 MB/s (363–379) | +133.0% | 5.42 / 10.58 ms |
| `http` | **2598.8 MB/s (2484–2873)** | 2567.6 MB/s (2247–2801) | +1.2% | **3095.5 MB/s (3000–3215)** | 2472.5 MB/s (1485–2719) | +25.2% | 6.41 / 6.57 ms |
| `socks` | **3022.5 MB/s (2908–3288)** | 1907.0 MB/s (1309–2403) | +58.5% | **3708.3 MB/s (3321–3960)** | 1873.8 MB/s (1665–1915) | +97.9% | 4.73 / 8.27 ms |
| `shadowtls` | **1433.7 MB/s (1217–1488)** | 260.1 MB/s (252–275) | +451.2% | **1979.8 MB/s (1799–2038)** | 450.8 MB/s (425–457) | +339.2% | 4.54 / 33.11 ms |
| `shadowtls-ss2022` | **1512.4 MB/s (1502–1633)** | 341.4 MB/s (330–357) | +343.0% | **2026.8 MB/s (1852–2040)** | 612.0 MB/s (607–629) | +231.2% | 4.53 / 34.16 ms |
| `shadowtls-snell-v6` | **1095.6 MB/s (1031–1154)** | 283.4 MB/s (277–312) | +286.6% | **1756.8 MB/s (1503–1813)** | 501.9 MB/s (471–531) | +250.0% | 5.77 / 32.51 ms |
| `shadowtls-vless-plain` | **3490.6 MB/s (3392–3555)** | 430.0 MB/s (398–457) | +711.7% | **3981.2 MB/s (3800–4061)** | 744.1 MB/s (709–777) | +435.0% | 4.39 / 28.89 ms |
| `shadowtls-vmess` | **894.3 MB/s (788–951)** | 266.7 MB/s (257–302) | +235.3% | **1504.4 MB/s (1452–1570)** | 467.9 MB/s (436–480) | +221.5% | 4.16 / 36.55 ms |
| `shadowtls-trojan` | **1361.8 MB/s (1269–1419)** | 324.2 MB/s (295–384) | +320.1% | **1921.9 MB/s (1899–1988)** | 538.6 MB/s (527–542) | +256.8% | 9.49 / 36.91 ms |
| `trusttunnel-h2` | **801.5 MB/s (712–850)** | - | - | **1309.5 MB/s (1224–1324)** | - | - | 4.23 / - ms |
| `trusttunnel-h3` | **310.6 MB/s (280–326)** | - | - | **607.3 MB/s (587–622)** | - | - | 4.89 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1478.7 MB/s (1363–1584) | 518.7 MB/s (507–708) | +185.1% | 1789.8 MB/s (1738–1843) | 1270.2 MB/s (1236–1281) | +40.9% |
| `ss-chacha20` | 1030.1 MB/s (834–1047) | 571.2 MB/s (517–700) | +80.3% | 1223.0 MB/s (1073–1357) | 1044.7 MB/s (991–1075) | +17.1% |
| `ss-2022` | 1483.8 MB/s (1339–1653) | 930.1 MB/s (676–1074) | +59.5% | 1865.0 MB/s (1705–2138) | 1555.7 MB/s (1546–1699) | +19.9% |
| `ss-2022-multi` | 1512.3 MB/s (1306–1678) | N/A | N/A | 1831.1 MB/s (1707–2135) | N/A | N/A |
| `vless-plain` | 3454.7 MB/s (3314–3518) | 1969.3 MB/s (1830–2139) | +75.4% | 3931.2 MB/s (3492–4060) | 3306.3 MB/s (3056–3347) | +18.9% |
| `vless-tls-vision` | 1186.2 MB/s (1068–1297) | 998.0 MB/s (978–1023) | +18.9% | 1840.1 MB/s (1721–1970) | 1406.9 MB/s (1323–1524) | +30.8% |
| `vless-reality-vision` | 1282.4 MB/s (1208–1292) | 724.7 MB/s (684–892) | +77.0% | 1753.6 MB/s (1614–1760) | 1253.9 MB/s (1215–1322) | +39.9% |
| `trojan-tls` | 1453.0 MB/s (1406–1521) | 835.2 MB/s (789–1045) | +74.0% | 1988.9 MB/s (1906–2082) | 1550.4 MB/s (1490–1586) | +28.3% |
| `hysteria2` | 379.4 MB/s (327–405) | 252.3 MB/s (245–262) | +50.3% | 379.4 MB/s (364–385) | 306.9 MB/s (292–310) | +23.6% |
| `snell-v6` | 1297.0 MB/s (1003–1339) | 693.3 MB/s (583–715) | +87.1% | 1807.3 MB/s (1766–1823) | 1314.4 MB/s (1280–1320) | +37.5% |
| `vmess` | 836.1 MB/s (770–1083) | N/A | N/A | 1483.1 MB/s (1400–1546) | N/A | N/A |
| `anytls` | 1110.3 MB/s (716–1252) | N/A | N/A | 1566.9 MB/s (1429–1624) | N/A | N/A |
| `tuic` | 302.5 MB/s (269–332) | N/A | N/A | 338.7 MB/s (330–349) | N/A | N/A |
| `naive` | 951.3 MB/s (816–987) | N/A | N/A | 874.6 MB/s (845–931) | N/A | N/A |
| `http` | 2598.8 MB/s (2484–2873) | N/A | N/A | 3095.5 MB/s (3000–3215) | N/A | N/A |
| `socks` | 3022.5 MB/s (2908–3288) | N/A | N/A | 3708.3 MB/s (3321–3960) | N/A | N/A |
| `shadowtls` | 1433.7 MB/s (1217–1488) | N/A | N/A | 1979.8 MB/s (1799–2038) | N/A | N/A |
| `shadowtls-ss2022` | 1512.4 MB/s (1502–1633) | N/A | N/A | 2026.8 MB/s (1852–2040) | N/A | N/A |
| `shadowtls-snell-v6` | 1095.6 MB/s (1031–1154) | N/A | N/A | 1756.8 MB/s (1503–1813) | N/A | N/A |
| `shadowtls-vless-plain` | 3490.6 MB/s (3392–3555) | N/A | N/A | 3981.2 MB/s (3800–4061) | N/A | N/A |
| `shadowtls-vmess` | 894.3 MB/s (788–951) | N/A | N/A | 1504.4 MB/s (1452–1570) | N/A | N/A |
| `shadowtls-trojan` | 1361.8 MB/s (1269–1419) | N/A | N/A | 1921.9 MB/s (1899–1988) | N/A | N/A |
| `trusttunnel-h2` | 801.5 MB/s (712–850) | N/A | N/A | 1309.5 MB/s (1224–1324) | N/A | N/A |
| `trusttunnel-h3` | 310.6 MB/s (280–326) | N/A | N/A | 607.3 MB/s (587–622) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 801.5 MB/s (712–850) | 317.8 MB/s (312–331) | +152.2% | 1309.5 MB/s (1224–1324) | 417.6 MB/s (404–433) | +213.6% | 4.23 / 5.18 ms | 0.844 / 4.656 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1478.7 MB/s (1363–1584) | 802.7 MB/s (765–810) | +84.2% | 1789.8 MB/s (1738–1843) | 1376.5 MB/s (1288–1457) | +30.0% | 4.55 / 5.09 ms |
| `ss-chacha20` | 1030.1 MB/s (834–1047) | 727.8 MB/s (630–751) | +41.5% | 1223.0 MB/s (1073–1357) | 1112.7 MB/s (1077–1199) | +9.9% | 4.56 / 5.40 ms |
| `ss-2022` | 1483.8 MB/s (1339–1653) | 1049.8 MB/s (1001–1113) | +41.3% | 1865.0 MB/s (1705–2138) | 1694.7 MB/s (1645–1783) | +10.1% | 4.76 / 3.90 ms |
| `ss-2022-multi` | 1512.3 MB/s (1306–1678) | 1187.6 MB/s (1053–1241) | +27.3% | 1831.1 MB/s (1707–2135) | 1705.9 MB/s (1628–1738) | +7.3% | 4.63 / 4.37 ms |
| `vless-plain` | 3454.7 MB/s (3314–3518) | 1530.2 MB/s (1499–1647) | +125.8% | 3931.2 MB/s (3492–4060) | 2649.5 MB/s (2510–2727) | +48.4% | 4.57 / 5.26 ms |
| `vless-tls-vision` | 1186.2 MB/s (1068–1297) | 779.0 MB/s (735–818) | +52.3% | 1840.1 MB/s (1721–1970) | 1338.5 MB/s (1333–1411) | +37.5% | 8.62 / 11.59 ms |
| `vless-reality-vision` | 1282.4 MB/s (1208–1292) | N/A | N/A | 1753.6 MB/s (1614–1760) | N/A | N/A | 10.54 / N/A ms |
| `trojan-tls` | 1453.0 MB/s (1406–1521) | 1009.3 MB/s (975–1022) | +44.0% | 1988.9 MB/s (1906–2082) | 1548.6 MB/s (1433–1574) | +28.4% | 10.63 / 8.17 ms |
| `hysteria2` | 379.4 MB/s (327–405) | 370.6 MB/s (364–383) | +2.4% | 379.4 MB/s (364–385) | 363.9 MB/s (353–370) | +4.3% | 4.17 / 4.89 ms |
| `snell-v6` | 1297.0 MB/s (1003–1339) | 825.9 MB/s (764–906) | +57.0% | 1807.3 MB/s (1766–1823) | 1378.6 MB/s (1293–1421) | +31.1% | 6.18 / 3.84 ms |
| `vmess` | 836.1 MB/s (770–1083) | N/A | N/A | 1483.1 MB/s (1400–1546) | N/A | N/A | 5.44 / N/A ms |
| `anytls` | 1110.3 MB/s (716–1252) | N/A | N/A | 1566.9 MB/s (1429–1624) | N/A | N/A | 4.78 / N/A ms |
| `tuic` | 302.5 MB/s (269–332) | N/A | N/A | 338.7 MB/s (330–349) | N/A | N/A | 5.78 / N/A ms |
| `naive` | 951.3 MB/s (816–987) | N/A | N/A | 874.6 MB/s (845–931) | N/A | N/A | 5.42 / N/A ms |
| `http` | 2598.8 MB/s (2484–2873) | N/A | N/A | 3095.5 MB/s (3000–3215) | N/A | N/A | 6.41 / N/A ms |
| `socks` | 3022.5 MB/s (2908–3288) | N/A | N/A | 3708.3 MB/s (3321–3960) | N/A | N/A | 4.73 / N/A ms |
| `shadowtls` | 1433.7 MB/s (1217–1488) | N/A | N/A | 1979.8 MB/s (1799–2038) | N/A | N/A | 4.54 / N/A ms |
| `shadowtls-ss2022` | 1512.4 MB/s (1502–1633) | N/A | N/A | 2026.8 MB/s (1852–2040) | N/A | N/A | 4.53 / N/A ms |
| `shadowtls-snell-v6` | 1095.6 MB/s (1031–1154) | N/A | N/A | 1756.8 MB/s (1503–1813) | N/A | N/A | 5.77 / N/A ms |
| `shadowtls-vless-plain` | 3490.6 MB/s (3392–3555) | N/A | N/A | 3981.2 MB/s (3800–4061) | N/A | N/A | 4.39 / N/A ms |
| `shadowtls-vmess` | 894.3 MB/s (788–951) | N/A | N/A | 1504.4 MB/s (1452–1570) | N/A | N/A | 4.16 / N/A ms |
| `shadowtls-trojan` | 1361.8 MB/s (1269–1419) | N/A | N/A | 1921.9 MB/s (1899–1988) | N/A | N/A | 9.49 / N/A ms |
| `trusttunnel-h2` | 801.5 MB/s (712–850) | N/A | N/A | 1309.5 MB/s (1224–1324) | N/A | N/A | 4.23 / N/A ms |
| `trusttunnel-h3` | 310.6 MB/s (280–326) | N/A | N/A | 607.3 MB/s (587–622) | N/A | N/A | 4.89 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1478.7 MB/s (1363–1584) | 575.5 MB/s (527–588) | +156.9% | 1789.8 MB/s (1738–1843) | 997.0 MB/s (987–1069) | +79.5% | 4.55 / 4.48 ms |
| `ss-chacha20` | 1030.1 MB/s (834–1047) | 406.8 MB/s (396–561) | +153.2% | 1223.0 MB/s (1073–1357) | 896.2 MB/s (805–928) | +36.5% | 4.56 / 6.35 ms |
| `ss-2022` | 1483.8 MB/s (1339–1653) | 935.4 MB/s (913–972) | +58.6% | 1865.0 MB/s (1705–2138) | 1553.6 MB/s (1394–1605) | +20.0% | 4.76 / 4.67 ms |
| `ss-2022-multi` | 1512.3 MB/s (1306–1678) | 947.3 MB/s (871–1068) | +59.6% | 1831.1 MB/s (1707–2135) | 1519.0 MB/s (1369–1589) | +20.5% | 4.63 / 5.38 ms |
| `vless-plain` | 3454.7 MB/s (3314–3518) | 3363.1 MB/s (1807–3470) | +2.7% | 3931.2 MB/s (3492–4060) | 3714.2 MB/s (3601–3899) | +5.8% | 4.57 / 5.51 ms |
| `vless-tls-vision` | 1186.2 MB/s (1068–1297) | 532.4 MB/s (490–580) | +122.8% | 1840.1 MB/s (1721–1970) | 1058.7 MB/s (1015–1156) | +73.8% | 8.62 / 16.60 ms |
| `vless-reality-vision` | 1282.4 MB/s (1208–1292) | **FAIL** | SOCKS5 reply error: b'\x05\x01\x00\x01\x00\x00\x00\x00\x00\x00' | 1753.6 MB/s (1614–1760) | **FAIL** | — | 10.54 / FAIL |
| `trojan-tls` | 1453.0 MB/s (1406–1521) | 521.4 MB/s (486–570) | +178.7% | 1988.9 MB/s (1906–2082) | 1046.0 MB/s (959–1140) | +90.1% | 10.63 / 13.42 ms |
| `hysteria2` | 379.4 MB/s (327–405) | 284.2 MB/s (267–287) | +33.5% | 379.4 MB/s (364–385) | 252.7 MB/s (240–265) | +50.1% | 4.17 / 5.43 ms |
| `snell-v6` | 1297.0 MB/s (1003–1339) | 489.3 MB/s (391–603) | +165.0% | 1807.3 MB/s (1766–1823) | 932.6 MB/s (878–986) | +93.8% | 6.18 / 6.37 ms |
| `vmess` | 836.1 MB/s (770–1083) | 482.7 MB/s (443–579) | +73.2% | 1483.1 MB/s (1400–1546) | 934.8 MB/s (854–954) | +58.7% | 5.44 / 7.64 ms |
| `anytls` | 1110.3 MB/s (716–1252) | 976.1 MB/s (786–984) | +13.8% | 1566.9 MB/s (1429–1624) | 1302.0 MB/s (1234–1333) | +20.3% | 4.78 / 7.04 ms |
| `tuic` | 302.5 MB/s (269–332) | 220.5 MB/s (217–230) | +37.2% | 338.7 MB/s (330–349) | 233.5 MB/s (231–244) | +45.1% | 5.78 / 5.18 ms |
| `naive` | 951.3 MB/s (816–987) | **FAIL** | timed out | 874.6 MB/s (845–931) | **FAIL** | — | 5.42 / FAIL |
| `http` | 2598.8 MB/s (2484–2873) | 3432.2 MB/s (2956–3512) | -24.3% | 3095.5 MB/s (3000–3215) | 3784.9 MB/s (3456–4124) | -18.2% | 6.41 / 6.11 ms |
| `socks` | 3022.5 MB/s (2908–3288) | 3451.8 MB/s (3130–3542) | -12.4% | 3708.3 MB/s (3321–3960) | 2343.1 MB/s (2130–4000) | +58.3% | 4.73 / 4.79 ms |
| `shadowtls` | 1433.7 MB/s (1217–1488) | 329.0 MB/s (317–355) | +335.8% | 1979.8 MB/s (1799–2038) | 485.0 MB/s (479–496) | +308.2% | 4.54 / 35.59 ms |
| `shadowtls-ss2022` | 1512.4 MB/s (1502–1633) | 489.1 MB/s (474–499) | +209.2% | 2026.8 MB/s (1852–2040) | 729.5 MB/s (703–745) | +177.8% | 4.53 / 28.06 ms |
| `shadowtls-snell-v6` | 1095.6 MB/s (1031–1154) | 346.1 MB/s (311–354) | +216.6% | 1756.8 MB/s (1503–1813) | 572.3 MB/s (532–594) | +206.9% | 5.77 / 32.12 ms |
| `shadowtls-vless-plain` | 3490.6 MB/s (3392–3555) | 420.0 MB/s (415–452) | +731.2% | 3981.2 MB/s (3800–4061) | 697.8 MB/s (646–707) | +470.5% | 4.39 / 31.38 ms |
| `shadowtls-vmess` | 894.3 MB/s (788–951) | 355.8 MB/s (348–361) | +151.4% | 1504.4 MB/s (1452–1570) | 564.7 MB/s (532–586) | +166.4% | 4.16 / 31.06 ms |
| `shadowtls-trojan` | 1361.8 MB/s (1269–1419) | 351.7 MB/s (327–364) | +287.2% | 1921.9 MB/s (1899–1988) | 598.8 MB/s (577–613) | +220.9% | 9.49 / 40.38 ms |
| `trusttunnel-h2` | 801.5 MB/s (712–850) | N/A | N/A | 1309.5 MB/s (1224–1324) | N/A | N/A | 4.23 / N/A ms |
| `trusttunnel-h3` | 310.6 MB/s (280–326) | N/A | N/A | 607.3 MB/s (587–622) | N/A | N/A | 4.89 / N/A ms |
