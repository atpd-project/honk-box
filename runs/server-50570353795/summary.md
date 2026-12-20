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
| `ss-aes256` | **1904.5 MB/s (1756–2086)** | 572.4 MB/s (536–588) | +232.7% | **2231.5 MB/s (2171–2538)** | 1021.5 MB/s (970–1090) | +118.5% | 3.13 / 6.65 ms |
| `ss-chacha20` | **1157.8 MB/s (960–1271)** | 500.1 MB/s (497–513) | +131.5% | **1343.9 MB/s (1303–1418)** | 874.7 MB/s (835–898) | +53.6% | 4.09 / 4.54 ms |
| `ss-2022` | **2054.3 MB/s (1834–2255)** | 1203.8 MB/s (1014–1270) | +70.7% | **2574.3 MB/s (2473–2752)** | 1617.2 MB/s (1443–1675) | +59.2% | 3.56 / 4.28 ms |
| `ss-2022-multi` | **2000.6 MB/s (1728–2143)** | 1186.2 MB/s (1043–1267) | +68.6% | **2503.3 MB/s (2365–2601)** | 1596.0 MB/s (1567–1629) | +56.8% | 3.49 / 3.77 ms |
| `vless-plain` | **3966.3 MB/s (3754–4398)** | 2619.1 MB/s (2409–2758) | +51.4% | **4843.4 MB/s (4226–5064)** | 3557.1 MB/s (3412–3877) | +36.2% | 3.27 / 3.74 ms |
| `vless-tls-vision` | **1714.5 MB/s (1634–1799)** | 678.6 MB/s (616–813) | +152.6% | **2260.5 MB/s (2209–2373)** | 1125.8 MB/s (1106–1201) | +100.8% | 6.65 / 14.38 ms |
| `vless-reality-vision` | **1123.3 MB/s (1106–1199)** | 675.6 MB/s (658–753) | +66.3% | **1975.9 MB/s (1902–2098)** | 1023.0 MB/s (987–1113) | +93.1% | 8.29 / 26.35 ms |
| `trojan-tls` | **1914.8 MB/s (1856–2058)** | 743.2 MB/s (701–770) | +157.6% | **2579.3 MB/s (2497–2676)** | 1143.4 MB/s (1109–1231) | +125.6% | 6.73 / 15.56 ms |
| `hysteria2` | **539.8 MB/s (488–580)** | 388.1 MB/s (379–398) | +39.1% | **523.8 MB/s (509–536)** | 377.1 MB/s (369–399) | +38.9% | 2.95 / 4.01 ms |
| `snell-v6` | **1542.6 MB/s (1506–1546)** | 496.6 MB/s (457–510) | +210.6% | **2271.3 MB/s (2205–2319)** | 898.6 MB/s (842–948) | +152.8% | 3.98 / 6.18 ms |
| `vmess` | **1199.4 MB/s (997–1507)** | 645.3 MB/s (623–648) | +85.9% | **1943.8 MB/s (1937–2090)** | 1094.6 MB/s (1021–1178) | +77.6% | 3.36 / 5.93 ms |
| `anytls` | **1220.2 MB/s (901–1531)** | 729.0 MB/s (672–739) | +67.4% | **2107.5 MB/s (1745–2147)** | 1263.3 MB/s (1161–1476) | +66.8% | 3.75 / 8.52 ms |
| `tuic` | **428.0 MB/s (390–440)** | 382.2 MB/s (366–400) | +12.0% | **458.6 MB/s (450–466)** | 375.6 MB/s (359–399) | +22.1% | 3.34 / 4.22 ms |
| `naive` | **1234.3 MB/s (1026–1335)** | 442.6 MB/s (426–464) | +178.9% | **1261.3 MB/s (1206–1325)** | 545.5 MB/s (539–571) | +131.2% | 3.32 / 6.68 ms |
| `http` | **4125.7 MB/s (4073–4285)** | 3999.2 MB/s (3888–4188) | +3.2% | **4722.2 MB/s (4534–5031)** | 4556.0 MB/s (4460–4907) | +3.6% | 3.47 / 3.99 ms |
| `socks` | **4043.1 MB/s (3911–4175)** | 4153.7 MB/s (4057–4330) | -2.7% | **4905.2 MB/s (4738–4973)** | 4520.1 MB/s (4417–4762) | +8.5% | 3.60 / 4.33 ms |
| `shadowtls` | **1866.9 MB/s (1744–2045)** | 325.5 MB/s (311–333) | +473.5% | **2365.0 MB/s (2262–2647)** | 536.5 MB/s (508–553) | +340.8% | 3.48 / 34.99 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1904.5 MB/s (1756–2086) | 914.0 MB/s (835–928) | +108.4% | 2231.5 MB/s (2171–2538) | 1931.3 MB/s (1744–2063) | +15.5% |
| `ss-chacha20` | 1157.8 MB/s (960–1271) | 764.1 MB/s (757–773) | +51.5% | 1343.9 MB/s (1303–1418) | 1248.5 MB/s (1234–1288) | +7.6% |
| `ss-2022` | 2054.3 MB/s (1834–2255) | 1148.9 MB/s (1106–1294) | +78.8% | 2574.3 MB/s (2473–2752) | 2376.8 MB/s (2278–2395) | +8.3% |
| `ss-2022-multi` | 2000.6 MB/s (1728–2143) | N/A | N/A | 2503.3 MB/s (2365–2601) | N/A | N/A |
| `vless-plain` | 3966.3 MB/s (3754–4398) | 2741.1 MB/s (2585–3086) | +44.7% | 4843.4 MB/s (4226–5064) | 3921.9 MB/s (3839–4018) | +23.5% |
| `vless-tls-vision` | 1714.5 MB/s (1634–1799) | 1277.4 MB/s (1188–1314) | +34.2% | 2260.5 MB/s (2209–2373) | 2074.7 MB/s (1942–2131) | +9.0% |
| `vless-reality-vision` | 1123.3 MB/s (1106–1199) | N/A | N/A | 1975.9 MB/s (1902–2098) | N/A | N/A |
| `trojan-tls` | 1914.8 MB/s (1856–2058) | 1446.2 MB/s (1196–1501) | +32.4% | 2579.3 MB/s (2497–2676) | 2270.7 MB/s (2071–2360) | +13.6% |
| `hysteria2` | 539.8 MB/s (488–580) | 431.8 MB/s (393–437) | +25.0% | 523.8 MB/s (509–536) | 476.6 MB/s (472–483) | +9.9% |
| `snell-v6` | 1542.6 MB/s (1506–1546) | 1075.8 MB/s (909–1132) | +43.4% | 2271.3 MB/s (2205–2319) | 1821.7 MB/s (1816–1917) | +24.7% |
| `vmess` | 1199.4 MB/s (997–1507) | N/A | N/A | 1943.8 MB/s (1937–2090) | N/A | N/A |
| `anytls` | 1220.2 MB/s (901–1531) | N/A | N/A | 2107.5 MB/s (1745–2147) | N/A | N/A |
| `tuic` | 428.0 MB/s (390–440) | N/A | N/A | 458.6 MB/s (450–466) | N/A | N/A |
| `naive` | 1234.3 MB/s (1026–1335) | N/A | N/A | 1261.3 MB/s (1206–1325) | N/A | N/A |
| `http` | 4125.7 MB/s (4073–4285) | N/A | N/A | 4722.2 MB/s (4534–5031) | N/A | N/A |
| `socks` | 4043.1 MB/s (3911–4175) | N/A | N/A | 4905.2 MB/s (4738–4973) | N/A | N/A |
| `shadowtls` | 1866.9 MB/s (1744–2045) | N/A | N/A | 2365.0 MB/s (2262–2647) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1904.5 MB/s (1756–2086) | 1274.7 MB/s (1261–1284) | +49.4% | 2231.5 MB/s (2171–2538) | 2100.7 MB/s (2005–2162) | +6.2% | 3.13 / 3.51 ms |
| `ss-chacha20` | 1157.8 MB/s (960–1271) | 944.2 MB/s (753–969) | +22.6% | 1343.9 MB/s (1303–1418) | 1335.0 MB/s (1295–1341) | +0.7% | 4.09 / 3.05 ms |
| `ss-2022` | 2054.3 MB/s (1834–2255) | 1717.1 MB/s (1413–1775) | +19.6% | 2574.3 MB/s (2473–2752) | 2378.5 MB/s (2283–2522) | +8.2% | 3.56 / 3.83 ms |
| `ss-2022-multi` | 2000.6 MB/s (1728–2143) | 1584.3 MB/s (1462–1749) | +26.3% | 2503.3 MB/s (2365–2601) | 2433.6 MB/s (2298–2512) | +2.9% | 3.49 / 3.54 ms |
| `vless-plain` | 3966.3 MB/s (3754–4398) | 2107.4 MB/s (1841–2152) | +88.2% | 4843.4 MB/s (4226–5064) | 3212.3 MB/s (3158–3403) | +50.8% | 3.27 / 3.37 ms |
| `vless-tls-vision` | 1714.5 MB/s (1634–1799) | 1219.6 MB/s (1102–1247) | +40.6% | 2260.5 MB/s (2209–2373) | 1902.8 MB/s (1884–1988) | +18.8% | 6.65 / 9.08 ms |
| `vless-reality-vision` | 1123.3 MB/s (1106–1199) | N/A | N/A | 1975.9 MB/s (1902–2098) | N/A | N/A | 8.29 / N/A ms |
| `trojan-tls` | 1914.8 MB/s (1856–2058) | 1558.7 MB/s (1514–1605) | +22.8% | 2579.3 MB/s (2497–2676) | 2201.6 MB/s (2192–2284) | +17.2% | 6.73 / 4.34 ms |
| `hysteria2` | 539.8 MB/s (488–580) | 535.6 MB/s (454–553) | +0.8% | 523.8 MB/s (509–536) | 499.9 MB/s (493–516) | +4.8% | 2.95 / 3.08 ms |
| `snell-v6` | 1542.6 MB/s (1506–1546) | 1326.7 MB/s (1164–1384) | +16.3% | 2271.3 MB/s (2205–2319) | 1887.1 MB/s (1821–1955) | +20.4% | 3.98 / 3.95 ms |
| `vmess` | 1199.4 MB/s (997–1507) | N/A | N/A | 1943.8 MB/s (1937–2090) | N/A | N/A | 3.36 / N/A ms |
| `anytls` | 1220.2 MB/s (901–1531) | N/A | N/A | 2107.5 MB/s (1745–2147) | N/A | N/A | 3.75 / N/A ms |
| `tuic` | 428.0 MB/s (390–440) | N/A | N/A | 458.6 MB/s (450–466) | N/A | N/A | 3.34 / N/A ms |
| `naive` | 1234.3 MB/s (1026–1335) | N/A | N/A | 1261.3 MB/s (1206–1325) | N/A | N/A | 3.32 / N/A ms |
| `http` | 4125.7 MB/s (4073–4285) | N/A | N/A | 4722.2 MB/s (4534–5031) | N/A | N/A | 3.47 / N/A ms |
| `socks` | 4043.1 MB/s (3911–4175) | N/A | N/A | 4905.2 MB/s (4738–4973) | N/A | N/A | 3.60 / N/A ms |
| `shadowtls` | 1866.9 MB/s (1744–2045) | N/A | N/A | 2365.0 MB/s (2262–2647) | N/A | N/A | 3.48 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1904.5 MB/s (1756–2086) | 629.7 MB/s (624–738) | +202.5% | 2231.5 MB/s (2171–2538) | 1358.6 MB/s (1316–1399) | +64.3% | 3.13 / 4.82 ms |
| `ss-chacha20` | 1157.8 MB/s (960–1271) | 618.3 MB/s (566–670) | +87.3% | 1343.9 MB/s (1303–1418) | 1028.1 MB/s (982–1124) | +30.7% | 4.09 / 3.68 ms |
| `ss-2022` | 2054.3 MB/s (1834–2255) | 1158.7 MB/s (976–1220) | +77.3% | 2574.3 MB/s (2473–2752) | 1960.2 MB/s (1790–2047) | +31.3% | 3.56 / 3.84 ms |
| `ss-2022-multi` | 2000.6 MB/s (1728–2143) | 1254.0 MB/s (1151–1278) | +59.5% | 2503.3 MB/s (2365–2601) | 1947.9 MB/s (1822–2060) | +28.5% | 3.49 / 3.42 ms |
| `vless-plain` | 3966.3 MB/s (3754–4398) | 4036.8 MB/s (3854–4287) | -1.7% | 4843.4 MB/s (4226–5064) | 4599.8 MB/s (4539–4714) | +5.3% | 3.27 / 2.96 ms |
| `vless-tls-vision` | 1714.5 MB/s (1634–1799) | 741.0 MB/s (723–775) | +131.4% | 2260.5 MB/s (2209–2373) | 1393.9 MB/s (1307–1580) | +62.2% | 6.65 / 10.24 ms |
| `vless-reality-vision` | 1123.3 MB/s (1106–1199) | N/A | N/A | 1975.9 MB/s (1902–2098) | N/A | N/A | 8.29 / N/A ms |
| `trojan-tls` | 1914.8 MB/s (1856–2058) | 720.6 MB/s (713–814) | +165.7% | 2579.3 MB/s (2497–2676) | 1385.9 MB/s (1300–1551) | +86.1% | 6.73 / 7.70 ms |
| `hysteria2` | 539.8 MB/s (488–580) | 382.4 MB/s (364–418) | +41.1% | 523.8 MB/s (509–536) | 353.8 MB/s (311–372) | +48.0% | 2.95 / 3.78 ms |
| `snell-v6` | 1542.6 MB/s (1506–1546) | 671.1 MB/s (634–698) | +129.9% | 2271.3 MB/s (2205–2319) | 1262.3 MB/s (1150–1275) | +79.9% | 3.98 / 4.35 ms |
| `vmess` | 1199.4 MB/s (997–1507) | 641.6 MB/s (596–653) | +86.9% | 1943.8 MB/s (1937–2090) | 1176.4 MB/s (1042–1294) | +65.2% | 3.36 / 3.66 ms |
| `anytls` | 1220.2 MB/s (901–1531) | 1219.0 MB/s (1184–1229) | +0.1% | 2107.5 MB/s (1745–2147) | 1603.1 MB/s (1574–1657) | +31.5% | 3.75 / 6.45 ms |
| `tuic` | 428.0 MB/s (390–440) | 311.5 MB/s (306–315) | +37.4% | 458.6 MB/s (450–466) | 325.8 MB/s (324–338) | +40.8% | 3.34 / 3.53 ms |
| `naive` | 1234.3 MB/s (1026–1335) | N/A | N/A | 1261.3 MB/s (1206–1325) | N/A | N/A | 3.32 / N/A ms |
| `http` | 4125.7 MB/s (4073–4285) | 3986.0 MB/s (3911–4174) | +3.5% | 4722.2 MB/s (4534–5031) | 4468.0 MB/s (2415–4615) | +5.7% | 3.47 / 3.82 ms |
| `socks` | 4043.1 MB/s (3911–4175) | 785.1 MB/s (615–912) | +415.0% | 4905.2 MB/s (4738–4973) | 2446.2 MB/s (1456–4839) | +100.5% | 3.60 / 4.09 ms |
| `shadowtls` | 1866.9 MB/s (1744–2045) | 460.0 MB/s (435–464) | +305.8% | 2365.0 MB/s (2262–2647) | 758.4 MB/s (704–785) | +211.8% | 3.48 / 39.83 ms |
