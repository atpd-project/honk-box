## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2144.8 MB/s (1846–2166)** | 584.5 MB/s (557–611) | +266.9% | **2510.5 MB/s (2313–2757)** | 1060.5 MB/s (1023–1097) | +136.7% | 2.88 / 5.07 ms |
| `ss-chacha20` | **974.7 MB/s (952–1270)** | 524.8 MB/s (514–605) | +85.7% | **1496.1 MB/s (1329–1515)** | 938.1 MB/s (901–954) | +59.5% | 3.96 / 4.28 ms |
| `ss-2022` | **2037.5 MB/s (1866–2140)** | 1272.8 MB/s (1169–1320) | +60.1% | **2580.5 MB/s (2292–2662)** | 1698.8 MB/s (1519–1719) | +51.9% | 3.32 / 4.95 ms |
| `ss-2022-multi` | **2177.6 MB/s (1839–2288)** | 1290.1 MB/s (1095–1320) | +68.8% | **2745.0 MB/s (2627–2882)** | 1716.6 MB/s (1609–1801) | +59.9% | 3.59 / 4.91 ms |
| `vless-plain` | **4325.1 MB/s (3938–4379)** | 2654.4 MB/s (2582–2769) | +62.9% | **4759.5 MB/s (4011–4954)** | 3544.6 MB/s (3418–3735) | +34.3% | 3.35 / 4.18 ms |
| `vless-tls-vision` | **1753.5 MB/s (1665–1824)** | 724.7 MB/s (685–777) | +142.0% | **2426.2 MB/s (2357–2467)** | 1104.9 MB/s (1060–1188) | +119.6% | 8.47 / 9.48 ms |
| `vless-reality-vision` | **1780.5 MB/s (1695–1825)** | 721.2 MB/s (656–743) | +146.9% | **2399.5 MB/s (2296–2491)** | 1110.8 MB/s (1050–1167) | +116.0% | 9.63 / 28.69 ms |
| `trojan-tls` | **1931.2 MB/s (1789–2043)** | 730.0 MB/s (704–816) | +164.5% | **2561.7 MB/s (2505–2688)** | 1171.9 MB/s (1137–1237) | +118.6% | 7.33 / 10.12 ms |
| `hysteria2` | **571.6 MB/s (463–600)** | 409.9 MB/s (380–413) | +39.5% | **528.6 MB/s (517–539)** | 383.9 MB/s (366–400) | +37.7% | 3.01 / 4.21 ms |
| `snell-v6` | **1563.5 MB/s (1506–2107)** | 477.7 MB/s (447–511) | +227.3% | **2391.2 MB/s (2225–2457)** | 973.4 MB/s (947–1000) | +145.7% | 4.13 / 5.97 ms |
| `vmess` | **1229.7 MB/s (1190–1502)** | 624.9 MB/s (610–633) | +96.8% | **2036.3 MB/s (1820–2187)** | 1103.7 MB/s (967–1185) | +84.5% | 3.51 / 5.07 ms |
| `anytls` | **1325.9 MB/s (977–1444)** | 930.6 MB/s (911–1029) | +42.5% | **1996.1 MB/s (1576–2033)** | 1323.7 MB/s (1239–1417) | +50.8% | 3.74 / 6.26 ms |
| `tuic` | **432.8 MB/s (401–462)** | 395.9 MB/s (395–405) | +9.3% | **470.4 MB/s (461–480)** | 393.8 MB/s (370–411) | +19.4% | 3.16 / 3.99 ms |
| `naive` | **1345.8 MB/s (1019–1378)** | 452.4 MB/s (443–470) | +197.5% | **1353.0 MB/s (1255–1394)** | 568.1 MB/s (542–582) | +138.2% | 3.09 / 6.01 ms |
| `http` | **4180.8 MB/s (4056–4238)** | 4275.0 MB/s (4107–4395) | -2.2% | **5055.6 MB/s (4961–5259)** | 4949.9 MB/s (4872–5081) | +2.1% | 3.16 / 4.11 ms |
| `socks` | **4281.4 MB/s (4068–4485)** | 4080.8 MB/s (4039–4114) | +4.9% | **4935.7 MB/s (4820–5182)** | 4831.3 MB/s (4418–5151) | +2.2% | 3.83 / 4.16 ms |
| `shadowtls` | **1815.6 MB/s (1795–1984)** | 345.3 MB/s (334–363) | +425.9% | **2540.6 MB/s (2226–2752)** | 561.1 MB/s (551–578) | +352.8% | 3.25 / 25.56 ms |
| `shadowtls-ss2022` | **2255.9 MB/s (2118–2300)** | 478.4 MB/s (456–496) | +371.6% | **2710.7 MB/s (2634–2864)** | 786.0 MB/s (745–822) | +244.9% | 3.56 / 26.38 ms |
| `shadowtls-snell-v6` | **1549.3 MB/s (1525–1557)** | 366.9 MB/s (354–393) | +322.3% | **2359.2 MB/s (2060–2418)** | 647.3 MB/s (620–694) | +264.5% | 3.43 / 23.60 ms |
| `shadowtls-vless-plain` | **4202.8 MB/s (4084–4733)** | 566.5 MB/s (556–573) | +641.8% | **5209.5 MB/s (3436–5355)** | 1009.6 MB/s (862–1034) | +416.0% | 3.88 / 24.65 ms |
| `shadowtls-vmess` | **1225.0 MB/s (1187–1437)** | 351.9 MB/s (344–362) | +248.1% | **2056.2 MB/s (1944–2090)** | 611.1 MB/s (550–632) | +236.5% | 4.14 / 23.21 ms |
| `shadowtls-trojan` | **1830.5 MB/s (1774–1871)** | 416.4 MB/s (409–442) | +339.6% | **2564.8 MB/s (2517–2664)** | 665.2 MB/s (604–710) | +285.5% | 5.14 / 37.39 ms |
| `trusttunnel-h2` | **1079.3 MB/s (1019–1122)** | - | - | **1777.1 MB/s (1744–1796)** | - | - | 3.51 / - ms |
| `trusttunnel-h3` | **447.0 MB/s (421–473)** | - | - | **855.8 MB/s (837–868)** | - | - | 3.43 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2144.8 MB/s (1846–2166) | 999.7 MB/s (772–1060) | +114.5% | 2510.5 MB/s (2313–2757) | 1864.9 MB/s (1697–1925) | +34.6% |
| `ss-chacha20` | 974.7 MB/s (952–1270) | 711.7 MB/s (626–798) | +37.0% | 1496.1 MB/s (1329–1515) | 1333.0 MB/s (1283–1358) | +12.2% |
| `ss-2022` | 2037.5 MB/s (1866–2140) | 1377.1 MB/s (1232–1530) | +48.0% | 2580.5 MB/s (2292–2662) | 2375.0 MB/s (2364–2394) | +8.7% |
| `ss-2022-multi` | 2177.6 MB/s (1839–2288) | N/A | N/A | 2745.0 MB/s (2627–2882) | N/A | N/A |
| `vless-plain` | 4325.1 MB/s (3938–4379) | 2958.9 MB/s (2671–3061) | +46.2% | 4759.5 MB/s (4011–4954) | 4046.1 MB/s (3916–4190) | +17.6% |
| `vless-tls-vision` | 1753.5 MB/s (1665–1824) | 1369.7 MB/s (1192–1392) | +28.0% | 2426.2 MB/s (2357–2467) | 2151.7 MB/s (2114–2238) | +12.8% |
| `vless-reality-vision` | 1780.5 MB/s (1695–1825) | 1181.2 MB/s (1079–1291) | +50.7% | 2399.5 MB/s (2296–2491) | 1945.2 MB/s (1781–2009) | +23.4% |
| `trojan-tls` | 1931.2 MB/s (1789–2043) | 1485.0 MB/s (1280–1557) | +30.0% | 2561.7 MB/s (2505–2688) | 2348.8 MB/s (2333–2461) | +9.1% |
| `hysteria2` | 571.6 MB/s (463–600) | 421.0 MB/s (389–430) | +35.8% | 528.6 MB/s (517–539) | 467.6 MB/s (446–487) | +13.1% |
| `snell-v6` | 1563.5 MB/s (1506–2107) | 1053.4 MB/s (990–1197) | +48.4% | 2391.2 MB/s (2225–2457) | 1917.9 MB/s (1709–2019) | +24.7% |
| `vmess` | 1229.7 MB/s (1190–1502) | N/A | N/A | 2036.3 MB/s (1820–2187) | N/A | N/A |
| `anytls` | 1325.9 MB/s (977–1444) | N/A | N/A | 1996.1 MB/s (1576–2033) | N/A | N/A |
| `tuic` | 432.8 MB/s (401–462) | N/A | N/A | 470.4 MB/s (461–480) | N/A | N/A |
| `naive` | 1345.8 MB/s (1019–1378) | N/A | N/A | 1353.0 MB/s (1255–1394) | N/A | N/A |
| `http` | 4180.8 MB/s (4056–4238) | N/A | N/A | 5055.6 MB/s (4961–5259) | N/A | N/A |
| `socks` | 4281.4 MB/s (4068–4485) | N/A | N/A | 4935.7 MB/s (4820–5182) | N/A | N/A |
| `shadowtls` | 1815.6 MB/s (1795–1984) | N/A | N/A | 2540.6 MB/s (2226–2752) | N/A | N/A |
| `shadowtls-ss2022` | 2255.9 MB/s (2118–2300) | N/A | N/A | 2710.7 MB/s (2634–2864) | N/A | N/A |
| `shadowtls-snell-v6` | 1549.3 MB/s (1525–1557) | N/A | N/A | 2359.2 MB/s (2060–2418) | N/A | N/A |
| `shadowtls-vless-plain` | 4202.8 MB/s (4084–4733) | N/A | N/A | 5209.5 MB/s (3436–5355) | N/A | N/A |
| `shadowtls-vmess` | 1225.0 MB/s (1187–1437) | N/A | N/A | 2056.2 MB/s (1944–2090) | N/A | N/A |
| `shadowtls-trojan` | 1830.5 MB/s (1774–1871) | N/A | N/A | 2564.8 MB/s (2517–2664) | N/A | N/A |
| `trusttunnel-h2` | 1079.3 MB/s (1019–1122) | N/A | N/A | 1777.1 MB/s (1744–1796) | N/A | N/A |
| `trusttunnel-h3` | 447.0 MB/s (421–473) | N/A | N/A | 855.8 MB/s (837–868) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1079.3 MB/s (1019–1122) | 482.7 MB/s (458–513) | +123.6% | 1777.1 MB/s (1744–1796) | 600.1 MB/s (583–625) | +196.1% | 3.51 / 3.87 ms | 0.625 / 3.125 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2144.8 MB/s (1846–2166) | 1279.1 MB/s (1251–1328) | +67.7% | 2510.5 MB/s (2313–2757) | 2056.7 MB/s (1994–2255) | +22.1% | 2.88 / 4.24 ms |
| `ss-chacha20` | 974.7 MB/s (952–1270) | 930.5 MB/s (788–1005) | +4.8% | 1496.1 MB/s (1329–1515) | 1394.7 MB/s (1365–1454) | +7.3% | 3.96 / 3.32 ms |
| `ss-2022` | 2037.5 MB/s (1866–2140) | 1572.4 MB/s (1411–1650) | +29.6% | 2580.5 MB/s (2292–2662) | 2572.4 MB/s (2470–2700) | +0.3% | 3.32 / 3.42 ms |
| `ss-2022-multi` | 2177.6 MB/s (1839–2288) | 1595.3 MB/s (1550–1945) | +36.5% | 2745.0 MB/s (2627–2882) | 2534.4 MB/s (2482–2723) | +8.3% | 3.59 / 3.55 ms |
| `vless-plain` | 4325.1 MB/s (3938–4379) | 2106.7 MB/s (2080–2143) | +105.3% | 4759.5 MB/s (4011–4954) | 3382.8 MB/s (3265–3516) | +40.7% | 3.35 / 3.47 ms |
| `vless-tls-vision` | 1753.5 MB/s (1665–1824) | 1249.6 MB/s (1137–1299) | +40.3% | 2426.2 MB/s (2357–2467) | 1974.1 MB/s (1818–2122) | +22.9% | 8.47 / 6.54 ms |
| `vless-reality-vision` | 1780.5 MB/s (1695–1825) | N/A | N/A | 2399.5 MB/s (2296–2491) | N/A | N/A | 9.63 / N/A ms |
| `trojan-tls` | 1931.2 MB/s (1789–2043) | 1597.2 MB/s (1563–1611) | +20.9% | 2561.7 MB/s (2505–2688) | 2351.5 MB/s (2291–2521) | +8.9% | 7.33 / 8.49 ms |
| `hysteria2` | 571.6 MB/s (463–600) | 527.2 MB/s (466–546) | +8.4% | 528.6 MB/s (517–539) | 511.2 MB/s (493–520) | +3.4% | 3.01 / 3.43 ms |
| `snell-v6` | 1563.5 MB/s (1506–2107) | 1329.9 MB/s (1291–1473) | +17.6% | 2391.2 MB/s (2225–2457) | 1973.2 MB/s (1931–2002) | +21.2% | 4.13 / 4.17 ms |
| `vmess` | 1229.7 MB/s (1190–1502) | N/A | N/A | 2036.3 MB/s (1820–2187) | N/A | N/A | 3.51 / N/A ms |
| `anytls` | 1325.9 MB/s (977–1444) | N/A | N/A | 1996.1 MB/s (1576–2033) | N/A | N/A | 3.74 / N/A ms |
| `tuic` | 432.8 MB/s (401–462) | N/A | N/A | 470.4 MB/s (461–480) | N/A | N/A | 3.16 / N/A ms |
| `naive` | 1345.8 MB/s (1019–1378) | N/A | N/A | 1353.0 MB/s (1255–1394) | N/A | N/A | 3.09 / N/A ms |
| `http` | 4180.8 MB/s (4056–4238) | N/A | N/A | 5055.6 MB/s (4961–5259) | N/A | N/A | 3.16 / N/A ms |
| `socks` | 4281.4 MB/s (4068–4485) | N/A | N/A | 4935.7 MB/s (4820–5182) | N/A | N/A | 3.83 / N/A ms |
| `shadowtls` | 1815.6 MB/s (1795–1984) | N/A | N/A | 2540.6 MB/s (2226–2752) | N/A | N/A | 3.25 / N/A ms |
| `shadowtls-ss2022` | 2255.9 MB/s (2118–2300) | N/A | N/A | 2710.7 MB/s (2634–2864) | N/A | N/A | 3.56 / N/A ms |
| `shadowtls-snell-v6` | 1549.3 MB/s (1525–1557) | N/A | N/A | 2359.2 MB/s (2060–2418) | N/A | N/A | 3.43 / N/A ms |
| `shadowtls-vless-plain` | 4202.8 MB/s (4084–4733) | N/A | N/A | 5209.5 MB/s (3436–5355) | N/A | N/A | 3.88 / N/A ms |
| `shadowtls-vmess` | 1225.0 MB/s (1187–1437) | N/A | N/A | 2056.2 MB/s (1944–2090) | N/A | N/A | 4.14 / N/A ms |
| `shadowtls-trojan` | 1830.5 MB/s (1774–1871) | N/A | N/A | 2564.8 MB/s (2517–2664) | N/A | N/A | 5.14 / N/A ms |
| `trusttunnel-h2` | 1079.3 MB/s (1019–1122) | N/A | N/A | 1777.1 MB/s (1744–1796) | N/A | N/A | 3.51 / N/A ms |
| `trusttunnel-h3` | 447.0 MB/s (421–473) | N/A | N/A | 855.8 MB/s (837–868) | N/A | N/A | 3.43 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2144.8 MB/s (1846–2166) | 690.6 MB/s (617–714) | +210.6% | 2510.5 MB/s (2313–2757) | 1341.8 MB/s (1239–1465) | +87.1% | 2.88 / 3.74 ms |
| `ss-chacha20` | 974.7 MB/s (952–1270) | 639.1 MB/s (624–677) | +52.5% | 1496.1 MB/s (1329–1515) | 1146.8 MB/s (1066–1159) | +30.5% | 3.96 / 3.85 ms |
| `ss-2022` | 2037.5 MB/s (1866–2140) | 1274.2 MB/s (1223–1298) | +59.9% | 2580.5 MB/s (2292–2662) | 2055.4 MB/s (1812–2160) | +25.5% | 3.32 / 4.14 ms |
| `ss-2022-multi` | 2177.6 MB/s (1839–2288) | 1266.3 MB/s (1197–1298) | +72.0% | 2745.0 MB/s (2627–2882) | 2125.5 MB/s (1579–2167) | +29.1% | 3.59 / 3.87 ms |
| `vless-plain` | 4325.1 MB/s (3938–4379) | 4081.5 MB/s (3716–4195) | +6.0% | 4759.5 MB/s (4011–4954) | 4793.9 MB/s (4418–5010) | -0.7% | 3.35 / 3.80 ms |
| `vless-tls-vision` | 1753.5 MB/s (1665–1824) | 758.7 MB/s (691–820) | +131.1% | 2426.2 MB/s (2357–2467) | 1353.8 MB/s (1216–1626) | +79.2% | 8.47 / 6.50 ms |
| `vless-reality-vision` | 1780.5 MB/s (1695–1825) | 731.5 MB/s (355–773) | +143.4% | 2399.5 MB/s (2296–2491) | 1433.2 MB/s (1360–1523) | +67.4% | 9.63 / 7.08 ms |
| `trojan-tls` | 1931.2 MB/s (1789–2043) | 744.1 MB/s (714–769) | +159.5% | 2561.7 MB/s (2505–2688) | 1456.4 MB/s (1243–1534) | +75.9% | 7.33 / 9.51 ms |
| `hysteria2` | 571.6 MB/s (463–600) | 400.3 MB/s (386–416) | +42.8% | 528.6 MB/s (517–539) | 358.2 MB/s (349–381) | +47.6% | 3.01 / 3.52 ms |
| `snell-v6` | 1563.5 MB/s (1506–2107) | 646.4 MB/s (541–667) | +141.9% | 2391.2 MB/s (2225–2457) | 1178.3 MB/s (1135–1254) | +102.9% | 4.13 / 3.81 ms |
| `vmess` | 1229.7 MB/s (1190–1502) | 653.8 MB/s (584–698) | +88.1% | 2036.3 MB/s (1820–2187) | 1235.8 MB/s (1047–1300) | +64.8% | 3.51 / 5.91 ms |
| `anytls` | 1325.9 MB/s (977–1444) | 1240.8 MB/s (1107–1303) | +6.9% | 1996.1 MB/s (1576–2033) | 1644.8 MB/s (1577–1723) | +21.4% | 3.74 / 7.57 ms |
| `tuic` | 432.8 MB/s (401–462) | 320.6 MB/s (309–333) | +35.0% | 470.4 MB/s (461–480) | 321.0 MB/s (316–344) | +46.5% | 3.16 / 3.79 ms |
| `naive` | 1345.8 MB/s (1019–1378) | **FAIL** | timed out | 1353.0 MB/s (1255–1394) | **FAIL** | — | 3.09 / FAIL |
| `http` | 4180.8 MB/s (4056–4238) | 4203.7 MB/s (3894–4394) | -0.5% | 5055.6 MB/s (4961–5259) | 3591.8 MB/s (2658–4829) | +40.8% | 3.16 / 3.69 ms |
| `socks` | 4281.4 MB/s (4068–4485) | 4117.9 MB/s (4047–4383) | +4.0% | 4935.7 MB/s (4820–5182) | 2826.6 MB/s (2528–4486) | +74.6% | 3.83 / 3.55 ms |
| `shadowtls` | 1815.6 MB/s (1795–1984) | 484.3 MB/s (465–492) | +274.9% | 2540.6 MB/s (2226–2752) | 763.6 MB/s (747–816) | +232.7% | 3.25 / 24.04 ms |
| `shadowtls-ss2022` | 2255.9 MB/s (2118–2300) | 610.0 MB/s (595–627) | +269.8% | 2710.7 MB/s (2634–2864) | 909.1 MB/s (863–936) | +198.2% | 3.56 / 20.85 ms |
| `shadowtls-snell-v6` | 1549.3 MB/s (1525–1557) | 452.6 MB/s (430–466) | +242.3% | 2359.2 MB/s (2060–2418) | 757.5 MB/s (723–766) | +211.5% | 3.43 / 20.26 ms |
| `shadowtls-vless-plain` | 4202.8 MB/s (4084–4733) | 555.4 MB/s (548–562) | +656.7% | 5209.5 MB/s (3436–5355) | 877.8 MB/s (846–908) | +493.5% | 3.88 / 21.90 ms |
| `shadowtls-vmess` | 1225.0 MB/s (1187–1437) | 453.4 MB/s (452–460) | +170.1% | 2056.2 MB/s (1944–2090) | 746.5 MB/s (740–773) | +175.5% | 4.14 / 27.76 ms |
| `shadowtls-trojan` | 1830.5 MB/s (1774–1871) | 474.7 MB/s (452–488) | +285.6% | 2564.8 MB/s (2517–2664) | 758.1 MB/s (602–791) | +238.3% | 5.14 / 31.34 ms |
| `trusttunnel-h2` | 1079.3 MB/s (1019–1122) | N/A | N/A | 1777.1 MB/s (1744–1796) | N/A | N/A | 3.51 / N/A ms |
| `trusttunnel-h3` | 447.0 MB/s (421–473) | N/A | N/A | 855.8 MB/s (837–868) | N/A | N/A | 3.43 / N/A ms |
