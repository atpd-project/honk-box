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
| `ss-aes256` | **1846.0 MB/s (1770–2221)** | 579.9 MB/s (569–615) | +218.3% | **2364.8 MB/s (2150–2637)** | 1028.9 MB/s (1006–1111) | +129.8% | 3.47 / 6.09 ms |
| `ss-chacha20` | **1215.9 MB/s (956–1240)** | 481.9 MB/s (452–573) | +152.3% | **1363.8 MB/s (1270–1695)** | 933.7 MB/s (794–992) | +46.1% | 3.01 / 5.24 ms |
| `ss-2022` | **1929.4 MB/s (1870–2023)** | 1260.2 MB/s (1100–1332) | +53.1% | **2498.9 MB/s (2393–2846)** | 1674.5 MB/s (1576–1713) | +49.2% | 3.38 / 4.88 ms |
| `ss-2022-multi` | **1908.5 MB/s (1851–1911)** | 1272.8 MB/s (1008–1361) | +49.9% | **2726.8 MB/s (2457–2873)** | 1705.9 MB/s (1570–1834) | +59.8% | 3.76 / 4.61 ms |
| `vless-plain` | **4116.5 MB/s (3861–4308)** | 2718.0 MB/s (2560–2845) | +51.5% | **4865.5 MB/s (4183–5064)** | 3400.2 MB/s (3314–3482) | +43.1% | 4.10 / 5.62 ms |
| `vless-tls-vision` | **2005.0 MB/s (1876–2220)** | 685.6 MB/s (680–804) | +192.4% | **2471.2 MB/s (2432–2626)** | 1144.5 MB/s (1074–1158) | +115.9% | 5.83 / 17.72 ms |
| `vless-reality-vision` | **1719.2 MB/s (1692–1736)** | 669.7 MB/s (626–698) | +156.7% | **2394.4 MB/s (2368–2471)** | 1082.1 MB/s (1039–1166) | +121.3% | 7.60 / 26.87 ms |
| `trojan-tls` | **1881.7 MB/s (1857–1950)** | 714.7 MB/s (709–749) | +163.3% | **2595.9 MB/s (2535–2677)** | 1213.0 MB/s (1152–1273) | +114.0% | 5.82 / 14.09 ms |
| `hysteria2` | **492.1 MB/s (401–520)** | 396.3 MB/s (383–426) | +24.2% | **485.3 MB/s (473–500)** | 387.6 MB/s (377–412) | +25.2% | 3.58 / 3.66 ms |
| `snell-v6` | **1521.5 MB/s (1511–1600)** | 488.9 MB/s (470–533) | +211.2% | **2315.0 MB/s (2271–2359)** | 871.8 MB/s (835–967) | +165.6% | 3.83 / 5.44 ms |
| `vmess` | **1107.8 MB/s (1081–1132)** | 597.6 MB/s (557–619) | +85.4% | **1865.1 MB/s (1818–1930)** | 1102.4 MB/s (1069–1164) | +69.2% | 3.82 / 4.13 ms |
| `anytls` | **1650.6 MB/s (1037–1952)** | 767.3 MB/s (729–869) | +115.1% | **2085.8 MB/s (1973–2120)** | 1167.9 MB/s (1144–1469) | +78.6% | 3.14 / 6.81 ms |
| `tuic` | **393.7 MB/s (362–425)** | 388.2 MB/s (371–394) | +1.4% | **437.1 MB/s (418–449)** | 376.5 MB/s (371–380) | +16.1% | 3.16 / 3.53 ms |
| `naive` | **1249.8 MB/s (963–1317)** | 465.2 MB/s (457–479) | +168.7% | **1370.1 MB/s (1286–1403)** | 590.3 MB/s (577–640) | +132.1% | 3.74 / 9.45 ms |
| `http` | **4015.0 MB/s (3854–4146)** | 3960.7 MB/s (3816–4161) | +1.4% | **4652.5 MB/s (4314–5034)** | 4595.6 MB/s (4466–4751) | +1.2% | 4.30 / 3.92 ms |
| `socks` | **4107.3 MB/s (3973–4442)** | 4141.2 MB/s (4089–4180) | -0.8% | **4802.8 MB/s (3809–5131)** | 4629.4 MB/s (3917–4770) | +3.7% | 4.32 / 5.48 ms |
| `shadowtls` | **686.1 MB/s (638–704)** | 340.1 MB/s (320–341) | +101.7% | **1055.8 MB/s (1036–1118)** | 576.3 MB/s (552–590) | +83.2% | 19.52 / 26.92 ms |
| `shadowtls-ss2022` | **649.9 MB/s (647–650)** | 456.9 MB/s (451–505) | +42.2% | **1015.9 MB/s (983–1027)** | 792.8 MB/s (739–818) | +28.1% | 22.13 / 24.67 ms |
| `shadowtls-snell-v6` | **637.3 MB/s (612–674)** | 375.1 MB/s (362–386) | +69.9% | **988.7 MB/s (943–1014)** | 675.3 MB/s (654–695) | +46.4% | 22.83 / 26.65 ms |
| `shadowtls-vless-plain` | **604.4 MB/s (597–613)** | 580.2 MB/s (564–585) | +4.2% | **984.9 MB/s (906–1061)** | 982.6 MB/s (931–1067) | +0.2% | 18.75 / 25.46 ms |
| `shadowtls-vmess` | **695.0 MB/s (651–732)** | 363.6 MB/s (349–384) | +91.1% | **1042.7 MB/s (1008–1067)** | 609.4 MB/s (576–632) | +71.1% | 19.65 / 28.01 ms |
| `shadowtls-trojan` | **645.2 MB/s (632–672)** | 429.5 MB/s (353–441) | +50.2% | **1059.1 MB/s (999–1077)** | 678.6 MB/s (657–740) | +56.1% | 23.60 / 36.25 ms |
| `trusttunnel-h2` | **1079.8 MB/s (1048–1141)** | - | - | **1721.8 MB/s (1589–1815)** | - | - | 3.34 / - ms |
| `trusttunnel-h3` | **443.9 MB/s (417–470)** | - | - | **777.8 MB/s (756–809)** | - | - | 3.90 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1846.0 MB/s (1770–2221) | 944.2 MB/s (932–949) | +95.5% | 2364.8 MB/s (2150–2637) | 1925.3 MB/s (1836–2033) | +22.8% |
| `ss-chacha20` | 1215.9 MB/s (956–1240) | 720.2 MB/s (676–786) | +68.8% | 1363.8 MB/s (1270–1695) | 1316.6 MB/s (1270–1349) | +3.6% |
| `ss-2022` | 1929.4 MB/s (1870–2023) | 1356.5 MB/s (1264–1366) | +42.2% | 2498.9 MB/s (2393–2846) | 2295.3 MB/s (2248–2486) | +8.9% |
| `ss-2022-multi` | 1908.5 MB/s (1851–1911) | N/A | N/A | 2726.8 MB/s (2457–2873) | N/A | N/A |
| `vless-plain` | 4116.5 MB/s (3861–4308) | 2752.9 MB/s (2622–2991) | +49.5% | 4865.5 MB/s (4183–5064) | 4073.8 MB/s (3982–4274) | +19.4% |
| `vless-tls-vision` | 2005.0 MB/s (1876–2220) | 1230.2 MB/s (1181–1381) | +63.0% | 2471.2 MB/s (2432–2626) | 2258.8 MB/s (2115–2325) | +9.4% |
| `vless-reality-vision` | 1719.2 MB/s (1692–1736) | 1159.8 MB/s (1083–1178) | +48.2% | 2394.4 MB/s (2368–2471) | 1887.5 MB/s (1794–1945) | +26.9% |
| `trojan-tls` | 1881.7 MB/s (1857–1950) | 1340.1 MB/s (1232–1394) | +40.4% | 2595.9 MB/s (2535–2677) | 2332.2 MB/s (2270–2356) | +11.3% |
| `hysteria2` | 492.1 MB/s (401–520) | 422.1 MB/s (410–432) | +16.6% | 485.3 MB/s (473–500) | 474.6 MB/s (445–497) | +2.3% |
| `snell-v6` | 1521.5 MB/s (1511–1600) | 1147.4 MB/s (948–1287) | +32.6% | 2315.0 MB/s (2271–2359) | 1975.3 MB/s (1907–2037) | +17.2% |
| `vmess` | 1107.8 MB/s (1081–1132) | N/A | N/A | 1865.1 MB/s (1818–1930) | N/A | N/A |
| `anytls` | 1650.6 MB/s (1037–1952) | N/A | N/A | 2085.8 MB/s (1973–2120) | N/A | N/A |
| `tuic` | 393.7 MB/s (362–425) | N/A | N/A | 437.1 MB/s (418–449) | N/A | N/A |
| `naive` | 1249.8 MB/s (963–1317) | N/A | N/A | 1370.1 MB/s (1286–1403) | N/A | N/A |
| `http` | 4015.0 MB/s (3854–4146) | N/A | N/A | 4652.5 MB/s (4314–5034) | N/A | N/A |
| `socks` | 4107.3 MB/s (3973–4442) | N/A | N/A | 4802.8 MB/s (3809–5131) | N/A | N/A |
| `shadowtls` | 686.1 MB/s (638–704) | N/A | N/A | 1055.8 MB/s (1036–1118) | N/A | N/A |
| `shadowtls-ss2022` | 649.9 MB/s (647–650) | N/A | N/A | 1015.9 MB/s (983–1027) | N/A | N/A |
| `shadowtls-snell-v6` | 637.3 MB/s (612–674) | N/A | N/A | 988.7 MB/s (943–1014) | N/A | N/A |
| `shadowtls-vless-plain` | 604.4 MB/s (597–613) | N/A | N/A | 984.9 MB/s (906–1061) | N/A | N/A |
| `shadowtls-vmess` | 695.0 MB/s (651–732) | N/A | N/A | 1042.7 MB/s (1008–1067) | N/A | N/A |
| `shadowtls-trojan` | 645.2 MB/s (632–672) | N/A | N/A | 1059.1 MB/s (999–1077) | N/A | N/A |
| `trusttunnel-h2` | 1079.8 MB/s (1048–1141) | N/A | N/A | 1721.8 MB/s (1589–1815) | N/A | N/A |
| `trusttunnel-h3` | 443.9 MB/s (417–470) | N/A | N/A | 777.8 MB/s (756–809) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1079.8 MB/s (1048–1141) | 466.7 MB/s (450–484) | +131.4% | 1721.8 MB/s (1589–1815) | 582.0 MB/s (565–608) | +195.8% | 3.34 / 3.43 ms | 0.594 / 3.156 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1846.0 MB/s (1770–2221) | 1195.3 MB/s (1134–1309) | +54.4% | 2364.8 MB/s (2150–2637) | 2123.0 MB/s (2007–2170) | +11.4% | 3.47 / 3.27 ms |
| `ss-chacha20` | 1215.9 MB/s (956–1240) | 942.8 MB/s (936–962) | +29.0% | 1363.8 MB/s (1270–1695) | 1374.3 MB/s (1343–1434) | -0.8% | 3.01 / 3.61 ms |
| `ss-2022` | 1929.4 MB/s (1870–2023) | 1565.5 MB/s (1372–1717) | +23.2% | 2498.9 MB/s (2393–2846) | 2578.7 MB/s (2476–2627) | -3.1% | 3.38 / 3.45 ms |
| `ss-2022-multi` | 1908.5 MB/s (1851–1911) | 1621.9 MB/s (1411–1641) | +17.7% | 2726.8 MB/s (2457–2873) | 2527.7 MB/s (2368–2642) | +7.9% | 3.76 / 3.83 ms |
| `vless-plain` | 4116.5 MB/s (3861–4308) | 1929.6 MB/s (1833–1992) | +113.3% | 4865.5 MB/s (4183–5064) | 3160.9 MB/s (3048–3512) | +53.9% | 4.10 / 3.69 ms |
| `vless-tls-vision` | 2005.0 MB/s (1876–2220) | 1246.8 MB/s (1222–1272) | +60.8% | 2471.2 MB/s (2432–2626) | 1985.9 MB/s (1944–2087) | +24.4% | 5.83 / 9.29 ms |
| `vless-reality-vision` | 1719.2 MB/s (1692–1736) | N/A | N/A | 2394.4 MB/s (2368–2471) | N/A | N/A | 7.60 / N/A ms |
| `trojan-tls` | 1881.7 MB/s (1857–1950) | 1558.5 MB/s (1520–1592) | +20.7% | 2595.9 MB/s (2535–2677) | 2279.3 MB/s (2259–2350) | +13.9% | 5.82 / 6.35 ms |
| `hysteria2` | 492.1 MB/s (401–520) | 467.6 MB/s (446–480) | +5.3% | 485.3 MB/s (473–500) | 447.9 MB/s (443–454) | +8.4% | 3.58 / 3.88 ms |
| `snell-v6` | 1521.5 MB/s (1511–1600) | 1285.8 MB/s (1212–1309) | +18.3% | 2315.0 MB/s (2271–2359) | 1876.5 MB/s (1870–2029) | +23.4% | 3.83 / 4.81 ms |
| `vmess` | 1107.8 MB/s (1081–1132) | N/A | N/A | 1865.1 MB/s (1818–1930) | N/A | N/A | 3.82 / N/A ms |
| `anytls` | 1650.6 MB/s (1037–1952) | N/A | N/A | 2085.8 MB/s (1973–2120) | N/A | N/A | 3.14 / N/A ms |
| `tuic` | 393.7 MB/s (362–425) | N/A | N/A | 437.1 MB/s (418–449) | N/A | N/A | 3.16 / N/A ms |
| `naive` | 1249.8 MB/s (963–1317) | N/A | N/A | 1370.1 MB/s (1286–1403) | N/A | N/A | 3.74 / N/A ms |
| `http` | 4015.0 MB/s (3854–4146) | N/A | N/A | 4652.5 MB/s (4314–5034) | N/A | N/A | 4.30 / N/A ms |
| `socks` | 4107.3 MB/s (3973–4442) | N/A | N/A | 4802.8 MB/s (3809–5131) | N/A | N/A | 4.32 / N/A ms |
| `shadowtls` | 686.1 MB/s (638–704) | N/A | N/A | 1055.8 MB/s (1036–1118) | N/A | N/A | 19.52 / N/A ms |
| `shadowtls-ss2022` | 649.9 MB/s (647–650) | N/A | N/A | 1015.9 MB/s (983–1027) | N/A | N/A | 22.13 / N/A ms |
| `shadowtls-snell-v6` | 637.3 MB/s (612–674) | N/A | N/A | 988.7 MB/s (943–1014) | N/A | N/A | 22.83 / N/A ms |
| `shadowtls-vless-plain` | 604.4 MB/s (597–613) | N/A | N/A | 984.9 MB/s (906–1061) | N/A | N/A | 18.75 / N/A ms |
| `shadowtls-vmess` | 695.0 MB/s (651–732) | N/A | N/A | 1042.7 MB/s (1008–1067) | N/A | N/A | 19.65 / N/A ms |
| `shadowtls-trojan` | 645.2 MB/s (632–672) | N/A | N/A | 1059.1 MB/s (999–1077) | N/A | N/A | 23.60 / N/A ms |
| `trusttunnel-h2` | 1079.8 MB/s (1048–1141) | N/A | N/A | 1721.8 MB/s (1589–1815) | N/A | N/A | 3.34 / N/A ms |
| `trusttunnel-h3` | 443.9 MB/s (417–470) | N/A | N/A | 777.8 MB/s (756–809) | N/A | N/A | 3.90 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1846.0 MB/s (1770–2221) | 719.5 MB/s (662–739) | +156.6% | 2364.8 MB/s (2150–2637) | 1435.1 MB/s (1355–1472) | +64.8% | 3.47 / 3.58 ms |
| `ss-chacha20` | 1215.9 MB/s (956–1240) | 589.1 MB/s (575–670) | +106.4% | 1363.8 MB/s (1270–1695) | 1117.9 MB/s (1038–1199) | +22.0% | 3.01 / 4.31 ms |
| `ss-2022` | 1929.4 MB/s (1870–2023) | 1262.1 MB/s (1208–1288) | +52.9% | 2498.9 MB/s (2393–2846) | 1953.2 MB/s (1911–2028) | +27.9% | 3.38 / 4.04 ms |
| `ss-2022-multi` | 1908.5 MB/s (1851–1911) | 1220.5 MB/s (1077–1331) | +56.4% | 2726.8 MB/s (2457–2873) | 2039.2 MB/s (1656–2137) | +33.7% | 3.76 / 4.12 ms |
| `vless-plain` | 4116.5 MB/s (3861–4308) | 4055.4 MB/s (3784–4119) | +1.5% | 4865.5 MB/s (4183–5064) | 4650.8 MB/s (4455–4820) | +4.6% | 4.10 / 4.19 ms |
| `vless-tls-vision` | 2005.0 MB/s (1876–2220) | 722.8 MB/s (686–767) | +177.4% | 2471.2 MB/s (2432–2626) | 1443.1 MB/s (1379–1569) | +71.2% | 5.83 / 7.82 ms |
| `vless-reality-vision` | 1719.2 MB/s (1692–1736) | 746.6 MB/s (594–755) | +130.3% | 2394.4 MB/s (2368–2471) | 1373.3 MB/s (1278–1472) | +74.3% | 7.60 / 14.76 ms |
| `trojan-tls` | 1881.7 MB/s (1857–1950) | 731.5 MB/s (694–759) | +157.2% | 2595.9 MB/s (2535–2677) | 1388.9 MB/s (1281–1568) | +86.9% | 5.82 / 8.93 ms |
| `hysteria2` | 492.1 MB/s (401–520) | 386.3 MB/s (362–402) | +27.4% | 485.3 MB/s (473–500) | 348.1 MB/s (339–365) | +39.4% | 3.58 / 3.44 ms |
| `snell-v6` | 1521.5 MB/s (1511–1600) | 644.3 MB/s (551–702) | +136.2% | 2315.0 MB/s (2271–2359) | 1226.4 MB/s (1064–1279) | +88.8% | 3.83 / 7.78 ms |
| `vmess` | 1107.8 MB/s (1081–1132) | 617.7 MB/s (603–717) | +79.3% | 1865.1 MB/s (1818–1930) | 1324.8 MB/s (1205–1367) | +40.8% | 3.82 / 6.80 ms |
| `anytls` | 1650.6 MB/s (1037–1952) | 1223.1 MB/s (1004–1251) | +35.0% | 2085.8 MB/s (1973–2120) | 1697.7 MB/s (1592–1787) | +22.9% | 3.14 / 5.98 ms |
| `tuic` | 393.7 MB/s (362–425) | 305.3 MB/s (296–311) | +28.9% | 437.1 MB/s (418–449) | 315.8 MB/s (281–323) | +38.4% | 3.16 / 4.19 ms |
| `naive` | 1249.8 MB/s (963–1317) | 676.9 MB/s (675–701) | +84.6% | 1370.1 MB/s (1286–1403) | 732.7 MB/s (614–800) | +87.0% | 3.74 / 5.67 ms |
| `http` | 4015.0 MB/s (3854–4146) | 4133.0 MB/s (3930–4395) | -2.9% | 4652.5 MB/s (4314–5034) | 4628.0 MB/s (2552–4746) | +0.5% | 4.30 / 3.85 ms |
| `socks` | 4107.3 MB/s (3973–4442) | 2542.1 MB/s (2453–3009) | +61.6% | 4802.8 MB/s (3809–5131) | 3989.8 MB/s (3673–4672) | +20.4% | 4.32 / 4.65 ms |
| `shadowtls` | 686.1 MB/s (638–704) | 471.8 MB/s (466–494) | +45.4% | 1055.8 MB/s (1036–1118) | 764.6 MB/s (740–795) | +38.1% | 19.52 / 25.70 ms |
| `shadowtls-ss2022` | 649.9 MB/s (647–650) | 599.3 MB/s (587–603) | +8.4% | 1015.9 MB/s (983–1027) | 915.5 MB/s (881–931) | +11.0% | 22.13 / 26.07 ms |
| `shadowtls-snell-v6` | 637.3 MB/s (612–674) | 457.0 MB/s (444–464) | +39.4% | 988.7 MB/s (943–1014) | 744.8 MB/s (733–767) | +32.7% | 22.83 / 26.32 ms |
| `shadowtls-vless-plain` | 604.4 MB/s (597–613) | 558.1 MB/s (540–561) | +8.3% | 984.9 MB/s (906–1061) | 909.8 MB/s (897–938) | +8.3% | 18.75 / 24.95 ms |
| `shadowtls-vmess` | 695.0 MB/s (651–732) | 453.2 MB/s (403–486) | +53.3% | 1042.7 MB/s (1008–1067) | 744.8 MB/s (731–770) | +40.0% | 19.65 / 24.32 ms |
| `shadowtls-trojan` | 645.2 MB/s (632–672) | 465.4 MB/s (453–469) | +38.6% | 1059.1 MB/s (999–1077) | 785.1 MB/s (755–795) | +34.9% | 23.60 / 28.64 ms |
| `trusttunnel-h2` | 1079.8 MB/s (1048–1141) | N/A | N/A | 1721.8 MB/s (1589–1815) | N/A | N/A | 3.34 / N/A ms |
| `trusttunnel-h3` | 443.9 MB/s (417–470) | N/A | N/A | 777.8 MB/s (756–809) | N/A | N/A | 3.90 / N/A ms |
