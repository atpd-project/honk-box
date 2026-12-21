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
| `ss-aes256` | **2183.0 MB/s (1916–2202)** | 601.2 MB/s (565–659) | +263.1% | **2632.5 MB/s (2415–2745)** | 1076.8 MB/s (1041–1129) | +144.5% | 3.16 / 4.58 ms |
| `ss-chacha20` | **1216.8 MB/s (972–1294)** | 543.6 MB/s (533–555) | +123.9% | **1424.6 MB/s (1369–1640)** | 936.9 MB/s (887–981) | +52.1% | 3.46 / 4.65 ms |
| `ss-2022` | **2298.7 MB/s (1884–2324)** | 1184.9 MB/s (1129–1253) | +94.0% | **2728.9 MB/s (2509–2850)** | 1728.5 MB/s (1645–1821) | +57.9% | 3.09 / 4.52 ms |
| `ss-2022-multi` | **2142.1 MB/s (1873–2263)** | 1077.7 MB/s (1019–1353) | +98.8% | **2855.2 MB/s (2762–2923)** | 1742.8 MB/s (1701–1831) | +63.8% | 3.52 / 3.58 ms |
| `vless-plain` | **4339.2 MB/s (4150–4470)** | 2798.8 MB/s (2673–2877) | +55.0% | **5323.8 MB/s (4670–5439)** | 3725.7 MB/s (3457–4028) | +42.9% | 3.37 / 4.78 ms |
| `vless-tls-vision` | **1757.8 MB/s (1726–1856)** | 725.4 MB/s (691–771) | +142.3% | **2457.0 MB/s (2418–2517)** | 1236.8 MB/s (1102–1297) | +98.7% | 9.08 / 15.10 ms |
| `vless-reality-vision` | **1798.1 MB/s (1762–1854)** | 699.6 MB/s (682–766) | +157.0% | **2472.1 MB/s (2242–2558)** | 1139.8 MB/s (1045–1178) | +116.9% | 5.39 / 27.40 ms |
| `trojan-tls` | **2044.3 MB/s (1907–2156)** | 797.0 MB/s (716–850) | +156.5% | **2801.8 MB/s (2528–2898)** | 1202.1 MB/s (1037–1342) | +133.1% | 5.82 / 13.88 ms |
| `hysteria2` | **571.1 MB/s (450–597)** | 405.2 MB/s (397–420) | +41.0% | **538.3 MB/s (530–548)** | 400.3 MB/s (383–407) | +34.5% | 3.17 / 5.14 ms |
| `snell-v6` | **1770.0 MB/s (1548–1780)** | 517.3 MB/s (480–551) | +242.2% | **2473.1 MB/s (2349–2544)** | 920.7 MB/s (866–983) | +168.6% | 3.01 / 4.45 ms |
| `vmess` | **1287.6 MB/s (1215–1526)** | 615.2 MB/s (612–642) | +109.3% | **2104.8 MB/s (1882–2108)** | 1104.7 MB/s (761–1200) | +90.5% | 2.81 / 7.79 ms |
| `anytls` | **1447.5 MB/s (964–1597)** | 926.5 MB/s (830–1020) | +56.2% | **2156.9 MB/s (1783–2361)** | 1349.4 MB/s (1239–1374) | +59.8% | 3.84 / 3.79 ms |
| `tuic` | **441.3 MB/s (404–463)** | 420.5 MB/s (402–431) | +4.9% | **499.7 MB/s (471–504)** | 379.1 MB/s (368–387) | +31.8% | 3.43 / 3.44 ms |
| `naive` | **1305.6 MB/s (1254–1350)** | 454.2 MB/s (441–463) | +187.5% | **1431.9 MB/s (1355–1487)** | 570.4 MB/s (563–581) | +151.0% | 3.12 / 5.25 ms |
| `http` | **4441.1 MB/s (4152–4554)** | 4391.1 MB/s (4109–4515) | +1.1% | **5123.5 MB/s (4968–5449)** | 4864.5 MB/s (4735–5035) | +5.3% | 3.63 / 4.79 ms |
| `socks` | **4519.7 MB/s (4070–4753)** | 4276.1 MB/s (4235–4349) | +5.7% | **5133.2 MB/s (4912–5228)** | 4818.2 MB/s (4754–4982) | +6.5% | 3.34 / 4.34 ms |
| `shadowtls` | **1843.1 MB/s (1813–2211)** | 341.4 MB/s (317–366) | +439.8% | **2712.5 MB/s (2556–2900)** | 562.4 MB/s (558–586) | +382.3% | 3.33 / 25.90 ms |
| `shadowtls-ss2022` | **2196.1 MB/s (1871–2261)** | 473.8 MB/s (464–485) | +363.5% | **2764.1 MB/s (2630–2791)** | 795.0 MB/s (772–828) | +247.7% | 3.21 / 24.53 ms |
| `shadowtls-snell-v6` | **1564.9 MB/s (1557–1748)** | 369.6 MB/s (365–394) | +323.4% | **2453.9 MB/s (2363–2479)** | 680.5 MB/s (663–719) | +260.6% | 3.87 / 25.53 ms |
| `shadowtls-vless-plain` | **4378.3 MB/s (4323–4520)** | 564.6 MB/s (549–598) | +675.4% | **5255.9 MB/s (5140–5361)** | 1012.8 MB/s (950–1072) | +418.9% | 3.39 / 24.69 ms |
| `shadowtls-vmess` | **1353.5 MB/s (1225–1381)** | 346.0 MB/s (334–353) | +291.2% | **2098.5 MB/s (2055–2123)** | 610.4 MB/s (557–617) | +243.8% | 3.56 / 26.40 ms |
| `shadowtls-trojan` | **2084.0 MB/s (1826–2112)** | 419.2 MB/s (407–430) | +397.1% | **2722.4 MB/s (2637–2798)** | 703.6 MB/s (667–735) | +286.9% | 5.47 / 34.22 ms |
| `trusttunnel-h2` | **1077.1 MB/s (1000–1100)** | - | - | **1839.3 MB/s (1713–1891)** | - | - | 3.23 / - ms |
| `trusttunnel-h3` | **469.4 MB/s (432–507)** | - | - | **858.1 MB/s (843–879)** | - | - | 3.30 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2183.0 MB/s (1916–2202) | 958.7 MB/s (785–1007) | +127.7% | 2632.5 MB/s (2415–2745) | 2046.7 MB/s (1879–2124) | +28.6% |
| `ss-chacha20` | 1216.8 MB/s (972–1294) | 729.7 MB/s (675–812) | +66.8% | 1424.6 MB/s (1369–1640) | 1399.2 MB/s (1391–1471) | +1.8% |
| `ss-2022` | 2298.7 MB/s (1884–2324) | 1295.4 MB/s (1259–1389) | +77.5% | 2728.9 MB/s (2509–2850) | 2494.7 MB/s (2344–2578) | +9.4% |
| `ss-2022-multi` | 2142.1 MB/s (1873–2263) | N/A | N/A | 2855.2 MB/s (2762–2923) | N/A | N/A |
| `vless-plain` | 4339.2 MB/s (4150–4470) | 2823.1 MB/s (2545–3094) | +53.7% | 5323.8 MB/s (4670–5439) | 4366.6 MB/s (4278–4694) | +21.9% |
| `vless-tls-vision` | 1757.8 MB/s (1726–1856) | 1301.6 MB/s (1269–1349) | +35.0% | 2457.0 MB/s (2418–2517) | 2170.2 MB/s (2061–2323) | +13.2% |
| `vless-reality-vision` | 1798.1 MB/s (1762–1854) | 1153.9 MB/s (1127–1194) | +55.8% | 2472.1 MB/s (2242–2558) | 1910.6 MB/s (1908–2019) | +29.4% |
| `trojan-tls` | 2044.3 MB/s (1907–2156) | 1470.2 MB/s (1253–1564) | +39.0% | 2801.8 MB/s (2528–2898) | 2370.9 MB/s (2328–2458) | +18.2% |
| `hysteria2` | 571.1 MB/s (450–597) | 429.7 MB/s (407–438) | +32.9% | 538.3 MB/s (530–548) | 500.6 MB/s (477–506) | +7.5% |
| `snell-v6` | 1770.0 MB/s (1548–1780) | 1215.5 MB/s (1011–1280) | +45.6% | 2473.1 MB/s (2349–2544) | 1897.7 MB/s (1851–2045) | +30.3% |
| `vmess` | 1287.6 MB/s (1215–1526) | N/A | N/A | 2104.8 MB/s (1882–2108) | N/A | N/A |
| `anytls` | 1447.5 MB/s (964–1597) | N/A | N/A | 2156.9 MB/s (1783–2361) | N/A | N/A |
| `tuic` | 441.3 MB/s (404–463) | N/A | N/A | 499.7 MB/s (471–504) | N/A | N/A |
| `naive` | 1305.6 MB/s (1254–1350) | N/A | N/A | 1431.9 MB/s (1355–1487) | N/A | N/A |
| `http` | 4441.1 MB/s (4152–4554) | N/A | N/A | 5123.5 MB/s (4968–5449) | N/A | N/A |
| `socks` | 4519.7 MB/s (4070–4753) | N/A | N/A | 5133.2 MB/s (4912–5228) | N/A | N/A |
| `shadowtls` | 1843.1 MB/s (1813–2211) | N/A | N/A | 2712.5 MB/s (2556–2900) | N/A | N/A |
| `shadowtls-ss2022` | 2196.1 MB/s (1871–2261) | N/A | N/A | 2764.1 MB/s (2630–2791) | N/A | N/A |
| `shadowtls-snell-v6` | 1564.9 MB/s (1557–1748) | N/A | N/A | 2453.9 MB/s (2363–2479) | N/A | N/A |
| `shadowtls-vless-plain` | 4378.3 MB/s (4323–4520) | N/A | N/A | 5255.9 MB/s (5140–5361) | N/A | N/A |
| `shadowtls-vmess` | 1353.5 MB/s (1225–1381) | N/A | N/A | 2098.5 MB/s (2055–2123) | N/A | N/A |
| `shadowtls-trojan` | 2084.0 MB/s (1826–2112) | N/A | N/A | 2722.4 MB/s (2637–2798) | N/A | N/A |
| `trusttunnel-h2` | 1077.1 MB/s (1000–1100) | N/A | N/A | 1839.3 MB/s (1713–1891) | N/A | N/A |
| `trusttunnel-h3` | 469.4 MB/s (432–507) | N/A | N/A | 858.1 MB/s (843–879) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1077.1 MB/s (1000–1100) | 490.3 MB/s (451–501) | +119.7% | 1839.3 MB/s (1713–1891) | 614.4 MB/s (597–619) | +199.4% | 3.23 / 3.65 ms | 0.625 / 3.219 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2183.0 MB/s (1916–2202) | 1333.3 MB/s (1262–1374) | +63.7% | 2632.5 MB/s (2415–2745) | 2185.4 MB/s (2125–2298) | +20.5% | 3.16 / 3.24 ms |
| `ss-chacha20` | 1216.8 MB/s (972–1294) | 803.9 MB/s (760–877) | +51.4% | 1424.6 MB/s (1369–1640) | 1378.2 MB/s (1322–1497) | +3.4% | 3.46 / 2.83 ms |
| `ss-2022` | 2298.7 MB/s (1884–2324) | 1923.7 MB/s (1662–1990) | +19.5% | 2728.9 MB/s (2509–2850) | 2610.8 MB/s (2358–2761) | +4.5% | 3.09 / 3.28 ms |
| `ss-2022-multi` | 2142.1 MB/s (1873–2263) | 1647.9 MB/s (1482–1754) | +30.0% | 2855.2 MB/s (2762–2923) | 2647.6 MB/s (2559–2686) | +7.8% | 3.52 / 3.43 ms |
| `vless-plain` | 4339.2 MB/s (4150–4470) | 2166.8 MB/s (1899–2222) | +100.3% | 5323.8 MB/s (4670–5439) | 3075.1 MB/s (3017–3150) | +73.1% | 3.37 / 4.06 ms |
| `vless-tls-vision` | 1757.8 MB/s (1726–1856) | 1187.0 MB/s (1112–1322) | +48.1% | 2457.0 MB/s (2418–2517) | 2118.9 MB/s (2013–2170) | +16.0% | 9.08 / 6.71 ms |
| `vless-reality-vision` | 1798.1 MB/s (1762–1854) | N/A | N/A | 2472.1 MB/s (2242–2558) | N/A | N/A | 5.39 / N/A ms |
| `trojan-tls` | 2044.3 MB/s (1907–2156) | 1606.0 MB/s (1543–1723) | +27.3% | 2801.8 MB/s (2528–2898) | 2491.9 MB/s (2322–2525) | +12.4% | 5.82 / 5.47 ms |
| `hysteria2` | 571.1 MB/s (450–597) | 521.7 MB/s (520–572) | +9.5% | 538.3 MB/s (530–548) | 522.2 MB/s (518–538) | +3.1% | 3.17 / 3.31 ms |
| `snell-v6` | 1770.0 MB/s (1548–1780) | 1391.2 MB/s (1198–1429) | +27.2% | 2473.1 MB/s (2349–2544) | 2016.7 MB/s (1981–2088) | +22.6% | 3.01 / 4.46 ms |
| `vmess` | 1287.6 MB/s (1215–1526) | N/A | N/A | 2104.8 MB/s (1882–2108) | N/A | N/A | 2.81 / N/A ms |
| `anytls` | 1447.5 MB/s (964–1597) | N/A | N/A | 2156.9 MB/s (1783–2361) | N/A | N/A | 3.84 / N/A ms |
| `tuic` | 441.3 MB/s (404–463) | N/A | N/A | 499.7 MB/s (471–504) | N/A | N/A | 3.43 / N/A ms |
| `naive` | 1305.6 MB/s (1254–1350) | N/A | N/A | 1431.9 MB/s (1355–1487) | N/A | N/A | 3.12 / N/A ms |
| `http` | 4441.1 MB/s (4152–4554) | N/A | N/A | 5123.5 MB/s (4968–5449) | N/A | N/A | 3.63 / N/A ms |
| `socks` | 4519.7 MB/s (4070–4753) | N/A | N/A | 5133.2 MB/s (4912–5228) | N/A | N/A | 3.34 / N/A ms |
| `shadowtls` | 1843.1 MB/s (1813–2211) | N/A | N/A | 2712.5 MB/s (2556–2900) | N/A | N/A | 3.33 / N/A ms |
| `shadowtls-ss2022` | 2196.1 MB/s (1871–2261) | N/A | N/A | 2764.1 MB/s (2630–2791) | N/A | N/A | 3.21 / N/A ms |
| `shadowtls-snell-v6` | 1564.9 MB/s (1557–1748) | N/A | N/A | 2453.9 MB/s (2363–2479) | N/A | N/A | 3.87 / N/A ms |
| `shadowtls-vless-plain` | 4378.3 MB/s (4323–4520) | N/A | N/A | 5255.9 MB/s (5140–5361) | N/A | N/A | 3.39 / N/A ms |
| `shadowtls-vmess` | 1353.5 MB/s (1225–1381) | N/A | N/A | 2098.5 MB/s (2055–2123) | N/A | N/A | 3.56 / N/A ms |
| `shadowtls-trojan` | 2084.0 MB/s (1826–2112) | N/A | N/A | 2722.4 MB/s (2637–2798) | N/A | N/A | 5.47 / N/A ms |
| `trusttunnel-h2` | 1077.1 MB/s (1000–1100) | N/A | N/A | 1839.3 MB/s (1713–1891) | N/A | N/A | 3.23 / N/A ms |
| `trusttunnel-h3` | 469.4 MB/s (432–507) | N/A | N/A | 858.1 MB/s (843–879) | N/A | N/A | 3.30 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2183.0 MB/s (1916–2202) | 670.1 MB/s (661–762) | +225.8% | 2632.5 MB/s (2415–2745) | 1464.7 MB/s (1256–1574) | +79.7% | 3.16 / 3.60 ms |
| `ss-chacha20` | 1216.8 MB/s (972–1294) | 638.5 MB/s (578–673) | +90.6% | 1424.6 MB/s (1369–1640) | 1107.6 MB/s (1032–1209) | +28.6% | 3.46 / 3.96 ms |
| `ss-2022` | 2298.7 MB/s (1884–2324) | 1220.0 MB/s (1190–1342) | +88.4% | 2728.9 MB/s (2509–2850) | 2131.8 MB/s (1821–2182) | +28.0% | 3.09 / 3.91 ms |
| `ss-2022-multi` | 2142.1 MB/s (1873–2263) | 1261.7 MB/s (1210–1386) | +69.8% | 2855.2 MB/s (2762–2923) | 1854.5 MB/s (1630–2090) | +54.0% | 3.52 / 3.57 ms |
| `vless-plain` | 4339.2 MB/s (4150–4470) | 4297.7 MB/s (4138–4470) | +1.0% | 5323.8 MB/s (4670–5439) | 2941.5 MB/s (2438–3291) | +81.0% | 3.37 / 3.80 ms |
| `vless-tls-vision` | 1757.8 MB/s (1726–1856) | 770.9 MB/s (730–781) | +128.0% | 2457.0 MB/s (2418–2517) | 1393.5 MB/s (1354–1521) | +76.3% | 9.08 / 10.86 ms |
| `vless-reality-vision` | 1798.1 MB/s (1762–1854) | N/A | N/A | 2472.1 MB/s (2242–2558) | N/A | N/A | 5.39 / N/A ms |
| `trojan-tls` | 2044.3 MB/s (1907–2156) | 773.3 MB/s (756–814) | +164.4% | 2801.8 MB/s (2528–2898) | 1535.0 MB/s (1222–1600) | +82.5% | 5.82 / 8.68 ms |
| `hysteria2` | 571.1 MB/s (450–597) | 427.2 MB/s (412–445) | +33.7% | 538.3 MB/s (530–548) | 378.4 MB/s (371–397) | +42.3% | 3.17 / 3.94 ms |
| `snell-v6` | 1770.0 MB/s (1548–1780) | 660.3 MB/s (575–716) | +168.1% | 2473.1 MB/s (2349–2544) | 1313.9 MB/s (1276–1324) | +88.2% | 3.01 / 3.67 ms |
| `vmess` | 1287.6 MB/s (1215–1526) | 648.8 MB/s (622–735) | +98.5% | 2104.8 MB/s (1882–2108) | 1278.5 MB/s (1258–1386) | +64.6% | 2.81 / 4.49 ms |
| `anytls` | 1447.5 MB/s (964–1597) | 1295.1 MB/s (1139–1356) | +11.8% | 2156.9 MB/s (1783–2361) | 1755.4 MB/s (1752–1822) | +22.9% | 3.84 / 6.33 ms |
| `tuic` | 441.3 MB/s (404–463) | 327.1 MB/s (323–328) | +34.9% | 499.7 MB/s (471–504) | 351.7 MB/s (342–356) | +42.1% | 3.43 / 3.98 ms |
| `naive` | 1305.6 MB/s (1254–1350) | N/A | N/A | 1431.9 MB/s (1355–1487) | N/A | N/A | 3.12 / N/A ms |
| `http` | 4441.1 MB/s (4152–4554) | 4446.1 MB/s (4128–4865) | -0.1% | 5123.5 MB/s (4968–5449) | 4759.9 MB/s (2216–4960) | +7.6% | 3.63 / 4.07 ms |
| `socks` | 4519.7 MB/s (4070–4753) | 931.6 MB/s (718–957) | +385.2% | 5133.2 MB/s (4912–5228) | 2497.8 MB/s (2138–5121) | +105.5% | 3.34 / 3.78 ms |
| `shadowtls` | 1843.1 MB/s (1813–2211) | 487.3 MB/s (473–497) | +278.2% | 2712.5 MB/s (2556–2900) | 806.9 MB/s (799–839) | +236.2% | 3.33 / 24.26 ms |
| `shadowtls-ss2022` | 2196.1 MB/s (1871–2261) | 634.4 MB/s (604–643) | +246.2% | 2764.1 MB/s (2630–2791) | 942.6 MB/s (914–954) | +193.2% | 3.21 / 21.18 ms |
| `shadowtls-snell-v6` | 1564.9 MB/s (1557–1748) | 460.3 MB/s (458–475) | +240.0% | 2453.9 MB/s (2363–2479) | 760.6 MB/s (755–767) | +222.6% | 3.87 / 22.25 ms |
| `shadowtls-vless-plain` | 4378.3 MB/s (4323–4520) | 557.3 MB/s (552–570) | +685.7% | 5255.9 MB/s (5140–5361) | 895.9 MB/s (880–940) | +486.7% | 3.39 / 21.05 ms |
| `shadowtls-vmess` | 1353.5 MB/s (1225–1381) | 481.6 MB/s (459–483) | +181.1% | 2098.5 MB/s (2055–2123) | 764.8 MB/s (700–814) | +174.4% | 3.56 / 26.12 ms |
| `shadowtls-trojan` | 2084.0 MB/s (1826–2112) | 471.8 MB/s (447–481) | +341.7% | 2722.4 MB/s (2637–2798) | 810.4 MB/s (773–832) | +235.9% | 5.47 / 31.48 ms |
| `trusttunnel-h2` | 1077.1 MB/s (1000–1100) | N/A | N/A | 1839.3 MB/s (1713–1891) | N/A | N/A | 3.23 / N/A ms |
| `trusttunnel-h3` | 469.4 MB/s (432–507) | N/A | N/A | 858.1 MB/s (843–879) | N/A | N/A | 3.30 / N/A ms |
