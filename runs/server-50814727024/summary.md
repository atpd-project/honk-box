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
| `ss-aes256` | **2534.5 MB/s (2334–2579)** | 1221.1 MB/s (1121–1376) | +107.6% | **2841.0 MB/s (2643–3203)** | 1787.6 MB/s (1693–1893) | +58.9% | 2.16 / 3.29 ms |
| `ss-chacha20` | **1329.3 MB/s (968–1362)** | 897.5 MB/s (749–964) | +48.1% | **1430.6 MB/s (1257–1524)** | 1285.8 MB/s (1235–1358) | +11.3% | 2.55 / 3.04 ms |
| `ss-2022` | **1754.3 MB/s (1693–1854)** | 1587.3 MB/s (1386–1843) | +10.5% | **2557.7 MB/s (2491–2762)** | 2279.2 MB/s (2227–2526) | +12.2% | 2.29 / 3.36 ms |
| `ss-2022-multi` | **1880.9 MB/s (1708–2123)** | 1615.9 MB/s (1456–1898) | +16.4% | **2701.3 MB/s (2448–2743)** | 2343.6 MB/s (2253–2539) | +15.3% | 2.45 / 3.31 ms |
| `vless-plain` | **4887.2 MB/s (4645–5812)** | 2667.4 MB/s (2655–3478) | +83.2% | **6029.7 MB/s (5468–6882)** | 4303.8 MB/s (3981–4610) | +40.1% | 2.63 / 3.12 ms |
| `vless-tls-vision` | **2373.2 MB/s (1993–2535)** | 1251.8 MB/s (1165–1467) | +89.6% | **2730.1 MB/s (2660–2870)** | 1811.0 MB/s (1470–1859) | +50.7% | 4.63 / 9.55 ms |
| `vless-reality-vision` | **2254.7 MB/s (2116–2307)** | 1187.5 MB/s (1137–1360) | +89.9% | **2745.4 MB/s (2528–2820)** | 1619.2 MB/s (1497–1686) | +69.6% | 8.51 / 23.50 ms |
| `trojan-tls` | **2371.0 MB/s (2026–2553)** | 1374.3 MB/s (1225–1495) | +72.5% | **2884.2 MB/s (2860–2973)** | 1863.9 MB/s (1684–1995) | +54.7% | 5.25 / 12.22 ms |
| `hysteria2` | **890.5 MB/s (766–913)** | 546.1 MB/s (517–578) | +63.1% | **830.1 MB/s (809–838)** | 471.1 MB/s (457–496) | +76.2% | 2.30 / 3.11 ms |
| `snell-v6` | **2046.5 MB/s (2001–2300)** | 957.5 MB/s (918–1116) | +113.7% | **2641.7 MB/s (2512–2748)** | 1534.7 MB/s (1402–1594) | +72.1% | 2.54 / 3.70 ms |
| `vmess` | **1856.1 MB/s (1780–1959)** | 1178.0 MB/s (1157–1226) | +57.6% | **2455.3 MB/s (2345–2508)** | 1862.3 MB/s (1815–1913) | +31.8% | 2.80 / 4.78 ms |
| `anytls` | **1686.6 MB/s (977–2149)** | 1297.3 MB/s (1158–1358) | +30.0% | **2059.3 MB/s (1899–2334)** | 1968.1 MB/s (1928–2134) | +4.6% | 2.41 / 5.75 ms |
| `tuic` | **667.5 MB/s (628–707)** | 561.7 MB/s (527–590) | +18.8% | **681.3 MB/s (676–691)** | 498.1 MB/s (461–520) | +36.8% | 2.63 / 3.03 ms |
| `naive` | **1581.9 MB/s (1357–1864)** | 846.7 MB/s (817–894) | +86.8% | **1692.2 MB/s (1638–1763)** | 956.0 MB/s (900–1037) | +77.0% | 2.64 / 3.81 ms |
| `http` | **4827.9 MB/s (4545–5146)** | 4763.2 MB/s (4219–5023) | +1.4% | **6185.1 MB/s (5328–6432)** | 5642.6 MB/s (5327–6134) | +9.6% | 2.26 / 2.97 ms |
| `socks` | **4941.7 MB/s (4681–5736)** | 4517.2 MB/s (3911–4721) | +9.4% | **6120.1 MB/s (5863–6254)** | 5945.1 MB/s (5470–6251) | +2.9% | 2.56 / 3.07 ms |
| `shadowtls` | **2380.8 MB/s (2337–2491)** | 538.7 MB/s (487–613) | +342.0% | **3128.5 MB/s (2891–3252)** | 809.9 MB/s (793–866) | +286.3% | 2.21 / 17.18 ms |
| `shadowtls-ss2022` | **1830.9 MB/s (1627–1875)** | 651.5 MB/s (591–756) | +181.0% | **2781.2 MB/s (2242–2814)** | 996.6 MB/s (957–1001) | +179.1% | 2.39 / 23.13 ms |
| `shadowtls-snell-v6` | **2058.0 MB/s (1994–2323)** | 591.2 MB/s (568–650) | +248.1% | **2710.7 MB/s (2569–2773)** | 860.8 MB/s (838–904) | +214.9% | 2.71 / 23.54 ms |
| `shadowtls-vless-plain` | **4956.4 MB/s (4824–5880)** | 855.1 MB/s (806–894) | +479.6% | **5649.2 MB/s (3006–6325)** | 1174.6 MB/s (1112–1212) | +381.0% | 2.13 / 22.89 ms |
| `shadowtls-vmess` | **1599.3 MB/s (1479–2031)** | 595.3 MB/s (516–622) | +168.7% | **2438.0 MB/s (2300–2498)** | 849.1 MB/s (825–861) | +187.1% | 2.28 / 23.59 ms |
| `shadowtls-trojan` | **2299.5 MB/s (2223–2686)** | 696.9 MB/s (613–721) | +230.0% | **3098.7 MB/s (2980–3159)** | 930.8 MB/s (915–939) | +232.9% | 4.19 / 28.39 ms |
| `trusttunnel-h2` | **1637.0 MB/s (1540–1734)** | - | - | **2240.8 MB/s (2200–2304)** | - | - | 2.34 / - ms |
| `trusttunnel-h3` | **737.8 MB/s (627–779)** | - | - | **1173.2 MB/s (1115–1234)** | - | - | 2.64 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2534.5 MB/s (2334–2579) | 1331.0 MB/s (1287–1441) | +90.4% | 2841.0 MB/s (2643–3203) | 2601.9 MB/s (2521–2781) | +9.2% |
| `ss-chacha20` | 1329.3 MB/s (968–1362) | 1005.3 MB/s (850–1032) | +32.2% | 1430.6 MB/s (1257–1524) | 1515.0 MB/s (1468–1586) | -5.6% |
| `ss-2022` | 1754.3 MB/s (1693–1854) | 1834.5 MB/s (1625–1929) | -4.4% | 2557.7 MB/s (2491–2762) | 2566.1 MB/s (2519–2760) | -0.3% |
| `ss-2022-multi` | 1880.9 MB/s (1708–2123) | N/A | N/A | 2701.3 MB/s (2448–2743) | N/A | N/A |
| `vless-plain` | 4887.2 MB/s (4645–5812) | 3665.8 MB/s (3592–4451) | +33.3% | 6029.7 MB/s (5468–6882) | 5730.9 MB/s (5125–6093) | +5.2% |
| `vless-tls-vision` | 2373.2 MB/s (1993–2535) | 1723.7 MB/s (1679–1989) | +37.7% | 2730.1 MB/s (2660–2870) | 2513.0 MB/s (2507–2611) | +8.6% |
| `vless-reality-vision` | 2254.7 MB/s (2116–2307) | 1469.6 MB/s (1423–1661) | +53.4% | 2745.4 MB/s (2528–2820) | 2158.0 MB/s (2112–2288) | +27.2% |
| `trojan-tls` | 2371.0 MB/s (2026–2553) | 1994.5 MB/s (1653–2100) | +18.9% | 2884.2 MB/s (2860–2973) | 2805.4 MB/s (2614–2901) | +2.8% |
| `hysteria2` | 890.5 MB/s (766–913) | 629.9 MB/s (620–635) | +41.4% | 830.1 MB/s (809–838) | 678.5 MB/s (666–701) | +22.3% |
| `snell-v6` | 2046.5 MB/s (2001–2300) | 1272.1 MB/s (1256–1294) | +60.9% | 2641.7 MB/s (2512–2748) | 2159.2 MB/s (2090–2211) | +22.3% |
| `vmess` | 1856.1 MB/s (1780–1959) | N/A | N/A | 2455.3 MB/s (2345–2508) | N/A | N/A |
| `anytls` | 1686.6 MB/s (977–2149) | N/A | N/A | 2059.3 MB/s (1899–2334) | N/A | N/A |
| `tuic` | 667.5 MB/s (628–707) | N/A | N/A | 681.3 MB/s (676–691) | N/A | N/A |
| `naive` | 1581.9 MB/s (1357–1864) | N/A | N/A | 1692.2 MB/s (1638–1763) | N/A | N/A |
| `http` | 4827.9 MB/s (4545–5146) | N/A | N/A | 6185.1 MB/s (5328–6432) | N/A | N/A |
| `socks` | 4941.7 MB/s (4681–5736) | N/A | N/A | 6120.1 MB/s (5863–6254) | N/A | N/A |
| `shadowtls` | 2380.8 MB/s (2337–2491) | N/A | N/A | 3128.5 MB/s (2891–3252) | N/A | N/A |
| `shadowtls-ss2022` | 1830.9 MB/s (1627–1875) | N/A | N/A | 2781.2 MB/s (2242–2814) | N/A | N/A |
| `shadowtls-snell-v6` | 2058.0 MB/s (1994–2323) | N/A | N/A | 2710.7 MB/s (2569–2773) | N/A | N/A |
| `shadowtls-vless-plain` | 4956.4 MB/s (4824–5880) | N/A | N/A | 5649.2 MB/s (3006–6325) | N/A | N/A |
| `shadowtls-vmess` | 1599.3 MB/s (1479–2031) | N/A | N/A | 2438.0 MB/s (2300–2498) | N/A | N/A |
| `shadowtls-trojan` | 2299.5 MB/s (2223–2686) | N/A | N/A | 3098.7 MB/s (2980–3159) | N/A | N/A |
| `trusttunnel-h2` | 1637.0 MB/s (1540–1734) | N/A | N/A | 2240.8 MB/s (2200–2304) | N/A | N/A |
| `trusttunnel-h3` | 737.8 MB/s (627–779) | N/A | N/A | 1173.2 MB/s (1115–1234) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1637.0 MB/s (1540–1734) | 802.4 MB/s (779–849) | +104.0% | 2240.8 MB/s (2200–2304) | 970.8 MB/s (899–982) | +130.8% | 2.34 / 2.72 ms | 0.562 / 2.031 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2534.5 MB/s (2334–2579) | 1801.7 MB/s (1700–1875) | +40.7% | 2841.0 MB/s (2643–3203) | 2735.0 MB/s (2573–2813) | +3.9% | 2.16 / 2.24 ms |
| `ss-chacha20` | 1329.3 MB/s (968–1362) | 1079.7 MB/s (944–1147) | +23.1% | 1430.6 MB/s (1257–1524) | 1500.6 MB/s (1412–1547) | -4.7% | 2.55 / 2.60 ms |
| `ss-2022` | 1754.3 MB/s (1693–1854) | 2089.3 MB/s (1943–2276) | -16.0% | 2557.7 MB/s (2491–2762) | 3000.6 MB/s (2859–3200) | -14.8% | 2.29 / 2.58 ms |
| `ss-2022-multi` | 1880.9 MB/s (1708–2123) | 2068.5 MB/s (1945–2864) | -9.1% | 2701.3 MB/s (2448–2743) | 3051.2 MB/s (2861–3178) | -11.5% | 2.45 / 2.30 ms |
| `vless-plain` | 4887.2 MB/s (4645–5812) | 2205.6 MB/s (2089–3005) | +121.6% | 6029.7 MB/s (5468–6882) | 4199.6 MB/s (3838–4365) | +43.6% | 2.63 / 2.56 ms |
| `vless-tls-vision` | 2373.2 MB/s (1993–2535) | 1876.2 MB/s (1673–2050) | +26.5% | 2730.1 MB/s (2660–2870) | 2479.4 MB/s (2378–2610) | +10.1% | 4.63 / 4.60 ms |
| `vless-reality-vision` | 2254.7 MB/s (2116–2307) | N/A | N/A | 2745.4 MB/s (2528–2820) | N/A | N/A | 8.51 / N/A ms |
| `trojan-tls` | 2371.0 MB/s (2026–2553) | 2062.4 MB/s (1985–2236) | +15.0% | 2884.2 MB/s (2860–2973) | 2738.6 MB/s (2695–2871) | +5.3% | 5.25 / 6.02 ms |
| `hysteria2` | 890.5 MB/s (766–913) | 795.5 MB/s (733–846) | +11.9% | 830.1 MB/s (809–838) | 841.3 MB/s (812–859) | -1.3% | 2.30 / 2.51 ms |
| `snell-v6` | 2046.5 MB/s (2001–2300) | 1718.3 MB/s (1494–2214) | +19.1% | 2641.7 MB/s (2512–2748) | 2403.0 MB/s (2233–2489) | +9.9% | 2.54 / 2.78 ms |
| `vmess` | 1856.1 MB/s (1780–1959) | N/A | N/A | 2455.3 MB/s (2345–2508) | N/A | N/A | 2.80 / N/A ms |
| `anytls` | 1686.6 MB/s (977–2149) | N/A | N/A | 2059.3 MB/s (1899–2334) | N/A | N/A | 2.41 / N/A ms |
| `tuic` | 667.5 MB/s (628–707) | N/A | N/A | 681.3 MB/s (676–691) | N/A | N/A | 2.63 / N/A ms |
| `naive` | 1581.9 MB/s (1357–1864) | N/A | N/A | 1692.2 MB/s (1638–1763) | N/A | N/A | 2.64 / N/A ms |
| `http` | 4827.9 MB/s (4545–5146) | N/A | N/A | 6185.1 MB/s (5328–6432) | N/A | N/A | 2.26 / N/A ms |
| `socks` | 4941.7 MB/s (4681–5736) | N/A | N/A | 6120.1 MB/s (5863–6254) | N/A | N/A | 2.56 / N/A ms |
| `shadowtls` | 2380.8 MB/s (2337–2491) | N/A | N/A | 3128.5 MB/s (2891–3252) | N/A | N/A | 2.21 / N/A ms |
| `shadowtls-ss2022` | 1830.9 MB/s (1627–1875) | N/A | N/A | 2781.2 MB/s (2242–2814) | N/A | N/A | 2.39 / N/A ms |
| `shadowtls-snell-v6` | 2058.0 MB/s (1994–2323) | N/A | N/A | 2710.7 MB/s (2569–2773) | N/A | N/A | 2.71 / N/A ms |
| `shadowtls-vless-plain` | 4956.4 MB/s (4824–5880) | N/A | N/A | 5649.2 MB/s (3006–6325) | N/A | N/A | 2.13 / N/A ms |
| `shadowtls-vmess` | 1599.3 MB/s (1479–2031) | N/A | N/A | 2438.0 MB/s (2300–2498) | N/A | N/A | 2.28 / N/A ms |
| `shadowtls-trojan` | 2299.5 MB/s (2223–2686) | N/A | N/A | 3098.7 MB/s (2980–3159) | N/A | N/A | 4.19 / N/A ms |
| `trusttunnel-h2` | 1637.0 MB/s (1540–1734) | N/A | N/A | 2240.8 MB/s (2200–2304) | N/A | N/A | 2.34 / N/A ms |
| `trusttunnel-h3` | 737.8 MB/s (627–779) | N/A | N/A | 1173.2 MB/s (1115–1234) | N/A | N/A | 2.64 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2534.5 MB/s (2334–2579) | 1412.8 MB/s (1151–1521) | +79.4% | 2841.0 MB/s (2643–3203) | 2142.0 MB/s (1911–2398) | +32.6% | 2.16 / 3.22 ms |
| `ss-chacha20` | 1329.3 MB/s (968–1362) | 956.2 MB/s (918–1064) | +39.0% | 1430.6 MB/s (1257–1524) | 1384.9 MB/s (1261–1461) | +3.3% | 2.55 / 2.52 ms |
| `ss-2022` | 1754.3 MB/s (1693–1854) | 2086.7 MB/s (1987–2255) | -15.9% | 2557.7 MB/s (2491–2762) | 2719.0 MB/s (2497–2925) | -5.9% | 2.29 / 2.60 ms |
| `ss-2022-multi` | 1880.9 MB/s (1708–2123) | 1645.8 MB/s (1608–2380) | +14.3% | 2701.3 MB/s (2448–2743) | 2825.3 MB/s (2619–2985) | -4.4% | 2.45 / 2.82 ms |
| `vless-plain` | 4887.2 MB/s (4645–5812) | 4481.7 MB/s (3927–4954) | +9.0% | 6029.7 MB/s (5468–6882) | 5740.5 MB/s (5377–5977) | +5.0% | 2.63 / 2.68 ms |
| `vless-tls-vision` | 2373.2 MB/s (1993–2535) | 1338.0 MB/s (1307–1363) | +77.4% | 2730.1 MB/s (2660–2870) | 2037.9 MB/s (1849–2154) | +34.0% | 4.63 / 6.34 ms |
| `vless-reality-vision` | 2254.7 MB/s (2116–2307) | N/A | N/A | 2745.4 MB/s (2528–2820) | N/A | N/A | 8.51 / N/A ms |
| `trojan-tls` | 2371.0 MB/s (2026–2553) | 1341.1 MB/s (1287–1407) | +76.8% | 2884.2 MB/s (2860–2973) | 2083.3 MB/s (2026–2183) | +38.4% | 5.25 / 8.35 ms |
| `hysteria2` | 890.5 MB/s (766–913) | 584.1 MB/s (569–606) | +52.5% | 830.1 MB/s (809–838) | 504.5 MB/s (486–532) | +64.5% | 2.30 / 3.13 ms |
| `snell-v6` | 2046.5 MB/s (2001–2300) | 1224.6 MB/s (1101–1325) | +67.1% | 2641.7 MB/s (2512–2748) | 1924.7 MB/s (1850–2002) | +37.3% | 2.54 / 2.82 ms |
| `vmess` | 1856.1 MB/s (1780–1959) | 1291.2 MB/s (1213–1404) | +43.7% | 2455.3 MB/s (2345–2508) | 2059.7 MB/s (1995–2140) | +19.2% | 2.80 / 3.38 ms |
| `anytls` | 1686.6 MB/s (977–2149) | 1525.6 MB/s (1454–1739) | +10.6% | 2059.3 MB/s (1899–2334) | 2076.1 MB/s (1879–2205) | -0.8% | 2.41 / 2.65 ms |
| `tuic` | 667.5 MB/s (628–707) | 485.2 MB/s (472–500) | +37.6% | 681.3 MB/s (676–691) | 467.7 MB/s (451–480) | +45.7% | 2.63 / 2.61 ms |
| `naive` | 1581.9 MB/s (1357–1864) | N/A | N/A | 1692.2 MB/s (1638–1763) | N/A | N/A | 2.64 / N/A ms |
| `http` | 4827.9 MB/s (4545–5146) | 4343.0 MB/s (4083–5069) | +11.2% | 6185.1 MB/s (5328–6432) | 5489.0 MB/s (4546–6119) | +12.7% | 2.26 / 2.96 ms |
| `socks` | 4941.7 MB/s (4681–5736) | 4639.5 MB/s (4121–4961) | +6.5% | 6120.1 MB/s (5863–6254) | 4086.2 MB/s (4011–4750) | +49.8% | 2.56 / 3.13 ms |
| `shadowtls` | 2380.8 MB/s (2337–2491) | 664.7 MB/s (626–696) | +258.2% | 3128.5 MB/s (2891–3252) | 945.8 MB/s (911–989) | +230.8% | 2.21 / 19.51 ms |
| `shadowtls-ss2022` | 1830.9 MB/s (1627–1875) | 794.9 MB/s (739–826) | +130.3% | 2781.2 MB/s (2242–2814) | 1030.5 MB/s (1007–1083) | +169.9% | 2.39 / 21.36 ms |
| `shadowtls-snell-v6` | 2058.0 MB/s (1994–2323) | 644.8 MB/s (630–709) | +219.2% | 2710.7 MB/s (2569–2773) | 913.4 MB/s (878–932) | +196.8% | 2.71 / 21.79 ms |
| `shadowtls-vless-plain` | 4956.4 MB/s (4824–5880) | 789.6 MB/s (746–846) | +527.7% | 5649.2 MB/s (3006–6325) | 1113.2 MB/s (1028–1129) | +407.5% | 2.13 / 18.76 ms |
| `shadowtls-vmess` | 1599.3 MB/s (1479–2031) | 654.5 MB/s (648–728) | +144.4% | 2438.0 MB/s (2300–2498) | 953.2 MB/s (916–972) | +155.8% | 2.28 / 23.51 ms |
| `shadowtls-trojan` | 2299.5 MB/s (2223–2686) | 674.3 MB/s (645–709) | +241.0% | 3098.7 MB/s (2980–3159) | 939.3 MB/s (919–981) | +229.9% | 4.19 / 22.89 ms |
| `trusttunnel-h2` | 1637.0 MB/s (1540–1734) | N/A | N/A | 2240.8 MB/s (2200–2304) | N/A | N/A | 2.34 / N/A ms |
| `trusttunnel-h3` | 737.8 MB/s (627–779) | N/A | N/A | 1173.2 MB/s (1115–1234) | N/A | N/A | 2.64 / N/A ms |
