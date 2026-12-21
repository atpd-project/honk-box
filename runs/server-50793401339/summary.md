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
| `ss-aes256` | **2360.6 MB/s (2294–2384)** | 1239.6 MB/s (1131–1267) | +90.4% | **2995.6 MB/s (2833–3347)** | 1812.4 MB/s (1718–1908) | +65.3% | 2.30 / 2.55 ms |
| `ss-chacha20` | **1212.0 MB/s (1003–1302)** | 900.7 MB/s (746–960) | +34.6% | **1552.5 MB/s (1474–1681)** | 1282.8 MB/s (1241–1331) | +21.0% | 2.06 / 3.96 ms |
| `ss-2022` | **2309.3 MB/s (1901–2323)** | 1642.7 MB/s (1527–2016) | +40.6% | **2686.2 MB/s (2671–2895)** | 2364.0 MB/s (2267–2567) | +13.6% | 2.38 / 3.63 ms |
| `ss-2022-multi` | **2226.6 MB/s (1863–2277)** | 1612.8 MB/s (1543–2148) | +38.1% | **2809.3 MB/s (2528–2854)** | 2511.8 MB/s (2270–2623) | +11.8% | 2.35 / 4.70 ms |
| `vless-plain` | **4867.8 MB/s (4682–5792)** | 3397.8 MB/s (2956–3865) | +43.3% | **6658.6 MB/s (5976–6938)** | 4260.0 MB/s (4127–4468) | +56.3% | 2.64 / 3.53 ms |
| `vless-tls-vision` | **2289.7 MB/s (2184–2496)** | 1369.3 MB/s (1180–1533) | +67.2% | **2949.5 MB/s (2744–3087)** | 1889.4 MB/s (1649–1911) | +56.1% | 7.50 / 7.98 ms |
| `vless-reality-vision` | **2293.8 MB/s (1836–2495)** | 1288.9 MB/s (1055–1400) | +78.0% | **2734.7 MB/s (2675–2844)** | 1710.9 MB/s (1566–1797) | +59.8% | 5.31 / 18.35 ms |
| `trojan-tls` | **2556.0 MB/s (2469–2604)** | 1311.0 MB/s (1260–1470) | +95.0% | **3156.7 MB/s (3062–3180)** | 1942.9 MB/s (1916–2120) | +62.5% | 3.92 / 10.67 ms |
| `hysteria2` | **870.3 MB/s (644–954)** | 527.5 MB/s (513–551) | +65.0% | **921.8 MB/s (912–934)** | 502.7 MB/s (491–516) | +83.4% | 2.11 / 3.13 ms |
| `snell-v6` | **2108.5 MB/s (1974–2379)** | 1065.7 MB/s (951–1095) | +97.9% | **2783.5 MB/s (2667–2862)** | 1664.0 MB/s (1546–1730) | +67.3% | 2.49 / 3.34 ms |
| `vmess` | **1768.0 MB/s (1550–1991)** | 1274.0 MB/s (1185–1396) | +38.8% | **2485.8 MB/s (2439–2552)** | 1894.8 MB/s (1880–1964) | +31.2% | 2.67 / 3.63 ms |
| `anytls` | **1452.8 MB/s (1051–2168)** | 1288.4 MB/s (1252–1525) | +12.8% | **2359.8 MB/s (1852–2439)** | 2141.3 MB/s (2018–2294) | +10.2% | 2.33 / 6.36 ms |
| `tuic` | **695.4 MB/s (631–721)** | 543.6 MB/s (530–566) | +27.9% | **709.8 MB/s (678–728)** | 489.1 MB/s (483–519) | +45.1% | 2.29 / 3.35 ms |
| `naive` | **1779.1 MB/s (1322–1802)** | 875.3 MB/s (822–923) | +103.3% | **1806.5 MB/s (1777–1879)** | 961.9 MB/s (908–1077) | +87.8% | 2.63 / 3.51 ms |
| `http` | **4764.5 MB/s (4498–5654)** | 4930.4 MB/s (4398–5121) | -3.4% | **6107.8 MB/s (5920–6640)** | 5976.2 MB/s (5863–6480) | +2.2% | 2.53 / 3.53 ms |
| `socks` | **4801.7 MB/s (4411–4952)** | 4883.6 MB/s (4112–5097) | -1.7% | **6353.0 MB/s (5908–6730)** | 6419.0 MB/s (6068–6623) | -1.0% | 2.52 / 2.95 ms |
| `shadowtls` | **2551.3 MB/s (2199–2651)** | 608.0 MB/s (581–622) | +319.6% | **3298.7 MB/s (3095–3417)** | 828.1 MB/s (792–870) | +298.3% | 2.15 / 21.03 ms |
| `shadowtls-ss2022` | **1860.1 MB/s (1623–2103)** | 747.3 MB/s (584–750) | +148.9% | **2755.1 MB/s (2645–2894)** | 960.9 MB/s (932–1067) | +186.7% | 2.31 / 24.25 ms |
| `shadowtls-snell-v6` | **2215.2 MB/s (1940–2270)** | 591.5 MB/s (514–626) | +274.5% | **2833.3 MB/s (2644–2844)** | 904.1 MB/s (846–948) | +213.4% | 3.08 / 23.93 ms |
| `shadowtls-vless-plain` | **4603.9 MB/s (4346–5327)** | 901.4 MB/s (871–934) | +410.7% | **6195.3 MB/s (5003–6524)** | 1248.8 MB/s (1091–1303) | +396.1% | 1.94 / 22.63 ms |
| `shadowtls-vmess` | **1780.6 MB/s (1512–1956)** | 642.1 MB/s (623–649) | +177.3% | **2583.7 MB/s (2451–2627)** | 872.4 MB/s (807–891) | +196.1% | 2.61 / 23.20 ms |
| `shadowtls-trojan` | **2472.1 MB/s (2289–2570)** | 680.3 MB/s (572–711) | +263.4% | **3196.2 MB/s (2854–3263)** | 965.1 MB/s (885–1024) | +231.2% | 4.02 / 21.92 ms |
| `trusttunnel-h2` | **1708.8 MB/s (1548–1803)** | - | - | **2308.6 MB/s (2212–2456)** | - | - | 2.35 / - ms |
| `trusttunnel-h3` | **761.6 MB/s (641–786)** | - | - | **1138.9 MB/s (1115–1157)** | - | - | 2.63 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2360.6 MB/s (2294–2384) | 1439.8 MB/s (1329–1486) | +64.0% | 2995.6 MB/s (2833–3347) | 2579.7 MB/s (2462–2726) | +16.1% |
| `ss-chacha20` | 1212.0 MB/s (1003–1302) | 928.0 MB/s (920–935) | +30.6% | 1552.5 MB/s (1474–1681) | 1534.0 MB/s (1473–1574) | +1.2% |
| `ss-2022` | 2309.3 MB/s (1901–2323) | 1978.5 MB/s (1761–2011) | +16.7% | 2686.2 MB/s (2671–2895) | 2746.3 MB/s (2569–2834) | -2.2% |
| `ss-2022-multi` | 2226.6 MB/s (1863–2277) | N/A | N/A | 2809.3 MB/s (2528–2854) | N/A | N/A |
| `vless-plain` | 4867.8 MB/s (4682–5792) | 3959.4 MB/s (3660–4529) | +22.9% | 6658.6 MB/s (5976–6938) | 5882.2 MB/s (5476–6452) | +13.2% |
| `vless-tls-vision` | 2289.7 MB/s (2184–2496) | 1909.4 MB/s (1626–1996) | +19.9% | 2949.5 MB/s (2744–3087) | 2623.0 MB/s (2530–2724) | +12.4% |
| `vless-reality-vision` | 2293.8 MB/s (1836–2495) | 1387.4 MB/s (1344–1640) | +65.3% | 2734.7 MB/s (2675–2844) | 2272.3 MB/s (2153–2372) | +20.4% |
| `trojan-tls` | 2556.0 MB/s (2469–2604) | 1967.8 MB/s (1732–2118) | +29.9% | 3156.7 MB/s (3062–3180) | 2838.0 MB/s (2644–2951) | +11.2% |
| `hysteria2` | 870.3 MB/s (644–954) | 635.3 MB/s (619–655) | +37.0% | 921.8 MB/s (912–934) | 702.6 MB/s (694–706) | +31.2% |
| `snell-v6` | 2108.5 MB/s (1974–2379) | 1285.3 MB/s (1249–1341) | +64.1% | 2783.5 MB/s (2667–2862) | 2313.6 MB/s (2168–2417) | +20.3% |
| `vmess` | 1768.0 MB/s (1550–1991) | N/A | N/A | 2485.8 MB/s (2439–2552) | N/A | N/A |
| `anytls` | 1452.8 MB/s (1051–2168) | N/A | N/A | 2359.8 MB/s (1852–2439) | N/A | N/A |
| `tuic` | 695.4 MB/s (631–721) | N/A | N/A | 709.8 MB/s (678–728) | N/A | N/A |
| `naive` | 1779.1 MB/s (1322–1802) | N/A | N/A | 1806.5 MB/s (1777–1879) | N/A | N/A |
| `http` | 4764.5 MB/s (4498–5654) | N/A | N/A | 6107.8 MB/s (5920–6640) | N/A | N/A |
| `socks` | 4801.7 MB/s (4411–4952) | N/A | N/A | 6353.0 MB/s (5908–6730) | N/A | N/A |
| `shadowtls` | 2551.3 MB/s (2199–2651) | N/A | N/A | 3298.7 MB/s (3095–3417) | N/A | N/A |
| `shadowtls-ss2022` | 1860.1 MB/s (1623–2103) | N/A | N/A | 2755.1 MB/s (2645–2894) | N/A | N/A |
| `shadowtls-snell-v6` | 2215.2 MB/s (1940–2270) | N/A | N/A | 2833.3 MB/s (2644–2844) | N/A | N/A |
| `shadowtls-vless-plain` | 4603.9 MB/s (4346–5327) | N/A | N/A | 6195.3 MB/s (5003–6524) | N/A | N/A |
| `shadowtls-vmess` | 1780.6 MB/s (1512–1956) | N/A | N/A | 2583.7 MB/s (2451–2627) | N/A | N/A |
| `shadowtls-trojan` | 2472.1 MB/s (2289–2570) | N/A | N/A | 3196.2 MB/s (2854–3263) | N/A | N/A |
| `trusttunnel-h2` | 1708.8 MB/s (1548–1803) | N/A | N/A | 2308.6 MB/s (2212–2456) | N/A | N/A |
| `trusttunnel-h3` | 761.6 MB/s (641–786) | N/A | N/A | 1138.9 MB/s (1115–1157) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1708.8 MB/s (1548–1803) | 779.9 MB/s (776–835) | +119.1% | 2308.6 MB/s (2212–2456) | 999.5 MB/s (982–1045) | +131.0% | 2.35 / 2.68 ms | 0.500 / 1.938 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2360.6 MB/s (2294–2384) | 1940.9 MB/s (1727–2059) | +21.6% | 2995.6 MB/s (2833–3347) | 2808.2 MB/s (2745–2856) | +6.7% | 2.30 / 2.62 ms |
| `ss-chacha20` | 1212.0 MB/s (1003–1302) | 1148.9 MB/s (879–1246) | +5.5% | 1552.5 MB/s (1474–1681) | 1492.0 MB/s (1394–1562) | +4.1% | 2.06 / 2.46 ms |
| `ss-2022` | 2309.3 MB/s (1901–2323) | 2603.3 MB/s (2220–2913) | -11.3% | 2686.2 MB/s (2671–2895) | 3136.1 MB/s (2839–3317) | -14.3% | 2.38 / 2.40 ms |
| `ss-2022-multi` | 2226.6 MB/s (1863–2277) | 2213.7 MB/s (2084–2709) | +0.6% | 2809.3 MB/s (2528–2854) | 3218.2 MB/s (2983–3253) | -12.7% | 2.35 / 2.36 ms |
| `vless-plain` | 4867.8 MB/s (4682–5792) | 2562.9 MB/s (2120–3320) | +89.9% | 6658.6 MB/s (5976–6938) | 4537.1 MB/s (4323–4700) | +46.8% | 2.64 / 2.70 ms |
| `vless-tls-vision` | 2289.7 MB/s (2184–2496) | 1737.2 MB/s (1569–2014) | +31.8% | 2949.5 MB/s (2744–3087) | 2666.9 MB/s (2510–2841) | +10.6% | 7.50 / 7.42 ms |
| `vless-reality-vision` | 2293.8 MB/s (1836–2495) | N/A | N/A | 2734.7 MB/s (2675–2844) | N/A | N/A | 5.31 / N/A ms |
| `trojan-tls` | 2556.0 MB/s (2469–2604) | 2093.3 MB/s (2043–2149) | +22.1% | 3156.7 MB/s (3062–3180) | 2881.6 MB/s (2746–2950) | +9.5% | 3.92 / 4.01 ms |
| `hysteria2` | 870.3 MB/s (644–954) | 819.3 MB/s (780–918) | +6.2% | 921.8 MB/s (912–934) | 863.7 MB/s (837–878) | +6.7% | 2.11 / 2.58 ms |
| `snell-v6` | 2108.5 MB/s (1974–2379) | 1748.6 MB/s (1434–2040) | +20.6% | 2783.5 MB/s (2667–2862) | 2521.9 MB/s (2378–2654) | +10.4% | 2.49 / 2.37 ms |
| `vmess` | 1768.0 MB/s (1550–1991) | N/A | N/A | 2485.8 MB/s (2439–2552) | N/A | N/A | 2.67 / N/A ms |
| `anytls` | 1452.8 MB/s (1051–2168) | N/A | N/A | 2359.8 MB/s (1852–2439) | N/A | N/A | 2.33 / N/A ms |
| `tuic` | 695.4 MB/s (631–721) | N/A | N/A | 709.8 MB/s (678–728) | N/A | N/A | 2.29 / N/A ms |
| `naive` | 1779.1 MB/s (1322–1802) | N/A | N/A | 1806.5 MB/s (1777–1879) | N/A | N/A | 2.63 / N/A ms |
| `http` | 4764.5 MB/s (4498–5654) | N/A | N/A | 6107.8 MB/s (5920–6640) | N/A | N/A | 2.53 / N/A ms |
| `socks` | 4801.7 MB/s (4411–4952) | N/A | N/A | 6353.0 MB/s (5908–6730) | N/A | N/A | 2.52 / N/A ms |
| `shadowtls` | 2551.3 MB/s (2199–2651) | N/A | N/A | 3298.7 MB/s (3095–3417) | N/A | N/A | 2.15 / N/A ms |
| `shadowtls-ss2022` | 1860.1 MB/s (1623–2103) | N/A | N/A | 2755.1 MB/s (2645–2894) | N/A | N/A | 2.31 / N/A ms |
| `shadowtls-snell-v6` | 2215.2 MB/s (1940–2270) | N/A | N/A | 2833.3 MB/s (2644–2844) | N/A | N/A | 3.08 / N/A ms |
| `shadowtls-vless-plain` | 4603.9 MB/s (4346–5327) | N/A | N/A | 6195.3 MB/s (5003–6524) | N/A | N/A | 1.94 / N/A ms |
| `shadowtls-vmess` | 1780.6 MB/s (1512–1956) | N/A | N/A | 2583.7 MB/s (2451–2627) | N/A | N/A | 2.61 / N/A ms |
| `shadowtls-trojan` | 2472.1 MB/s (2289–2570) | N/A | N/A | 3196.2 MB/s (2854–3263) | N/A | N/A | 4.02 / N/A ms |
| `trusttunnel-h2` | 1708.8 MB/s (1548–1803) | N/A | N/A | 2308.6 MB/s (2212–2456) | N/A | N/A | 2.35 / N/A ms |
| `trusttunnel-h3` | 761.6 MB/s (641–786) | N/A | N/A | 1138.9 MB/s (1115–1157) | N/A | N/A | 2.63 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2360.6 MB/s (2294–2384) | 1439.0 MB/s (1249–1462) | +64.0% | 2995.6 MB/s (2833–3347) | 2305.5 MB/s (2168–2482) | +29.9% | 2.30 / 3.19 ms |
| `ss-chacha20` | 1212.0 MB/s (1003–1302) | 930.8 MB/s (828–1021) | +30.2% | 1552.5 MB/s (1474–1681) | 1407.8 MB/s (1378–1526) | +10.3% | 2.06 / 3.44 ms |
| `ss-2022` | 2309.3 MB/s (1901–2323) | 1598.0 MB/s (1589–1741) | +44.5% | 2686.2 MB/s (2671–2895) | 2835.2 MB/s (2782–2968) | -5.3% | 2.38 / 2.48 ms |
| `ss-2022-multi` | 2226.6 MB/s (1863–2277) | 1964.4 MB/s (1779–2036) | +13.3% | 2809.3 MB/s (2528–2854) | 2885.7 MB/s (2706–3057) | -2.6% | 2.35 / 3.08 ms |
| `vless-plain` | 4867.8 MB/s (4682–5792) | 4515.0 MB/s (3867–4659) | +7.8% | 6658.6 MB/s (5976–6938) | 6098.1 MB/s (5649–6376) | +9.2% | 2.64 / 2.79 ms |
| `vless-tls-vision` | 2289.7 MB/s (2184–2496) | 1354.3 MB/s (1251–1447) | +69.1% | 2949.5 MB/s (2744–3087) | 2097.8 MB/s (2037–2291) | +40.6% | 7.50 / 10.32 ms |
| `vless-reality-vision` | 2293.8 MB/s (1836–2495) | N/A | N/A | 2734.7 MB/s (2675–2844) | N/A | N/A | 5.31 / N/A ms |
| `trojan-tls` | 2556.0 MB/s (2469–2604) | 1354.4 MB/s (1332–1452) | +88.7% | 3156.7 MB/s (3062–3180) | 2209.7 MB/s (2004–2272) | +42.9% | 3.92 / 9.17 ms |
| `hysteria2` | 870.3 MB/s (644–954) | 616.1 MB/s (558–626) | +41.3% | 921.8 MB/s (912–934) | 541.9 MB/s (518–563) | +70.1% | 2.11 / 3.22 ms |
| `snell-v6` | 2108.5 MB/s (1974–2379) | 1199.1 MB/s (1180–1304) | +75.8% | 2783.5 MB/s (2667–2862) | 1961.6 MB/s (1829–2086) | +41.9% | 2.49 / 2.71 ms |
| `vmess` | 1768.0 MB/s (1550–1991) | 1248.9 MB/s (1176–1338) | +41.6% | 2485.8 MB/s (2439–2552) | 2123.2 MB/s (1952–2210) | +17.1% | 2.67 / 2.82 ms |
| `anytls` | 1452.8 MB/s (1051–2168) | 1592.5 MB/s (1411–1769) | -8.8% | 2359.8 MB/s (1852–2439) | 2193.3 MB/s (2123–2313) | +7.6% | 2.33 / 4.98 ms |
| `tuic` | 695.4 MB/s (631–721) | 495.7 MB/s (464–509) | +40.3% | 709.8 MB/s (678–728) | 488.5 MB/s (482–498) | +45.3% | 2.29 / 2.62 ms |
| `naive` | 1779.1 MB/s (1322–1802) | N/A | N/A | 1806.5 MB/s (1777–1879) | N/A | N/A | 2.63 / N/A ms |
| `http` | 4764.5 MB/s (4498–5654) | 4988.5 MB/s (4578–5544) | -4.5% | 6107.8 MB/s (5920–6640) | 6572.1 MB/s (5861–7152) | -7.1% | 2.53 / 2.44 ms |
| `socks` | 4801.7 MB/s (4411–4952) | 4886.7 MB/s (3831–5254) | -1.7% | 6353.0 MB/s (5908–6730) | 5958.4 MB/s (4633–6512) | +6.6% | 2.52 / 3.07 ms |
| `shadowtls` | 2551.3 MB/s (2199–2651) | 725.8 MB/s (681–768) | +251.5% | 3298.7 MB/s (3095–3417) | 996.2 MB/s (986–1028) | +231.1% | 2.15 / 19.04 ms |
| `shadowtls-ss2022` | 1860.1 MB/s (1623–2103) | 791.7 MB/s (772–855) | +135.0% | 2755.1 MB/s (2645–2894) | 1072.5 MB/s (1053–1115) | +156.9% | 2.31 / 20.95 ms |
| `shadowtls-snell-v6` | 2215.2 MB/s (1940–2270) | 684.4 MB/s (667–685) | +223.7% | 2833.3 MB/s (2644–2844) | 923.9 MB/s (893–951) | +206.7% | 3.08 / 20.96 ms |
| `shadowtls-vless-plain` | 4603.9 MB/s (4346–5327) | 811.5 MB/s (774–870) | +467.3% | 6195.3 MB/s (5003–6524) | 1113.3 MB/s (1068–1177) | +456.5% | 1.94 / 21.21 ms |
| `shadowtls-vmess` | 1780.6 MB/s (1512–1956) | 683.5 MB/s (649–713) | +160.5% | 2583.7 MB/s (2451–2627) | 985.4 MB/s (942–1001) | +162.2% | 2.61 / 20.01 ms |
| `shadowtls-trojan` | 2472.1 MB/s (2289–2570) | 689.9 MB/s (667–739) | +258.3% | 3196.2 MB/s (2854–3263) | 955.6 MB/s (913–978) | +234.5% | 4.02 / 23.30 ms |
| `trusttunnel-h2` | 1708.8 MB/s (1548–1803) | N/A | N/A | 2308.6 MB/s (2212–2456) | N/A | N/A | 2.35 / N/A ms |
| `trusttunnel-h3` | 761.6 MB/s (641–786) | N/A | N/A | 1138.9 MB/s (1115–1157) | N/A | N/A | 2.63 / N/A ms |
