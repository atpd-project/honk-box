## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2163.5 MB/s (2114–2407)** | 908.9 MB/s (867–968) | +138.0% | **2800.1 MB/s (2430–2900)** | 1513.0 MB/s (1426–1631) | +85.1% | 3.05 / 4.57 ms |
| `ss-chacha20` | **1162.9 MB/s (1018–1214)** | 661.2 MB/s (636–684) | +75.9% | **1457.1 MB/s (1359–1541)** | 1115.5 MB/s (1063–1126) | +30.6% | 2.85 / 3.32 ms |
| `ss-2022` | **2346.6 MB/s (2265–2493)** | 1489.1 MB/s (1432–1581) | +57.6% | **3080.1 MB/s (2608–3128)** | 2169.7 MB/s (1973–2288) | +42.0% | 3.27 / 4.42 ms |
| `ss-2022-multi` | **2441.0 MB/s (2253–2491)** | 1441.0 MB/s (1384–1788) | +69.4% | **2960.4 MB/s (2869–3136)** | 1929.4 MB/s (1834–2011) | +53.4% | 2.89 / 3.79 ms |
| `vless-plain` | **3771.3 MB/s (3735–4251)** | 2724.9 MB/s (2278–3031) | +38.4% | **5514.0 MB/s (5098–5662)** | 3574.5 MB/s (3537–4077) | +54.3% | 2.86 / 4.29 ms |
| `vless-tls-vision` | **2177.2 MB/s (1791–2297)** | 961.8 MB/s (941–1022) | +126.4% | **2651.6 MB/s (2523–2677)** | 1502.3 MB/s (1317–1594) | +76.5% | 6.61 / 13.66 ms |
| `vless-reality-vision` | **2065.6 MB/s (1910–2178)** | 868.2 MB/s (807–931) | +137.9% | **2593.0 MB/s (2545–2753)** | 1416.8 MB/s (1332–1442) | +83.0% | 8.83 / 26.33 ms |
| `trojan-tls` | **2003.8 MB/s (1890–2365)** | 958.8 MB/s (911–1049) | +109.0% | **2747.2 MB/s (2611–2906)** | 1511.8 MB/s (1412–1604) | +81.7% | 6.78 / 12.92 ms |
| `hysteria2` | **656.3 MB/s (566–698)** | 477.9 MB/s (443–487) | +37.3% | **688.4 MB/s (653–691)** | 422.5 MB/s (387–432) | +62.9% | 3.32 / 3.98 ms |
| `snell-v6` | **2038.1 MB/s (1888–2277)** | 739.5 MB/s (737–818) | +175.6% | **2521.5 MB/s (2388–2615)** | 1230.0 MB/s (1170–1287) | +105.0% | 4.01 / 5.09 ms |
| `vmess` | **1578.9 MB/s (1446–1648)** | 889.3 MB/s (755–948) | +77.6% | **2251.7 MB/s (2092–2361)** | 1547.6 MB/s (1382–1636) | +45.5% | 2.95 / 5.91 ms |
| `anytls` | **1426.8 MB/s (949–1665)** | 1038.4 MB/s (954–1097) | +37.4% | **2119.0 MB/s (1692–2155)** | 1851.4 MB/s (1759–1939) | +14.5% | 2.89 / 3.32 ms |
| `tuic` | **542.7 MB/s (457–578)** | 455.7 MB/s (432–490) | +19.1% | **569.0 MB/s (539–586)** | 427.9 MB/s (420–466) | +33.0% | 3.33 / 3.86 ms |
| `naive` | **1497.7 MB/s (1118–1574)** | 692.3 MB/s (597–715) | +116.3% | **1443.5 MB/s (1424–1538)** | 782.5 MB/s (773–827) | +84.5% | 3.45 / 4.33 ms |
| `http` | **3779.8 MB/s (3228–4201)** | 3668.1 MB/s (3615–3877) | +3.0% | **5224.5 MB/s (4676–5858)** | 5062.4 MB/s (4925–5215) | +3.2% | 3.27 / 4.04 ms |
| `socks` | **3835.4 MB/s (3530–4041)** | 3358.9 MB/s (3304–3648) | +14.2% | **5261.8 MB/s (4796–5634)** | 4704.6 MB/s (4530–5036) | +11.8% | 3.80 / 3.73 ms |
| `shadowtls` | **807.0 MB/s (715–822)** | 449.1 MB/s (443–470) | +79.7% | **1030.6 MB/s (995–1071)** | 695.8 MB/s (685–723) | +48.1% | 21.96 / 26.37 ms |
| `shadowtls-ss2022` | **737.7 MB/s (679–780)** | 535.6 MB/s (517–600) | +37.7% | **1031.8 MB/s (989–1058)** | 850.9 MB/s (838–877) | +21.3% | 20.31 / 25.01 ms |
| `shadowtls-snell-v6` | **740.0 MB/s (706–810)** | 470.7 MB/s (459–513) | +57.2% | **991.3 MB/s (968–1007)** | 755.1 MB/s (731–766) | +31.3% | 20.76 / 27.58 ms |
| `shadowtls-vless-plain` | **606.0 MB/s (543–683)** | 593.6 MB/s (544–599) | +2.1% | **1069.3 MB/s (1034–1100)** | 1039.7 MB/s (974–1116) | +2.8% | 19.95 / 24.10 ms |
| `shadowtls-vmess` | **733.3 MB/s (703–777)** | 449.2 MB/s (426–471) | +63.3% | **968.7 MB/s (955–994)** | 694.6 MB/s (684–728) | +39.5% | 21.79 / 26.26 ms |
| `shadowtls-trojan` | **748.5 MB/s (702–825)** | 510.5 MB/s (468–536) | +46.6% | **1005.5 MB/s (959–1030)** | 778.3 MB/s (758–810) | +29.2% | 26.61 / 30.39 ms |
| `trusttunnel-h2` | **1405.4 MB/s (1330–1497)** | - | - | **2057.4 MB/s (1861–2106)** | - | - | 3.28 / - ms |
| `trusttunnel-h3` | **560.6 MB/s (410–608)** | - | - | **899.8 MB/s (565–965)** | - | - | 3.55 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2163.5 MB/s (2114–2407) | 1222.0 MB/s (1200–1320) | +77.0% | 2800.1 MB/s (2430–2900) | 2253.1 MB/s (2184–2280) | +24.3% |
| `ss-chacha20` | 1162.9 MB/s (1018–1214) | 865.1 MB/s (667–903) | +34.4% | 1457.1 MB/s (1359–1541) | 1349.6 MB/s (1304–1438) | +8.0% |
| `ss-2022` | 2346.6 MB/s (2265–2493) | 1426.5 MB/s (1376–1549) | +64.5% | 3080.1 MB/s (2608–3128) | 2568.1 MB/s (2473–2697) | +19.9% |
| `ss-2022-multi` | 2441.0 MB/s (2253–2491) | N/A | N/A | 2960.4 MB/s (2869–3136) | N/A | N/A |
| `vless-plain` | 3771.3 MB/s (3735–4251) | 3170.8 MB/s (2972–3785) | +18.9% | 5514.0 MB/s (5098–5662) | 4734.6 MB/s (4556–4867) | +16.5% |
| `vless-tls-vision` | 2177.2 MB/s (1791–2297) | 1579.0 MB/s (1278–1757) | +37.9% | 2651.6 MB/s (2523–2677) | 2313.1 MB/s (2292–2421) | +14.6% |
| `vless-reality-vision` | 2065.6 MB/s (1910–2178) | 1114.4 MB/s (1048–1337) | +85.4% | 2593.0 MB/s (2545–2753) | 2058.5 MB/s (1990–2186) | +26.0% |
| `trojan-tls` | 2003.8 MB/s (1890–2365) | 1660.3 MB/s (1311–1877) | +20.7% | 2747.2 MB/s (2611–2906) | 2490.5 MB/s (2367–2584) | +10.3% |
| `hysteria2` | 656.3 MB/s (566–698) | 485.7 MB/s (399–499) | +35.1% | 688.4 MB/s (653–691) | 566.0 MB/s (535–576) | +21.6% |
| `snell-v6` | 2038.1 MB/s (1888–2277) | 1141.5 MB/s (965–1223) | +78.5% | 2521.5 MB/s (2388–2615) | 1937.3 MB/s (1880–2030) | +30.2% |
| `vmess` | 1578.9 MB/s (1446–1648) | N/A | N/A | 2251.7 MB/s (2092–2361) | N/A | N/A |
| `anytls` | 1426.8 MB/s (949–1665) | N/A | N/A | 2119.0 MB/s (1692–2155) | N/A | N/A |
| `tuic` | 542.7 MB/s (457–578) | N/A | N/A | 569.0 MB/s (539–586) | N/A | N/A |
| `naive` | 1497.7 MB/s (1118–1574) | N/A | N/A | 1443.5 MB/s (1424–1538) | N/A | N/A |
| `http` | 3779.8 MB/s (3228–4201) | N/A | N/A | 5224.5 MB/s (4676–5858) | N/A | N/A |
| `socks` | 3835.4 MB/s (3530–4041) | N/A | N/A | 5261.8 MB/s (4796–5634) | N/A | N/A |
| `shadowtls` | 807.0 MB/s (715–822) | N/A | N/A | 1030.6 MB/s (995–1071) | N/A | N/A |
| `shadowtls-ss2022` | 737.7 MB/s (679–780) | N/A | N/A | 1031.8 MB/s (989–1058) | N/A | N/A |
| `shadowtls-snell-v6` | 740.0 MB/s (706–810) | N/A | N/A | 991.3 MB/s (968–1007) | N/A | N/A |
| `shadowtls-vless-plain` | 606.0 MB/s (543–683) | N/A | N/A | 1069.3 MB/s (1034–1100) | N/A | N/A |
| `shadowtls-vmess` | 733.3 MB/s (703–777) | N/A | N/A | 968.7 MB/s (955–994) | N/A | N/A |
| `shadowtls-trojan` | 748.5 MB/s (702–825) | N/A | N/A | 1005.5 MB/s (959–1030) | N/A | N/A |
| `trusttunnel-h2` | 1405.4 MB/s (1330–1497) | N/A | N/A | 2057.4 MB/s (1861–2106) | N/A | N/A |
| `trusttunnel-h3` | 560.6 MB/s (410–608) | N/A | N/A | 899.8 MB/s (565–965) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1405.4 MB/s (1330–1497) | 610.9 MB/s (597–637) | +130.1% | 2057.4 MB/s (1861–2106) | 738.1 MB/s (718–770) | +178.8% | 3.28 / 3.90 ms | 0.562 / 2.562 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2163.5 MB/s (2114–2407) | 1868.4 MB/s (1590–1904) | +15.8% | 2800.1 MB/s (2430–2900) | 2568.9 MB/s (2435–2642) | +9.0% | 3.05 / 3.44 ms |
| `ss-chacha20` | 1162.9 MB/s (1018–1214) | 832.7 MB/s (825–839) | +39.7% | 1457.1 MB/s (1359–1541) | 1341.2 MB/s (1275–1427) | +8.6% | 2.85 / 2.89 ms |
| `ss-2022` | 2346.6 MB/s (2265–2493) | 1945.2 MB/s (1851–2210) | +20.6% | 3080.1 MB/s (2608–3128) | 2866.9 MB/s (2758–2979) | +7.4% | 3.27 / 3.03 ms |
| `ss-2022-multi` | 2441.0 MB/s (2253–2491) | 1969.6 MB/s (1818–2045) | +23.9% | 2960.4 MB/s (2869–3136) | 2854.1 MB/s (2651–3028) | +3.7% | 2.89 / 3.29 ms |
| `vless-plain` | 3771.3 MB/s (3735–4251) | 2161.0 MB/s (2017–2255) | +74.5% | 5514.0 MB/s (5098–5662) | 3426.2 MB/s (3211–3703) | +60.9% | 2.86 / 2.89 ms |
| `vless-tls-vision` | 2177.2 MB/s (1791–2297) | 1568.3 MB/s (1393–1728) | +38.8% | 2651.6 MB/s (2523–2677) | 2301.1 MB/s (2272–2410) | +15.2% | 6.61 / 6.93 ms |
| `vless-reality-vision` | 2065.6 MB/s (1910–2178) | N/A | N/A | 2593.0 MB/s (2545–2753) | N/A | N/A | 8.83 / N/A ms |
| `trojan-tls` | 2003.8 MB/s (1890–2365) | 1955.3 MB/s (1775–1964) | +2.5% | 2747.2 MB/s (2611–2906) | 2552.6 MB/s (2474–2587) | +7.6% | 6.78 / 5.95 ms |
| `hysteria2` | 656.3 MB/s (566–698) | 666.6 MB/s (528–688) | -1.5% | 688.4 MB/s (653–691) | 660.4 MB/s (651–676) | +4.2% | 3.32 / 3.31 ms |
| `snell-v6` | 2038.1 MB/s (1888–2277) | 1407.4 MB/s (1300–1763) | +44.8% | 2521.5 MB/s (2388–2615) | 2267.6 MB/s (2257–2366) | +11.2% | 4.01 / 3.44 ms |
| `vmess` | 1578.9 MB/s (1446–1648) | N/A | N/A | 2251.7 MB/s (2092–2361) | N/A | N/A | 2.95 / N/A ms |
| `anytls` | 1426.8 MB/s (949–1665) | N/A | N/A | 2119.0 MB/s (1692–2155) | N/A | N/A | 2.89 / N/A ms |
| `tuic` | 542.7 MB/s (457–578) | N/A | N/A | 569.0 MB/s (539–586) | N/A | N/A | 3.33 / N/A ms |
| `naive` | 1497.7 MB/s (1118–1574) | N/A | N/A | 1443.5 MB/s (1424–1538) | N/A | N/A | 3.45 / N/A ms |
| `http` | 3779.8 MB/s (3228–4201) | N/A | N/A | 5224.5 MB/s (4676–5858) | N/A | N/A | 3.27 / N/A ms |
| `socks` | 3835.4 MB/s (3530–4041) | N/A | N/A | 5261.8 MB/s (4796–5634) | N/A | N/A | 3.80 / N/A ms |
| `shadowtls` | 807.0 MB/s (715–822) | N/A | N/A | 1030.6 MB/s (995–1071) | N/A | N/A | 21.96 / N/A ms |
| `shadowtls-ss2022` | 737.7 MB/s (679–780) | N/A | N/A | 1031.8 MB/s (989–1058) | N/A | N/A | 20.31 / N/A ms |
| `shadowtls-snell-v6` | 740.0 MB/s (706–810) | N/A | N/A | 991.3 MB/s (968–1007) | N/A | N/A | 20.76 / N/A ms |
| `shadowtls-vless-plain` | 606.0 MB/s (543–683) | N/A | N/A | 1069.3 MB/s (1034–1100) | N/A | N/A | 19.95 / N/A ms |
| `shadowtls-vmess` | 733.3 MB/s (703–777) | N/A | N/A | 968.7 MB/s (955–994) | N/A | N/A | 21.79 / N/A ms |
| `shadowtls-trojan` | 748.5 MB/s (702–825) | N/A | N/A | 1005.5 MB/s (959–1030) | N/A | N/A | 26.61 / N/A ms |
| `trusttunnel-h2` | 1405.4 MB/s (1330–1497) | N/A | N/A | 2057.4 MB/s (1861–2106) | N/A | N/A | 3.28 / N/A ms |
| `trusttunnel-h3` | 560.6 MB/s (410–608) | N/A | N/A | 899.8 MB/s (565–965) | N/A | N/A | 3.55 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2163.5 MB/s (2114–2407) | 1012.3 MB/s (899–1103) | +113.7% | 2800.1 MB/s (2430–2900) | 1892.5 MB/s (1747–1956) | +48.0% | 3.05 / 3.29 ms |
| `ss-chacha20` | 1162.9 MB/s (1018–1214) | 682.4 MB/s (606–772) | +70.4% | 1457.1 MB/s (1359–1541) | 1161.5 MB/s (1085–1255) | +25.5% | 2.85 / 4.37 ms |
| `ss-2022` | 2346.6 MB/s (2265–2493) | 1532.3 MB/s (1397–1555) | +53.1% | 3080.1 MB/s (2608–3128) | 2413.1 MB/s (1865–2469) | +27.6% | 3.27 / 4.17 ms |
| `ss-2022-multi` | 2441.0 MB/s (2253–2491) | 1487.7 MB/s (1405–1645) | +64.1% | 2960.4 MB/s (2869–3136) | 2423.2 MB/s (2417–2504) | +22.2% | 2.89 / 3.60 ms |
| `vless-plain` | 3771.3 MB/s (3735–4251) | 3882.8 MB/s (3296–3978) | -2.9% | 5514.0 MB/s (5098–5662) | 4018.4 MB/s (3901–4881) | +37.2% | 2.86 / 3.39 ms |
| `vless-tls-vision` | 2177.2 MB/s (1791–2297) | 1030.5 MB/s (843–1094) | +111.3% | 2651.6 MB/s (2523–2677) | 1740.0 MB/s (1648–1845) | +52.4% | 6.61 / 8.37 ms |
| `vless-reality-vision` | 2065.6 MB/s (1910–2178) | 971.8 MB/s (836–1054) | +112.6% | 2593.0 MB/s (2545–2753) | 1700.4 MB/s (1675–1840) | +52.5% | 8.83 / 10.61 ms |
| `trojan-tls` | 2003.8 MB/s (1890–2365) | 1045.1 MB/s (895–1056) | +91.7% | 2747.2 MB/s (2611–2906) | 1811.3 MB/s (1769–1945) | +51.7% | 6.78 / 7.67 ms |
| `hysteria2` | 656.3 MB/s (566–698) | 506.3 MB/s (458–526) | +29.6% | 688.4 MB/s (653–691) | 456.3 MB/s (447–474) | +50.9% | 3.32 / 3.31 ms |
| `snell-v6` | 2038.1 MB/s (1888–2277) | 968.1 MB/s (867–1025) | +110.5% | 2521.5 MB/s (2388–2615) | 1733.5 MB/s (1570–1751) | +45.5% | 4.01 / 3.96 ms |
| `vmess` | 1578.9 MB/s (1446–1648) | 943.0 MB/s (851–1025) | +67.4% | 2251.7 MB/s (2092–2361) | 1734.3 MB/s (1614–1899) | +29.8% | 2.95 / 4.36 ms |
| `anytls` | 1426.8 MB/s (949–1665) | 1350.7 MB/s (1238–1442) | +5.6% | 2119.0 MB/s (1692–2155) | 1928.3 MB/s (1741–1985) | +9.9% | 2.89 / 4.62 ms |
| `tuic` | 542.7 MB/s (457–578) | 389.4 MB/s (353–399) | +39.4% | 569.0 MB/s (539–586) | 408.7 MB/s (390–410) | +39.2% | 3.33 / 3.76 ms |
| `naive` | 1497.7 MB/s (1118–1574) | 875.3 MB/s (735–915) | +71.1% | 1443.5 MB/s (1424–1538) | 939.1 MB/s (922–991) | +53.7% | 3.45 / 4.65 ms |
| `http` | 3779.8 MB/s (3228–4201) | 3595.7 MB/s (3553–3806) | +5.1% | 5224.5 MB/s (4676–5858) | 4725.3 MB/s (3839–5482) | +10.6% | 3.27 / 3.56 ms |
| `socks` | 3835.4 MB/s (3530–4041) | 1459.6 MB/s (1276–1578) | +162.8% | 5261.8 MB/s (4796–5634) | 3667.8 MB/s (3308–5103) | +43.5% | 3.80 / 3.50 ms |
| `shadowtls` | 807.0 MB/s (715–822) | 553.7 MB/s (528–568) | +45.8% | 1030.6 MB/s (995–1071) | 876.0 MB/s (859–905) | +17.7% | 21.96 / 21.72 ms |
| `shadowtls-ss2022` | 737.7 MB/s (679–780) | 664.1 MB/s (657–689) | +11.1% | 1031.8 MB/s (989–1058) | 965.0 MB/s (902–986) | +6.9% | 20.31 / 21.56 ms |
| `shadowtls-snell-v6` | 740.0 MB/s (706–810) | 534.1 MB/s (512–564) | +38.6% | 991.3 MB/s (968–1007) | 827.7 MB/s (803–841) | +19.8% | 20.76 / 24.16 ms |
| `shadowtls-vless-plain` | 606.0 MB/s (543–683) | 645.1 MB/s (570–665) | -6.1% | 1069.3 MB/s (1034–1100) | 926.3 MB/s (903–943) | +15.4% | 19.95 / 22.09 ms |
| `shadowtls-vmess` | 733.3 MB/s (703–777) | 520.8 MB/s (503–558) | +40.8% | 968.7 MB/s (955–994) | 831.5 MB/s (802–835) | +16.5% | 21.79 / 25.30 ms |
| `shadowtls-trojan` | 748.5 MB/s (702–825) | 538.7 MB/s (477–587) | +38.9% | 1005.5 MB/s (959–1030) | 796.0 MB/s (783–851) | +26.3% | 26.61 / 30.78 ms |
| `trusttunnel-h2` | 1405.4 MB/s (1330–1497) | N/A | N/A | 2057.4 MB/s (1861–2106) | N/A | N/A | 3.28 / N/A ms |
| `trusttunnel-h3` | 560.6 MB/s (410–608) | N/A | N/A | 899.8 MB/s (565–965) | N/A | N/A | 3.55 / N/A ms |
