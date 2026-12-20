## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2447.4 MB/s (2350–2694)** | 777.6 MB/s (737–839) | +214.8% | **2995.4 MB/s (2737–3097)** | 1335.3 MB/s (1256–1465) | +124.3% | 2.36 / 3.74 ms |
| `ss-chacha20` | **1392.8 MB/s (1279–1442)** | 670.9 MB/s (663–685) | +107.6% | **1715.9 MB/s (1588–1723)** | 1198.4 MB/s (1117–1280) | +43.2% | 2.68 / 3.40 ms |
| `ss-2022` | **3050.2 MB/s (2570–3198)** | 1428.1 MB/s (1382–1654) | +113.6% | **3497.8 MB/s (3422–3587)** | 2122.0 MB/s (1862–2222) | +64.8% | 2.50 / 4.14 ms |
| `ss-2022-multi` | **2692.6 MB/s (2413–2815)** | 1500.9 MB/s (1336–1547) | +79.4% | **3169.0 MB/s (2774–3221)** | 2100.1 MB/s (1925–2121) | +50.9% | 2.27 / 3.73 ms |
| `vless-plain` | **5091.9 MB/s (4106–5605)** | 3360.5 MB/s (3132–3471) | +51.5% | **5574.2 MB/s (5209–5843)** | 4230.0 MB/s (3973–4535) | +31.8% | 2.63 / 2.36 ms |
| `vless-tls-vision` | **2360.1 MB/s (2267–2490)** | 913.2 MB/s (835–1035) | +158.4% | **2905.1 MB/s (2755–3118)** | 1478.9 MB/s (1367–1591) | +96.4% | 5.92 / 8.47 ms |
| `vless-reality-vision` | **1413.5 MB/s (1366–2203)** | 898.2 MB/s (701–903) | +57.4% | **2420.6 MB/s (2229–2724)** | 1360.3 MB/s (1329–1473) | +77.9% | 6.81 / 23.36 ms |
| `trojan-tls` | **2710.1 MB/s (2646–2798)** | 928.0 MB/s (908–952) | +192.0% | **3173.5 MB/s (3116–3323)** | 1614.6 MB/s (1329–1663) | +96.5% | 5.64 / 7.40 ms |
| `hysteria2` | **779.2 MB/s (649–782)** | 556.5 MB/s (521–591) | +40.0% | **728.1 MB/s (695–735)** | 509.3 MB/s (465–530) | +43.0% | 2.51 / 3.48 ms |
| `snell-v6` | **2087.4 MB/s (1880–2242)** | 587.6 MB/s (564–632) | +255.3% | **2318.5 MB/s (1377–2594)** | 1131.3 MB/s (1096–1264) | +104.9% | 2.80 / 7.95 ms |
| `vmess` | **1610.2 MB/s (1491–1954)** | 758.3 MB/s (705–764) | +112.3% | **2369.5 MB/s (1906–2427)** | 1227.6 MB/s (987–1443) | +93.0% | 3.06 / 5.05 ms |
| `anytls` | **1992.9 MB/s (1377–2605)** | 979.5 MB/s (910–1032) | +103.5% | **2358.5 MB/s (2167–2467)** | 1687.2 MB/s (1415–1841) | +39.8% | 3.37 / 5.29 ms |
| `tuic` | **606.7 MB/s (542–700)** | 528.5 MB/s (512–544) | +14.8% | **626.0 MB/s (618–643)** | 473.6 MB/s (446–528) | +32.2% | 2.91 / 3.35 ms |
| `naive` | **1859.4 MB/s (1691–1975)** | 597.5 MB/s (556–621) | +211.2% | **1765.8 MB/s (1610–1786)** | 718.0 MB/s (695–731) | +145.9% | 2.75 / 6.61 ms |
| `http` | **5163.3 MB/s (4592–5562)** | 4824.9 MB/s (4241–5201) | +7.0% | **5483.9 MB/s (5080–5664)** | 5100.5 MB/s (4456–5248) | +7.5% | 3.07 / 3.26 ms |
| `socks` | **4995.2 MB/s (3529–5406)** | 4461.3 MB/s (4312–4913) | +12.0% | **5570.8 MB/s (5197–5679)** | 5369.8 MB/s (5139–5524) | +3.7% | 2.57 / 4.44 ms |
| `shadowtls` | **2792.9 MB/s (2584–3027)** | 434.4 MB/s (418–441) | +543.0% | **3425.6 MB/s (3230–3554)** | 720.5 MB/s (669–737) | +375.4% | 3.28 / 32.21 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2447.4 MB/s (2350–2694) | 1184.9 MB/s (1141–1217) | +106.5% | 2995.4 MB/s (2737–3097) | 2398.7 MB/s (2128–2644) | +24.9% |
| `ss-chacha20` | 1392.8 MB/s (1279–1442) | 833.5 MB/s (793–916) | +67.1% | 1715.9 MB/s (1588–1723) | 1643.2 MB/s (1596–1681) | +4.4% |
| `ss-2022` | 3050.2 MB/s (2570–3198) | 1726.4 MB/s (1516–1761) | +76.7% | 3497.8 MB/s (3422–3587) | 2806.4 MB/s (2647–3052) | +24.6% |
| `ss-2022-multi` | 2692.6 MB/s (2413–2815) | N/A | N/A | 3169.0 MB/s (2774–3221) | N/A | N/A |
| `vless-plain` | 5091.9 MB/s (4106–5605) | 2719.0 MB/s (2583–2835) | +87.3% | 5574.2 MB/s (5209–5843) | 4279.2 MB/s (4021–4329) | +30.3% |
| `vless-tls-vision` | 2360.1 MB/s (2267–2490) | 1693.9 MB/s (1678–1991) | +39.3% | 2905.1 MB/s (2755–3118) | 2508.0 MB/s (2453–2719) | +15.8% |
| `vless-reality-vision` | 1413.5 MB/s (1366–2203) | N/A | N/A | 2420.6 MB/s (2229–2724) | N/A | N/A |
| `trojan-tls` | 2710.1 MB/s (2646–2798) | 1671.2 MB/s (1550–1812) | +62.2% | 3173.5 MB/s (3116–3323) | 2603.7 MB/s (2527–2710) | +21.9% |
| `hysteria2` | 779.2 MB/s (649–782) | 559.3 MB/s (536–597) | +39.3% | 728.1 MB/s (695–735) | 636.4 MB/s (616–686) | +14.4% |
| `snell-v6` | 2087.4 MB/s (1880–2242) | 1261.4 MB/s (1237–1370) | +65.5% | 2318.5 MB/s (1377–2594) | 2272.9 MB/s (2158–2335) | +2.0% |
| `vmess` | 1610.2 MB/s (1491–1954) | N/A | N/A | 2369.5 MB/s (1906–2427) | N/A | N/A |
| `anytls` | 1992.9 MB/s (1377–2605) | N/A | N/A | 2358.5 MB/s (2167–2467) | N/A | N/A |
| `tuic` | 606.7 MB/s (542–700) | N/A | N/A | 626.0 MB/s (618–643) | N/A | N/A |
| `naive` | 1859.4 MB/s (1691–1975) | N/A | N/A | 1765.8 MB/s (1610–1786) | N/A | N/A |
| `http` | 5163.3 MB/s (4592–5562) | N/A | N/A | 5483.9 MB/s (5080–5664) | N/A | N/A |
| `socks` | 4995.2 MB/s (3529–5406) | N/A | N/A | 5570.8 MB/s (5197–5679) | N/A | N/A |
| `shadowtls` | 2792.9 MB/s (2584–3027) | N/A | N/A | 3425.6 MB/s (3230–3554) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2447.4 MB/s (2350–2694) | 1681.1 MB/s (1603–1731) | +45.6% | 2995.4 MB/s (2737–3097) | 2700.8 MB/s (2560–2729) | +10.9% | 2.36 / 2.49 ms |
| `ss-chacha20` | 1392.8 MB/s (1279–1442) | 971.2 MB/s (946–1003) | +43.4% | 1715.9 MB/s (1588–1723) | 1664.9 MB/s (1599–1689) | +3.1% | 2.68 / 2.82 ms |
| `ss-2022` | 3050.2 MB/s (2570–3198) | 2473.8 MB/s (2356–2565) | +23.3% | 3497.8 MB/s (3422–3587) | 3188.5 MB/s (2965–3251) | +9.7% | 2.50 / 2.85 ms |
| `ss-2022-multi` | 2692.6 MB/s (2413–2815) | 2141.4 MB/s (1847–2251) | +25.7% | 3169.0 MB/s (2774–3221) | 2973.1 MB/s (2900–3162) | +6.6% | 2.27 / 4.54 ms |
| `vless-plain` | 5091.9 MB/s (4106–5605) | 2357.8 MB/s (2091–2412) | +116.0% | 5574.2 MB/s (5209–5843) | 3645.4 MB/s (3579–4078) | +52.9% | 2.63 / 2.10 ms |
| `vless-tls-vision` | 2360.1 MB/s (2267–2490) | 1548.9 MB/s (1525–1657) | +52.4% | 2905.1 MB/s (2755–3118) | 2393.6 MB/s (2277–2600) | +21.4% | 5.92 / 4.83 ms |
| `vless-reality-vision` | 1413.5 MB/s (1366–2203) | N/A | N/A | 2420.6 MB/s (2229–2724) | N/A | N/A | 6.81 / N/A ms |
| `trojan-tls` | 2710.1 MB/s (2646–2798) | 2051.9 MB/s (1983–2141) | +32.1% | 3173.5 MB/s (3116–3323) | 2705.0 MB/s (2630–2862) | +17.3% | 5.64 / 5.63 ms |
| `hysteria2` | 779.2 MB/s (649–782) | 687.5 MB/s (589–713) | +13.3% | 728.1 MB/s (695–735) | 643.9 MB/s (621–669) | +13.1% | 2.51 / 2.81 ms |
| `snell-v6` | 2087.4 MB/s (1880–2242) | 1782.6 MB/s (1744–1886) | +17.1% | 2318.5 MB/s (1377–2594) | 2376.4 MB/s (2282–2524) | -2.4% | 2.80 / 5.36 ms |
| `vmess` | 1610.2 MB/s (1491–1954) | N/A | N/A | 2369.5 MB/s (1906–2427) | N/A | N/A | 3.06 / N/A ms |
| `anytls` | 1992.9 MB/s (1377–2605) | N/A | N/A | 2358.5 MB/s (2167–2467) | N/A | N/A | 3.37 / N/A ms |
| `tuic` | 606.7 MB/s (542–700) | N/A | N/A | 626.0 MB/s (618–643) | N/A | N/A | 2.91 / N/A ms |
| `naive` | 1859.4 MB/s (1691–1975) | N/A | N/A | 1765.8 MB/s (1610–1786) | N/A | N/A | 2.75 / N/A ms |
| `http` | 5163.3 MB/s (4592–5562) | N/A | N/A | 5483.9 MB/s (5080–5664) | N/A | N/A | 3.07 / N/A ms |
| `socks` | 4995.2 MB/s (3529–5406) | N/A | N/A | 5570.8 MB/s (5197–5679) | N/A | N/A | 2.57 / N/A ms |
| `shadowtls` | 2792.9 MB/s (2584–3027) | N/A | N/A | 3425.6 MB/s (3230–3554) | N/A | N/A | 3.28 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2447.4 MB/s (2350–2694) | 865.8 MB/s (790–940) | +182.7% | 2995.4 MB/s (2737–3097) | 1585.4 MB/s (1342–1894) | +88.9% | 2.36 / 3.30 ms |
| `ss-chacha20` | 1392.8 MB/s (1279–1442) | 728.5 MB/s (711–764) | +91.2% | 1715.9 MB/s (1588–1723) | 1304.4 MB/s (1120–1454) | +31.5% | 2.68 / 2.94 ms |
| `ss-2022` | 3050.2 MB/s (2570–3198) | 1575.9 MB/s (1503–1636) | +93.6% | 3497.8 MB/s (3422–3587) | 2361.3 MB/s (2051–2629) | +48.1% | 2.50 / 3.59 ms |
| `ss-2022-multi` | 2692.6 MB/s (2413–2815) | 1470.3 MB/s (1391–1542) | +83.1% | 3169.0 MB/s (2774–3221) | 2135.6 MB/s (1896–2401) | +48.4% | 2.27 / 5.91 ms |
| `vless-plain` | 5091.9 MB/s (4106–5605) | 4272.3 MB/s (3803–4769) | +19.2% | 5574.2 MB/s (5209–5843) | 4842.3 MB/s (4678–4941) | +15.1% | 2.63 / 4.17 ms |
| `vless-tls-vision` | 2360.1 MB/s (2267–2490) | 889.2 MB/s (855–1000) | +165.4% | 2905.1 MB/s (2755–3118) | 1571.7 MB/s (1429–1668) | +84.8% | 5.92 / 6.31 ms |
| `vless-reality-vision` | 1413.5 MB/s (1366–2203) | N/A | N/A | 2420.6 MB/s (2229–2724) | N/A | N/A | 6.81 / N/A ms |
| `trojan-tls` | 2710.1 MB/s (2646–2798) | 930.3 MB/s (838–979) | +191.3% | 3173.5 MB/s (3116–3323) | 1706.7 MB/s (1374–1872) | +85.9% | 5.64 / 5.34 ms |
| `hysteria2` | 779.2 MB/s (649–782) | 499.4 MB/s (470–514) | +56.0% | 728.1 MB/s (695–735) | 458.5 MB/s (444–464) | +58.8% | 2.51 / 2.90 ms |
| `snell-v6` | 2087.4 MB/s (1880–2242) | 808.7 MB/s (666–859) | +158.1% | 2318.5 MB/s (1377–2594) | 1481.0 MB/s (1200–1504) | +56.6% | 2.80 / 3.35 ms |
| `vmess` | 1610.2 MB/s (1491–1954) | 728.6 MB/s (691–819) | +121.0% | 2369.5 MB/s (1906–2427) | 1479.8 MB/s (1214–1538) | +60.1% | 3.06 / 3.04 ms |
| `anytls` | 1992.9 MB/s (1377–2605) | 1496.7 MB/s (1422–1794) | +33.2% | 2358.5 MB/s (2167–2467) | 2045.3 MB/s (1895–2397) | +15.3% | 3.37 / 4.60 ms |
| `tuic` | 606.7 MB/s (542–700) | 424.2 MB/s (413–440) | +43.0% | 626.0 MB/s (618–643) | 421.0 MB/s (408–463) | +48.7% | 2.91 / 2.74 ms |
| `naive` | 1859.4 MB/s (1691–1975) | N/A | N/A | 1765.8 MB/s (1610–1786) | N/A | N/A | 2.75 / N/A ms |
| `http` | 5163.3 MB/s (4592–5562) | 4524.2 MB/s (4143–5048) | +14.1% | 5483.9 MB/s (5080–5664) | 5390.2 MB/s (4923–5542) | +1.7% | 3.07 / 3.27 ms |
| `socks` | 4995.2 MB/s (3529–5406) | 944.4 MB/s (845–972) | +428.9% | 5570.8 MB/s (5197–5679) | 3381.4 MB/s (1814–5490) | +64.7% | 2.57 / 2.91 ms |
| `shadowtls` | 2792.9 MB/s (2584–3027) | 579.4 MB/s (546–600) | +382.1% | 3425.6 MB/s (3230–3554) | 929.5 MB/s (838–954) | +268.5% | 3.28 / 26.84 ms |
