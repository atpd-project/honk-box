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
| `ss-aes256` | **1937.0 MB/s (1768–2192)** | 587.6 MB/s (572–632) | +229.7% | **2507.8 MB/s (2322–2706)** | 1084.3 MB/s (1027–1115) | +131.3% | 3.28 / 4.37 ms |
| `ss-chacha20` | **1189.3 MB/s (1063–1277)** | 556.4 MB/s (529–575) | +113.7% | **1479.0 MB/s (1432–1611)** | 940.3 MB/s (879–955) | +57.3% | 3.26 / 4.37 ms |
| `ss-2022` | **2037.8 MB/s (1832–2245)** | 1256.9 MB/s (1158–1310) | +62.1% | **2749.2 MB/s (2549–2801)** | 1650.2 MB/s (1581–1734) | +66.6% | 3.27 / 4.23 ms |
| `ss-2022-multi` | **2179.4 MB/s (1870–2326)** | 1231.0 MB/s (1128–1332) | +77.0% | **2764.0 MB/s (2564–2824)** | 1736.8 MB/s (1562–1817) | +59.1% | 3.37 / 4.10 ms |
| `vless-plain` | **4243.4 MB/s (4167–4445)** | 2749.1 MB/s (2415–2780) | +54.4% | **4934.8 MB/s (4924–5156)** | 3058.7 MB/s (2914–3375) | +61.3% | 3.42 / 5.90 ms |
| `vless-tls-vision` | **1781.0 MB/s (1744–1885)** | 716.0 MB/s (694–768) | +148.8% | **2443.4 MB/s (2421–2515)** | 1153.7 MB/s (973–1205) | +111.8% | 7.08 / 14.80 ms |
| `vless-reality-vision` | **1767.7 MB/s (1729–1860)** | 708.1 MB/s (652–784) | +149.6% | **2371.3 MB/s (2279–2568)** | 1074.1 MB/s (1052–1107) | +120.8% | 10.87 / 31.77 ms |
| `trojan-tls` | **1999.3 MB/s (1949–2188)** | 754.6 MB/s (723–796) | +164.9% | **2691.4 MB/s (2548–2751)** | 1081.8 MB/s (1063–1206) | +148.8% | 6.96 / 14.84 ms |
| `hysteria2` | **509.3 MB/s (474–569)** | 405.1 MB/s (395–417) | +25.7% | **545.5 MB/s (532–557)** | 374.4 MB/s (368–385) | +45.7% | 3.04 / 3.44 ms |
| `snell-v6` | **1561.9 MB/s (1532–1721)** | 496.0 MB/s (463–536) | +214.9% | **2439.6 MB/s (2334–2497)** | 937.6 MB/s (913–984) | +160.2% | 3.62 / 5.60 ms |
| `vmess` | **1493.2 MB/s (1148–1498)** | 633.5 MB/s (593–674) | +135.7% | **1983.3 MB/s (1923–2015)** | 1078.2 MB/s (1043–1148) | +83.9% | 3.66 / 5.31 ms |
| `anytls` | **1442.8 MB/s (970–1745)** | 871.3 MB/s (854–1007) | +65.6% | **2086.5 MB/s (1794–2205)** | 1437.4 MB/s (1398–1497) | +45.2% | 3.27 / 8.35 ms |
| `tuic` | **434.0 MB/s (391–442)** | 420.8 MB/s (311–436) | +3.1% | **473.2 MB/s (447–477)** | 379.4 MB/s (289–414) | +24.7% | 3.21 / 3.35 ms |
| `naive` | **1269.1 MB/s (1046–1330)** | 460.7 MB/s (430–470) | +175.5% | **1345.5 MB/s (1337–1355)** | 561.8 MB/s (553–566) | +139.5% | 3.66 / 6.96 ms |
| `http` | **4236.8 MB/s (3942–4408)** | 4244.6 MB/s (4045–4285) | -0.2% | **5016.1 MB/s (4627–5153)** | 2185.0 MB/s (1949–2817) | +129.6% | 3.20 / 5.05 ms |
| `socks` | **4212.8 MB/s (3945–4380)** | 4193.8 MB/s (4010–4309) | +0.5% | **5125.3 MB/s (4209–5261)** | 2115.0 MB/s (2028–2236) | +142.3% | 4.40 / 4.92 ms |
| `shadowtls` | **2158.2 MB/s (1893–2188)** | 335.4 MB/s (331–340) | +543.5% | **2616.7 MB/s (2439–2736)** | 579.6 MB/s (556–592) | +351.5% | 3.75 / 27.45 ms |
| `shadowtls-ss2022` | **2157.6 MB/s (1875–2269)** | 462.7 MB/s (458–472) | +366.3% | **2695.3 MB/s (2622–2868)** | 808.0 MB/s (779–815) | +233.6% | 2.77 / 20.38 ms |
| `shadowtls-snell-v6` | **1733.2 MB/s (1545–1774)** | 374.0 MB/s (358–398) | +363.4% | **2434.2 MB/s (2339–2476)** | 675.2 MB/s (658–721) | +260.5% | 2.83 / 28.29 ms |
| `shadowtls-vless-plain` | **4268.4 MB/s (3781–4375)** | 573.3 MB/s (557–597) | +644.6% | **5073.5 MB/s (4697–5248)** | 988.4 MB/s (964–1089) | +413.3% | 3.76 / 22.09 ms |
| `shadowtls-vmess` | **1433.8 MB/s (1148–1533)** | 382.6 MB/s (351–405) | +274.7% | **1966.7 MB/s (1839–2002)** | 608.8 MB/s (590–630) | +223.0% | 4.08 / 27.93 ms |
| `shadowtls-trojan` | **1818.0 MB/s (1780–2028)** | 431.3 MB/s (388–444) | +321.6% | **2724.7 MB/s (2519–2811)** | 685.5 MB/s (676–706) | +297.5% | 4.51 / 29.90 ms |
| `trusttunnel-h2` | **1087.9 MB/s (1047–1138)** | - | - | **1769.4 MB/s (1695–1885)** | - | - | 3.15 / - ms |
| `trusttunnel-h3` | **468.6 MB/s (410–480)** | - | - | **844.1 MB/s (821–851)** | - | - | 3.31 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1937.0 MB/s (1768–2192) | 1052.8 MB/s (760–1065) | +84.0% | 2507.8 MB/s (2322–2706) | 1869.2 MB/s (1783–2026) | +34.2% |
| `ss-chacha20` | 1189.3 MB/s (1063–1277) | 650.4 MB/s (591–796) | +82.9% | 1479.0 MB/s (1432–1611) | 1336.7 MB/s (1303–1378) | +10.6% |
| `ss-2022` | 2037.8 MB/s (1832–2245) | 1302.1 MB/s (1121–1335) | +56.5% | 2749.2 MB/s (2549–2801) | 2489.8 MB/s (2296–2561) | +10.4% |
| `ss-2022-multi` | 2179.4 MB/s (1870–2326) | N/A | N/A | 2764.0 MB/s (2564–2824) | N/A | N/A |
| `vless-plain` | 4243.4 MB/s (4167–4445) | 2647.3 MB/s (2616–3284) | +60.3% | 4934.8 MB/s (4924–5156) | 4392.9 MB/s (4027–4469) | +12.3% |
| `vless-tls-vision` | 1781.0 MB/s (1744–1885) | 1379.0 MB/s (1276–1538) | +29.1% | 2443.4 MB/s (2421–2515) | 2178.4 MB/s (2156–2182) | +12.2% |
| `vless-reality-vision` | 1767.7 MB/s (1729–1860) | 1273.4 MB/s (1166–1331) | +38.8% | 2371.3 MB/s (2279–2568) | 1902.4 MB/s (1866–1962) | +24.6% |
| `trojan-tls` | 1999.3 MB/s (1949–2188) | 1312.4 MB/s (1225–1461) | +52.3% | 2691.4 MB/s (2548–2751) | 2403.4 MB/s (2319–2440) | +12.0% |
| `hysteria2` | 509.3 MB/s (474–569) | 408.1 MB/s (390–436) | +24.8% | 545.5 MB/s (532–557) | 478.6 MB/s (469–491) | +14.0% |
| `snell-v6` | 1561.9 MB/s (1532–1721) | 990.3 MB/s (974–1061) | +57.7% | 2439.6 MB/s (2334–2497) | 2013.1 MB/s (1984–2031) | +21.2% |
| `vmess` | 1493.2 MB/s (1148–1498) | N/A | N/A | 1983.3 MB/s (1923–2015) | N/A | N/A |
| `anytls` | 1442.8 MB/s (970–1745) | N/A | N/A | 2086.5 MB/s (1794–2205) | N/A | N/A |
| `tuic` | 434.0 MB/s (391–442) | N/A | N/A | 473.2 MB/s (447–477) | N/A | N/A |
| `naive` | 1269.1 MB/s (1046–1330) | N/A | N/A | 1345.5 MB/s (1337–1355) | N/A | N/A |
| `http` | 4236.8 MB/s (3942–4408) | N/A | N/A | 5016.1 MB/s (4627–5153) | N/A | N/A |
| `socks` | 4212.8 MB/s (3945–4380) | N/A | N/A | 5125.3 MB/s (4209–5261) | N/A | N/A |
| `shadowtls` | 2158.2 MB/s (1893–2188) | N/A | N/A | 2616.7 MB/s (2439–2736) | N/A | N/A |
| `shadowtls-ss2022` | 2157.6 MB/s (1875–2269) | N/A | N/A | 2695.3 MB/s (2622–2868) | N/A | N/A |
| `shadowtls-snell-v6` | 1733.2 MB/s (1545–1774) | N/A | N/A | 2434.2 MB/s (2339–2476) | N/A | N/A |
| `shadowtls-vless-plain` | 4268.4 MB/s (3781–4375) | N/A | N/A | 5073.5 MB/s (4697–5248) | N/A | N/A |
| `shadowtls-vmess` | 1433.8 MB/s (1148–1533) | N/A | N/A | 1966.7 MB/s (1839–2002) | N/A | N/A |
| `shadowtls-trojan` | 1818.0 MB/s (1780–2028) | N/A | N/A | 2724.7 MB/s (2519–2811) | N/A | N/A |
| `trusttunnel-h2` | 1087.9 MB/s (1047–1138) | N/A | N/A | 1769.4 MB/s (1695–1885) | N/A | N/A |
| `trusttunnel-h3` | 468.6 MB/s (410–480) | N/A | N/A | 844.1 MB/s (821–851) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1087.9 MB/s (1047–1138) | 477.9 MB/s (433–522) | +127.6% | 1769.4 MB/s (1695–1885) | 602.4 MB/s (571–618) | +193.7% | 3.15 / 3.59 ms | 0.594 / 3.250 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1937.0 MB/s (1768–2192) | 1297.7 MB/s (1203–1324) | +49.3% | 2507.8 MB/s (2322–2706) | 2130.3 MB/s (2051–2231) | +17.7% | 3.28 / 4.09 ms |
| `ss-chacha20` | 1189.3 MB/s (1063–1277) | 921.9 MB/s (913–967) | +29.0% | 1479.0 MB/s (1432–1611) | 1373.5 MB/s (1346–1392) | +7.7% | 3.26 / 3.17 ms |
| `ss-2022` | 2037.8 MB/s (1832–2245) | 1935.9 MB/s (1881–1962) | +5.3% | 2749.2 MB/s (2549–2801) | 2494.5 MB/s (2455–2598) | +10.2% | 3.27 / 3.62 ms |
| `ss-2022-multi` | 2179.4 MB/s (1870–2326) | 1872.6 MB/s (1623–1894) | +16.4% | 2764.0 MB/s (2564–2824) | 2476.6 MB/s (2455–2700) | +11.6% | 3.37 / 3.35 ms |
| `vless-plain` | 4243.4 MB/s (4167–4445) | 2141.9 MB/s (1824–2167) | +98.1% | 4934.8 MB/s (4924–5156) | 3429.6 MB/s (3202–3503) | +43.9% | 3.42 / 3.98 ms |
| `vless-tls-vision` | 1781.0 MB/s (1744–1885) | 1293.7 MB/s (1232–1379) | +37.7% | 2443.4 MB/s (2421–2515) | 2022.2 MB/s (1880–2079) | +20.8% | 7.08 / 7.00 ms |
| `vless-reality-vision` | 1767.7 MB/s (1729–1860) | N/A | N/A | 2371.3 MB/s (2279–2568) | N/A | N/A | 10.87 / N/A ms |
| `trojan-tls` | 1999.3 MB/s (1949–2188) | 1639.6 MB/s (1593–1719) | +21.9% | 2691.4 MB/s (2548–2751) | 2330.0 MB/s (2220–2468) | +15.5% | 6.96 / 7.94 ms |
| `hysteria2` | 509.3 MB/s (474–569) | 537.9 MB/s (481–542) | -5.3% | 545.5 MB/s (532–557) | 520.0 MB/s (513–529) | +4.9% | 3.04 / 3.54 ms |
| `snell-v6` | 1561.9 MB/s (1532–1721) | 1344.6 MB/s (1163–1407) | +16.2% | 2439.6 MB/s (2334–2497) | 2069.6 MB/s (2006–2096) | +17.9% | 3.62 / 3.76 ms |
| `vmess` | 1493.2 MB/s (1148–1498) | N/A | N/A | 1983.3 MB/s (1923–2015) | N/A | N/A | 3.66 / N/A ms |
| `anytls` | 1442.8 MB/s (970–1745) | N/A | N/A | 2086.5 MB/s (1794–2205) | N/A | N/A | 3.27 / N/A ms |
| `tuic` | 434.0 MB/s (391–442) | N/A | N/A | 473.2 MB/s (447–477) | N/A | N/A | 3.21 / N/A ms |
| `naive` | 1269.1 MB/s (1046–1330) | N/A | N/A | 1345.5 MB/s (1337–1355) | N/A | N/A | 3.66 / N/A ms |
| `http` | 4236.8 MB/s (3942–4408) | N/A | N/A | 5016.1 MB/s (4627–5153) | N/A | N/A | 3.20 / N/A ms |
| `socks` | 4212.8 MB/s (3945–4380) | N/A | N/A | 5125.3 MB/s (4209–5261) | N/A | N/A | 4.40 / N/A ms |
| `shadowtls` | 2158.2 MB/s (1893–2188) | N/A | N/A | 2616.7 MB/s (2439–2736) | N/A | N/A | 3.75 / N/A ms |
| `shadowtls-ss2022` | 2157.6 MB/s (1875–2269) | N/A | N/A | 2695.3 MB/s (2622–2868) | N/A | N/A | 2.77 / N/A ms |
| `shadowtls-snell-v6` | 1733.2 MB/s (1545–1774) | N/A | N/A | 2434.2 MB/s (2339–2476) | N/A | N/A | 2.83 / N/A ms |
| `shadowtls-vless-plain` | 4268.4 MB/s (3781–4375) | N/A | N/A | 5073.5 MB/s (4697–5248) | N/A | N/A | 3.76 / N/A ms |
| `shadowtls-vmess` | 1433.8 MB/s (1148–1533) | N/A | N/A | 1966.7 MB/s (1839–2002) | N/A | N/A | 4.08 / N/A ms |
| `shadowtls-trojan` | 1818.0 MB/s (1780–2028) | N/A | N/A | 2724.7 MB/s (2519–2811) | N/A | N/A | 4.51 / N/A ms |
| `trusttunnel-h2` | 1087.9 MB/s (1047–1138) | N/A | N/A | 1769.4 MB/s (1695–1885) | N/A | N/A | 3.15 / N/A ms |
| `trusttunnel-h3` | 468.6 MB/s (410–480) | N/A | N/A | 844.1 MB/s (821–851) | N/A | N/A | 3.31 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1937.0 MB/s (1768–2192) | 667.7 MB/s (627–727) | +190.1% | 2507.8 MB/s (2322–2706) | 1395.6 MB/s (1282–1544) | +79.7% | 3.28 / 3.70 ms |
| `ss-chacha20` | 1189.3 MB/s (1063–1277) | 612.9 MB/s (588–663) | +94.1% | 1479.0 MB/s (1432–1611) | 1162.7 MB/s (1120–1167) | +27.2% | 3.26 / 3.37 ms |
| `ss-2022` | 2037.8 MB/s (1832–2245) | 1234.2 MB/s (1163–1322) | +65.1% | 2749.2 MB/s (2549–2801) | 2110.9 MB/s (1992–2237) | +30.2% | 3.27 / 3.76 ms |
| `ss-2022-multi` | 2179.4 MB/s (1870–2326) | 1218.9 MB/s (1161–1276) | +78.8% | 2764.0 MB/s (2564–2824) | 1947.2 MB/s (1796–2066) | +41.9% | 3.37 / 3.25 ms |
| `vless-plain` | 4243.4 MB/s (4167–4445) | 4106.9 MB/s (4083–4190) | +3.3% | 4934.8 MB/s (4924–5156) | 4661.9 MB/s (4388–4762) | +5.9% | 3.42 / 4.34 ms |
| `vless-tls-vision` | 1781.0 MB/s (1744–1885) | 717.9 MB/s (713–821) | +148.1% | 2443.4 MB/s (2421–2515) | 1484.8 MB/s (1442–1506) | +64.6% | 7.08 / 6.92 ms |
| `vless-reality-vision` | 1767.7 MB/s (1729–1860) | 739.8 MB/s (709–750) | +138.9% | 2371.3 MB/s (2279–2568) | 1438.5 MB/s (1371–1483) | +64.8% | 10.87 / 13.39 ms |
| `trojan-tls` | 1999.3 MB/s (1949–2188) | 739.4 MB/s (696–776) | +170.4% | 2691.4 MB/s (2548–2751) | 1482.9 MB/s (1368–1615) | +81.5% | 6.96 / 9.27 ms |
| `hysteria2` | 509.3 MB/s (474–569) | 414.4 MB/s (391–425) | +22.9% | 545.5 MB/s (532–557) | 372.0 MB/s (366–380) | +46.6% | 3.04 / 3.55 ms |
| `snell-v6` | 1561.9 MB/s (1532–1721) | 645.2 MB/s (601–711) | +142.1% | 2439.6 MB/s (2334–2497) | 1216.4 MB/s (1162–1377) | +100.6% | 3.62 / 4.03 ms |
| `vmess` | 1493.2 MB/s (1148–1498) | 596.2 MB/s (565–717) | +150.4% | 1983.3 MB/s (1923–2015) | 1269.9 MB/s (1214–1387) | +56.2% | 3.66 / 5.07 ms |
| `anytls` | 1442.8 MB/s (970–1745) | 1252.1 MB/s (1165–1312) | +15.2% | 2086.5 MB/s (1794–2205) | 1695.8 MB/s (1624–1740) | +23.0% | 3.27 / 4.14 ms |
| `tuic` | 434.0 MB/s (391–442) | 316.5 MB/s (310–320) | +37.1% | 473.2 MB/s (447–477) | 334.5 MB/s (317–345) | +41.4% | 3.21 / 4.40 ms |
| `naive` | 1269.1 MB/s (1046–1330) | **FAIL** | timed out | 1345.5 MB/s (1337–1355) | **FAIL** | — | 3.66 / FAIL |
| `http` | 4236.8 MB/s (3942–4408) | 4212.2 MB/s (3792–4550) | +0.6% | 5016.1 MB/s (4627–5153) | 4718.0 MB/s (4160–4980) | +6.3% | 3.20 / 3.85 ms |
| `socks` | 4212.8 MB/s (3945–4380) | 4032.4 MB/s (2582–4199) | +4.5% | 5125.3 MB/s (4209–5261) | 3904.6 MB/s (2589–5008) | +31.3% | 4.40 / 3.64 ms |
| `shadowtls` | 2158.2 MB/s (1893–2188) | 479.4 MB/s (473–486) | +350.1% | 2616.7 MB/s (2439–2736) | 792.9 MB/s (753–823) | +230.0% | 3.75 / 20.81 ms |
| `shadowtls-ss2022` | 2157.6 MB/s (1875–2269) | 616.4 MB/s (596–640) | +250.0% | 2695.3 MB/s (2622–2868) | 898.6 MB/s (878–945) | +200.0% | 2.77 / 18.52 ms |
| `shadowtls-snell-v6` | 1733.2 MB/s (1545–1774) | 453.7 MB/s (446–468) | +282.0% | 2434.2 MB/s (2339–2476) | 765.5 MB/s (756–785) | +218.0% | 2.83 / 23.14 ms |
| `shadowtls-vless-plain` | 4268.4 MB/s (3781–4375) | 545.2 MB/s (538–552) | +682.9% | 5073.5 MB/s (4697–5248) | 912.8 MB/s (893–959) | +455.8% | 3.76 / 24.58 ms |
| `shadowtls-vmess` | 1433.8 MB/s (1148–1533) | 455.5 MB/s (449–481) | +214.8% | 1966.7 MB/s (1839–2002) | 760.4 MB/s (728–823) | +158.6% | 4.08 / 22.29 ms |
| `shadowtls-trojan` | 1818.0 MB/s (1780–2028) | 464.8 MB/s (459–479) | +291.1% | 2724.7 MB/s (2519–2811) | 779.9 MB/s (743–802) | +249.4% | 4.51 / 31.08 ms |
| `trusttunnel-h2` | 1087.9 MB/s (1047–1138) | N/A | N/A | 1769.4 MB/s (1695–1885) | N/A | N/A | 3.15 / N/A ms |
| `trusttunnel-h3` | 468.6 MB/s (410–480) | N/A | N/A | 844.1 MB/s (821–851) | N/A | N/A | 3.31 / N/A ms |
