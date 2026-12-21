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
| `ss-aes256` | **2227.9 MB/s (2172–2244)** | 1194.0 MB/s (1149–1295) | +86.6% | **2752.0 MB/s (2455–2886)** | 1706.0 MB/s (1678–1771) | +61.3% | 2.39 / 3.40 ms |
| `ss-chacha20` | **1251.1 MB/s (968–1296)** | 753.9 MB/s (738–919) | +65.9% | **1513.4 MB/s (1453–1606)** | 1250.2 MB/s (1189–1286) | +21.1% | 2.25 / 2.72 ms |
| `ss-2022` | **1758.5 MB/s (1714–1806)** | 1767.3 MB/s (1430–1894) | -0.5% | **2490.0 MB/s (2268–2630)** | 2141.6 MB/s (2044–2309) | +16.3% | 2.37 / 3.53 ms |
| `ss-2022-multi` | **2128.6 MB/s (1565–2165)** | 1580.5 MB/s (1492–2016) | +34.7% | **2565.4 MB/s (2315–2584)** | 2229.3 MB/s (2138–2343) | +15.1% | 2.29 / 3.92 ms |
| `vless-plain` | **4926.8 MB/s (4836–5313)** | 2852.3 MB/s (2676–3181) | +72.7% | **5444.7 MB/s (4855–5787)** | 3924.3 MB/s (3644–4181) | +38.7% | 2.37 / 3.34 ms |
| `vless-tls-vision` | **2072.5 MB/s (1870–2215)** | 1163.1 MB/s (1117–1368) | +78.2% | **2328.7 MB/s (2218–2428)** | 1677.8 MB/s (1558–1776) | +38.8% | 5.60 / 10.96 ms |
| `vless-reality-vision` | **2131.6 MB/s (2035–2292)** | 1207.4 MB/s (1100–1353) | +76.5% | **2638.0 MB/s (2505–2662)** | 1605.6 MB/s (1531–1693) | +64.3% | 4.77 / 25.02 ms |
| `trojan-tls` | **2184.7 MB/s (2089–2476)** | 1225.4 MB/s (1158–1340) | +78.3% | **2777.4 MB/s (2549–2886)** | 1862.8 MB/s (1655–1914) | +49.1% | 4.01 / 8.51 ms |
| `hysteria2` | **823.9 MB/s (699–887)** | 522.1 MB/s (512–553) | +57.8% | **808.1 MB/s (770–845)** | 468.4 MB/s (463–503) | +72.5% | 2.65 / 2.98 ms |
| `snell-v6` | **2069.4 MB/s (1863–2129)** | 972.2 MB/s (912–1073) | +112.9% | **2532.0 MB/s (2421–2648)** | 1462.7 MB/s (1326–1496) | +73.1% | 2.70 / 4.40 ms |
| `vmess` | **1747.5 MB/s (1470–1922)** | 1084.6 MB/s (1070–1237) | +61.1% | **2348.4 MB/s (2138–2378)** | 1724.6 MB/s (1667–1792) | +36.2% | 2.50 / 3.57 ms |
| `anytls` | **1402.9 MB/s (1019–1540)** | 1307.9 MB/s (1276–1456) | +7.3% | **1946.6 MB/s (1521–2034)** | 2054.3 MB/s (1872–2069) | -5.2% | 2.76 / 6.93 ms |
| `tuic` | **657.9 MB/s (615–700)** | 563.0 MB/s (506–577) | +16.8% | **656.5 MB/s (641–678)** | 495.8 MB/s (482–499) | +32.4% | 2.37 / 3.44 ms |
| `naive` | **1506.8 MB/s (1464–1775)** | 859.5 MB/s (809–882) | +75.3% | **1626.4 MB/s (1562–1677)** | 947.5 MB/s (928–967) | +71.7% | 2.40 / 4.03 ms |
| `http` | **4828.7 MB/s (4667–5035)** | 4543.4 MB/s (3956–4944) | +6.3% | **5344.1 MB/s (5178–5749)** | 5544.2 MB/s (5227–5757) | -3.6% | 2.56 / 2.77 ms |
| `socks` | **4598.7 MB/s (4514–4825)** | 4330.1 MB/s (4117–4556) | +6.2% | **5676.4 MB/s (5520–6011)** | 5300.5 MB/s (4845–5911) | +7.1% | 2.24 / 3.49 ms |
| `shadowtls` | **2352.5 MB/s (2191–2417)** | 513.4 MB/s (458–590) | +358.2% | **3057.7 MB/s (2863–3194)** | 803.7 MB/s (783–824) | +280.5% | 2.27 / 21.66 ms |
| `shadowtls-ss2022` | **1794.0 MB/s (1604–2153)** | 691.8 MB/s (565–733) | +159.3% | **2483.3 MB/s (2278–2632)** | 924.1 MB/s (900–994) | +168.7% | 2.41 / 20.88 ms |
| `shadowtls-snell-v6` | **1973.8 MB/s (1881–2305)** | 585.7 MB/s (502–599) | +237.0% | **2587.2 MB/s (2242–2691)** | 833.1 MB/s (791–881) | +210.6% | 2.90 / 23.19 ms |
| `shadowtls-vless-plain` | **4785.2 MB/s (4065–5240)** | 828.7 MB/s (679–840) | +477.4% | **6143.8 MB/s (5141–6180)** | 1138.8 MB/s (1117–1212) | +439.5% | 2.29 / 23.93 ms |
| `shadowtls-vmess` | **1736.8 MB/s (1455–1847)** | 607.8 MB/s (578–620) | +185.8% | **2347.9 MB/s (2176–2393)** | 798.8 MB/s (784–843) | +193.9% | 2.46 / 23.17 ms |
| `shadowtls-trojan` | **2154.3 MB/s (2042–2214)** | 650.4 MB/s (522–682) | +231.2% | **2693.0 MB/s (2545–2774)** | 891.0 MB/s (835–924) | +202.2% | 4.45 / 26.85 ms |
| `trusttunnel-h2` | **1546.7 MB/s (1475–1577)** | - | - | **2044.2 MB/s (2013–2156)** | - | - | 2.67 / - ms |
| `trusttunnel-h3` | **683.4 MB/s (620–710)** | - | - | **1047.2 MB/s (1036–1087)** | - | - | 2.84 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2227.9 MB/s (2172–2244) | 1359.0 MB/s (1350–1389) | +63.9% | 2752.0 MB/s (2455–2886) | 2434.7 MB/s (2297–2599) | +13.0% |
| `ss-chacha20` | 1251.1 MB/s (968–1296) | 907.5 MB/s (838–991) | +37.9% | 1513.4 MB/s (1453–1606) | 1454.9 MB/s (1436–1494) | +4.0% |
| `ss-2022` | 1758.5 MB/s (1714–1806) | 1830.5 MB/s (1630–1927) | -3.9% | 2490.0 MB/s (2268–2630) | 2440.6 MB/s (2271–2615) | +2.0% |
| `ss-2022-multi` | 2128.6 MB/s (1565–2165) | N/A | N/A | 2565.4 MB/s (2315–2584) | N/A | N/A |
| `vless-plain` | 4926.8 MB/s (4836–5313) | 3617.7 MB/s (3282–4210) | +36.2% | 5444.7 MB/s (4855–5787) | 5446.0 MB/s (4988–5625) | -0.0% |
| `vless-tls-vision` | 2072.5 MB/s (1870–2215) | 1778.3 MB/s (1563–2084) | +16.5% | 2328.7 MB/s (2218–2428) | 2565.7 MB/s (2418–2651) | -9.2% |
| `vless-reality-vision` | 2131.6 MB/s (2035–2292) | 1541.1 MB/s (1366–1566) | +38.3% | 2638.0 MB/s (2505–2662) | 2118.3 MB/s (2064–2194) | +24.5% |
| `trojan-tls` | 2184.7 MB/s (2089–2476) | 1904.8 MB/s (1775–2091) | +14.7% | 2777.4 MB/s (2549–2886) | 2814.4 MB/s (2701–2895) | -1.3% |
| `hysteria2` | 823.9 MB/s (699–887) | 619.8 MB/s (616–637) | +32.9% | 808.1 MB/s (770–845) | 668.4 MB/s (651–689) | +20.9% |
| `snell-v6` | 2069.4 MB/s (1863–2129) | 1313.3 MB/s (1265–1347) | +57.6% | 2532.0 MB/s (2421–2648) | 2171.3 MB/s (2122–2226) | +16.6% |
| `vmess` | 1747.5 MB/s (1470–1922) | N/A | N/A | 2348.4 MB/s (2138–2378) | N/A | N/A |
| `anytls` | 1402.9 MB/s (1019–1540) | N/A | N/A | 1946.6 MB/s (1521–2034) | N/A | N/A |
| `tuic` | 657.9 MB/s (615–700) | N/A | N/A | 656.5 MB/s (641–678) | N/A | N/A |
| `naive` | 1506.8 MB/s (1464–1775) | N/A | N/A | 1626.4 MB/s (1562–1677) | N/A | N/A |
| `http` | 4828.7 MB/s (4667–5035) | N/A | N/A | 5344.1 MB/s (5178–5749) | N/A | N/A |
| `socks` | 4598.7 MB/s (4514–4825) | N/A | N/A | 5676.4 MB/s (5520–6011) | N/A | N/A |
| `shadowtls` | 2352.5 MB/s (2191–2417) | N/A | N/A | 3057.7 MB/s (2863–3194) | N/A | N/A |
| `shadowtls-ss2022` | 1794.0 MB/s (1604–2153) | N/A | N/A | 2483.3 MB/s (2278–2632) | N/A | N/A |
| `shadowtls-snell-v6` | 1973.8 MB/s (1881–2305) | N/A | N/A | 2587.2 MB/s (2242–2691) | N/A | N/A |
| `shadowtls-vless-plain` | 4785.2 MB/s (4065–5240) | N/A | N/A | 6143.8 MB/s (5141–6180) | N/A | N/A |
| `shadowtls-vmess` | 1736.8 MB/s (1455–1847) | N/A | N/A | 2347.9 MB/s (2176–2393) | N/A | N/A |
| `shadowtls-trojan` | 2154.3 MB/s (2042–2214) | N/A | N/A | 2693.0 MB/s (2545–2774) | N/A | N/A |
| `trusttunnel-h2` | 1546.7 MB/s (1475–1577) | N/A | N/A | 2044.2 MB/s (2013–2156) | N/A | N/A |
| `trusttunnel-h3` | 683.4 MB/s (620–710) | N/A | N/A | 1047.2 MB/s (1036–1087) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1546.7 MB/s (1475–1577) | 777.7 MB/s (755–837) | +98.9% | 2044.2 MB/s (2013–2156) | 914.0 MB/s (874–990) | +123.7% | 2.67 / 2.66 ms | 0.625 / 2.156 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2227.9 MB/s (2172–2244) | 1725.5 MB/s (1592–2268) | +29.1% | 2752.0 MB/s (2455–2886) | 2743.4 MB/s (2448–2796) | +0.3% | 2.39 / 2.59 ms |
| `ss-chacha20` | 1251.1 MB/s (968–1296) | 985.3 MB/s (964–1142) | +27.0% | 1513.4 MB/s (1453–1606) | 1500.4 MB/s (1400–1521) | +0.9% | 2.25 / 2.25 ms |
| `ss-2022` | 1758.5 MB/s (1714–1806) | 2148.1 MB/s (1972–2406) | -18.1% | 2490.0 MB/s (2268–2630) | 3009.5 MB/s (2811–3359) | -17.3% | 2.37 / 2.14 ms |
| `ss-2022-multi` | 2128.6 MB/s (1565–2165) | 2130.7 MB/s (1876–2283) | -0.1% | 2565.4 MB/s (2315–2584) | 2881.8 MB/s (2834–2917) | -11.0% | 2.29 / 2.26 ms |
| `vless-plain` | 4926.8 MB/s (4836–5313) | 2719.0 MB/s (2604–3300) | +81.2% | 5444.7 MB/s (4855–5787) | 4009.6 MB/s (3668–4376) | +35.8% | 2.37 / 2.33 ms |
| `vless-tls-vision` | 2072.5 MB/s (1870–2215) | 1824.1 MB/s (1639–1849) | +13.6% | 2328.7 MB/s (2218–2428) | 2417.1 MB/s (2306–2527) | -3.7% | 5.60 / 5.82 ms |
| `vless-reality-vision` | 2131.6 MB/s (2035–2292) | N/A | N/A | 2638.0 MB/s (2505–2662) | N/A | N/A | 4.77 / N/A ms |
| `trojan-tls` | 2184.7 MB/s (2089–2476) | 2119.5 MB/s (1959–2489) | +3.1% | 2777.4 MB/s (2549–2886) | 2684.8 MB/s (2610–2717) | +3.5% | 4.01 / 4.24 ms |
| `hysteria2` | 823.9 MB/s (699–887) | 833.1 MB/s (704–851) | -1.1% | 808.1 MB/s (770–845) | 796.8 MB/s (788–817) | +1.4% | 2.65 / 3.29 ms |
| `snell-v6` | 2069.4 MB/s (1863–2129) | 2084.6 MB/s (1436–2119) | -0.7% | 2532.0 MB/s (2421–2648) | 2435.4 MB/s (2265–2494) | +4.0% | 2.70 / 2.46 ms |
| `vmess` | 1747.5 MB/s (1470–1922) | N/A | N/A | 2348.4 MB/s (2138–2378) | N/A | N/A | 2.50 / N/A ms |
| `anytls` | 1402.9 MB/s (1019–1540) | N/A | N/A | 1946.6 MB/s (1521–2034) | N/A | N/A | 2.76 / N/A ms |
| `tuic` | 657.9 MB/s (615–700) | N/A | N/A | 656.5 MB/s (641–678) | N/A | N/A | 2.37 / N/A ms |
| `naive` | 1506.8 MB/s (1464–1775) | N/A | N/A | 1626.4 MB/s (1562–1677) | N/A | N/A | 2.40 / N/A ms |
| `http` | 4828.7 MB/s (4667–5035) | N/A | N/A | 5344.1 MB/s (5178–5749) | N/A | N/A | 2.56 / N/A ms |
| `socks` | 4598.7 MB/s (4514–4825) | N/A | N/A | 5676.4 MB/s (5520–6011) | N/A | N/A | 2.24 / N/A ms |
| `shadowtls` | 2352.5 MB/s (2191–2417) | N/A | N/A | 3057.7 MB/s (2863–3194) | N/A | N/A | 2.27 / N/A ms |
| `shadowtls-ss2022` | 1794.0 MB/s (1604–2153) | N/A | N/A | 2483.3 MB/s (2278–2632) | N/A | N/A | 2.41 / N/A ms |
| `shadowtls-snell-v6` | 1973.8 MB/s (1881–2305) | N/A | N/A | 2587.2 MB/s (2242–2691) | N/A | N/A | 2.90 / N/A ms |
| `shadowtls-vless-plain` | 4785.2 MB/s (4065–5240) | N/A | N/A | 6143.8 MB/s (5141–6180) | N/A | N/A | 2.29 / N/A ms |
| `shadowtls-vmess` | 1736.8 MB/s (1455–1847) | N/A | N/A | 2347.9 MB/s (2176–2393) | N/A | N/A | 2.46 / N/A ms |
| `shadowtls-trojan` | 2154.3 MB/s (2042–2214) | N/A | N/A | 2693.0 MB/s (2545–2774) | N/A | N/A | 4.45 / N/A ms |
| `trusttunnel-h2` | 1546.7 MB/s (1475–1577) | N/A | N/A | 2044.2 MB/s (2013–2156) | N/A | N/A | 2.67 / N/A ms |
| `trusttunnel-h3` | 683.4 MB/s (620–710) | N/A | N/A | 1047.2 MB/s (1036–1087) | N/A | N/A | 2.84 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2227.9 MB/s (2172–2244) | 1307.8 MB/s (1201–1324) | +70.4% | 2752.0 MB/s (2455–2886) | 2049.2 MB/s (2023–2083) | +34.3% | 2.39 / 3.17 ms |
| `ss-chacha20` | 1251.1 MB/s (968–1296) | 799.3 MB/s (761–962) | +56.5% | 1513.4 MB/s (1453–1606) | 1328.1 MB/s (1138–1362) | +14.0% | 2.25 / 2.88 ms |
| `ss-2022` | 1758.5 MB/s (1714–1806) | 1695.4 MB/s (1523–2125) | +3.7% | 2490.0 MB/s (2268–2630) | 2557.0 MB/s (2494–2667) | -2.6% | 2.37 / 2.67 ms |
| `ss-2022-multi` | 2128.6 MB/s (1565–2165) | 1752.5 MB/s (1646–1877) | +21.5% | 2565.4 MB/s (2315–2584) | 2748.5 MB/s (2636–2890) | -6.7% | 2.29 / 3.01 ms |
| `vless-plain` | 4926.8 MB/s (4836–5313) | 4520.4 MB/s (3530–4547) | +9.0% | 5444.7 MB/s (4855–5787) | 5504.6 MB/s (5332–5785) | -1.1% | 2.37 / 2.75 ms |
| `vless-tls-vision` | 2072.5 MB/s (1870–2215) | 1293.3 MB/s (1185–1354) | +60.3% | 2328.7 MB/s (2218–2428) | 1989.8 MB/s (1886–2204) | +17.0% | 5.60 / 8.64 ms |
| `vless-reality-vision` | 2131.6 MB/s (2035–2292) | N/A | N/A | 2638.0 MB/s (2505–2662) | N/A | N/A | 4.77 / N/A ms |
| `trojan-tls` | 2184.7 MB/s (2089–2476) | 1397.0 MB/s (1347–1478) | +56.4% | 2777.4 MB/s (2549–2886) | 1956.6 MB/s (1873–2213) | +42.0% | 4.01 / 6.71 ms |
| `hysteria2` | 823.9 MB/s (699–887) | 605.4 MB/s (555–623) | +36.1% | 808.1 MB/s (770–845) | 522.3 MB/s (507–537) | +54.7% | 2.65 / 2.56 ms |
| `snell-v6` | 2069.4 MB/s (1863–2129) | 1161.9 MB/s (1144–1398) | +78.1% | 2532.0 MB/s (2421–2648) | 1938.3 MB/s (1827–1972) | +30.6% | 2.70 / 3.72 ms |
| `vmess` | 1747.5 MB/s (1470–1922) | 1177.7 MB/s (1147–1379) | +48.4% | 2348.4 MB/s (2138–2378) | 2031.4 MB/s (1908–2053) | +15.6% | 2.50 / 3.92 ms |
| `anytls` | 1402.9 MB/s (1019–1540) | 1633.7 MB/s (1480–1772) | -14.1% | 1946.6 MB/s (1521–2034) | 2069.5 MB/s (1955–2098) | -5.9% | 2.76 / 6.67 ms |
| `tuic` | 657.9 MB/s (615–700) | 490.8 MB/s (468–502) | +34.0% | 656.5 MB/s (641–678) | 468.8 MB/s (463–476) | +40.0% | 2.37 / 3.13 ms |
| `naive` | 1506.8 MB/s (1464–1775) | N/A | N/A | 1626.4 MB/s (1562–1677) | N/A | N/A | 2.40 / N/A ms |
| `http` | 4828.7 MB/s (4667–5035) | 4521.7 MB/s (3794–4604) | +6.8% | 5344.1 MB/s (5178–5749) | 5988.8 MB/s (5895–6340) | -10.8% | 2.56 / 2.77 ms |
| `socks` | 4598.7 MB/s (4514–4825) | 4495.6 MB/s (4147–5028) | +2.3% | 5676.4 MB/s (5520–6011) | 5725.2 MB/s (5357–5888) | -0.9% | 2.24 / 2.93 ms |
| `shadowtls` | 2352.5 MB/s (2191–2417) | 692.0 MB/s (657–721) | +240.0% | 3057.7 MB/s (2863–3194) | 962.7 MB/s (928–982) | +217.6% | 2.27 / 20.41 ms |
| `shadowtls-ss2022` | 1794.0 MB/s (1604–2153) | 857.9 MB/s (779–869) | +109.1% | 2483.3 MB/s (2278–2632) | 1032.0 MB/s (1003–1056) | +140.6% | 2.41 / 18.51 ms |
| `shadowtls-snell-v6` | 1973.8 MB/s (1881–2305) | 633.0 MB/s (617–647) | +211.8% | 2587.2 MB/s (2242–2691) | 892.6 MB/s (844–924) | +189.9% | 2.90 / 21.08 ms |
| `shadowtls-vless-plain` | 4785.2 MB/s (4065–5240) | 792.4 MB/s (753–859) | +503.9% | 6143.8 MB/s (5141–6180) | 1130.2 MB/s (1085–1159) | +443.6% | 2.29 / 19.68 ms |
| `shadowtls-vmess` | 1736.8 MB/s (1455–1847) | 656.1 MB/s (640–669) | +164.7% | 2347.9 MB/s (2176–2393) | 954.2 MB/s (944–984) | +146.1% | 2.46 / 22.60 ms |
| `shadowtls-trojan` | 2154.3 MB/s (2042–2214) | 679.0 MB/s (637–716) | +217.3% | 2693.0 MB/s (2545–2774) | 948.0 MB/s (927–971) | +184.1% | 4.45 / 21.06 ms |
| `trusttunnel-h2` | 1546.7 MB/s (1475–1577) | N/A | N/A | 2044.2 MB/s (2013–2156) | N/A | N/A | 2.67 / N/A ms |
| `trusttunnel-h3` | 683.4 MB/s (620–710) | N/A | N/A | 1047.2 MB/s (1036–1087) | N/A | N/A | 2.84 / N/A ms |
