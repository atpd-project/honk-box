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
| `ss-aes256` | **2590.5 MB/s (2351–2614)** | 1301.7 MB/s (1274–1385) | +99.0% | **3053.1 MB/s (2808–3357)** | 1766.6 MB/s (1650–1794) | +72.8% | 2.32 / 3.64 ms |
| `ss-chacha20` | **1315.0 MB/s (1256–1338)** | 945.6 MB/s (883–968) | +39.1% | **1390.6 MB/s (1348–1526)** | 1330.1 MB/s (1190–1345) | +4.5% | 2.13 / 3.52 ms |
| `ss-2022` | **2105.1 MB/s (1597–2216)** | 1833.5 MB/s (1580–2000) | +14.8% | **2477.7 MB/s (2387–2630)** | 2431.7 MB/s (2174–2562) | +1.9% | 2.35 / 3.27 ms |
| `ss-2022-multi` | **2162.8 MB/s (1740–2189)** | 1813.7 MB/s (1504–1872) | +19.2% | **2727.9 MB/s (2561–2807)** | 2296.3 MB/s (2088–2434) | +18.8% | 2.07 / 3.27 ms |
| `vless-plain` | **5221.3 MB/s (4480–5393)** | 3070.1 MB/s (2898–3598) | +70.1% | **5952.4 MB/s (5445–6189)** | 4217.7 MB/s (3818–4538) | +41.1% | 2.35 / 3.03 ms |
| `vless-tls-vision` | **2131.3 MB/s (1995–2431)** | 1206.4 MB/s (1133–1431) | +76.7% | **2621.9 MB/s (2527–2705)** | 1783.4 MB/s (1668–1864) | +47.0% | 5.81 / 10.24 ms |
| `vless-reality-vision` | **1911.3 MB/s (1795–2108)** | 1115.7 MB/s (1095–1365) | +71.3% | **2732.2 MB/s (2550–2757)** | 1589.7 MB/s (1536–1621) | +71.9% | 7.44 / 27.50 ms |
| `trojan-tls` | **2234.9 MB/s (2076–2583)** | 1329.4 MB/s (1301–1343) | +68.1% | **3108.4 MB/s (2765–3174)** | 1881.1 MB/s (1833–1980) | +65.2% | 3.63 / 8.01 ms |
| `hysteria2` | **862.2 MB/s (732–935)** | 546.3 MB/s (534–575) | +57.8% | **842.9 MB/s (827–875)** | 484.3 MB/s (454–504) | +74.0% | 2.49 / 3.49 ms |
| `snell-v6` | **2034.2 MB/s (2026–2085)** | 996.4 MB/s (935–1053) | +104.2% | **2699.2 MB/s (2513–2715)** | 1541.8 MB/s (1490–1603) | +75.1% | 2.66 / 4.59 ms |
| `vmess` | **1811.3 MB/s (1520–1927)** | 1161.3 MB/s (1076–1289) | +56.0% | **2500.4 MB/s (2379–2640)** | 1888.6 MB/s (1797–2054) | +32.4% | 2.56 / 3.88 ms |
| `anytls` | **1477.8 MB/s (1047–2358)** | 1300.9 MB/s (1240–1373) | +13.6% | **2393.7 MB/s (2051–2462)** | 1974.9 MB/s (1834–2057) | +21.2% | 2.74 / 4.64 ms |
| `tuic` | **678.5 MB/s (654–735)** | 540.7 MB/s (520–557) | +25.5% | **687.5 MB/s (684–704)** | 491.3 MB/s (474–514) | +39.9% | 2.33 / 3.21 ms |
| `naive` | **1775.8 MB/s (1377–1807)** | 846.5 MB/s (833–896) | +109.8% | **1771.2 MB/s (1641–1858)** | 1074.9 MB/s (939–1129) | +64.8% | 2.55 / 3.87 ms |
| `http` | **5061.7 MB/s (4714–5846)** | 4754.6 MB/s (4232–4865) | +6.5% | **6235.0 MB/s (5560–6354)** | 6062.9 MB/s (5544–6377) | +2.8% | 2.33 / 2.76 ms |
| `socks` | **4805.8 MB/s (4597–5014)** | 4348.1 MB/s (3909–4968) | +10.5% | **5937.4 MB/s (5809–6347)** | 5864.9 MB/s (5575–6160) | +1.2% | 2.44 / 3.04 ms |
| `shadowtls` | **2304.7 MB/s (2097–2436)** | 596.4 MB/s (501–619) | +286.5% | **3120.2 MB/s (2781–3205)** | 825.2 MB/s (812–868) | +278.1% | 2.59 / 17.19 ms |
| `shadowtls-ss2022` | **2177.6 MB/s (1736–2202)** | 625.7 MB/s (579–711) | +248.0% | **2766.1 MB/s (2704–2787)** | 950.2 MB/s (889–981) | +191.1% | 2.39 / 19.88 ms |
| `shadowtls-snell-v6` | **2118.8 MB/s (1945–2371)** | 580.7 MB/s (501–641) | +264.9% | **2732.3 MB/s (2705–2799)** | 854.3 MB/s (771–879) | +219.8% | 3.12 / 19.02 ms |
| `shadowtls-vless-plain` | **4851.2 MB/s (4264–5190)** | 743.6 MB/s (693–889) | +552.4% | **5991.9 MB/s (5687–6521)** | 1127.0 MB/s (1093–1209) | +431.7% | 2.44 / 22.07 ms |
| `shadowtls-vmess` | **1884.3 MB/s (1551–2094)** | 600.9 MB/s (514–629) | +213.6% | **2535.0 MB/s (2462–2610)** | 846.4 MB/s (800–879) | +199.5% | 2.62 / 22.68 ms |
| `shadowtls-trojan` | **2490.9 MB/s (2243–2525)** | 550.1 MB/s (537–623) | +352.8% | **3114.1 MB/s (2980–3302)** | 940.4 MB/s (900–956) | +231.1% | 6.18 / 31.02 ms |
| `trusttunnel-h2` | **1705.1 MB/s (1568–1756)** | - | - | **2271.4 MB/s (2222–2365)** | - | - | 2.54 / - ms |
| `trusttunnel-h3` | **754.9 MB/s (615–778)** | - | - | **1098.2 MB/s (1032–1174)** | - | - | 2.87 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2590.5 MB/s (2351–2614) | 1380.9 MB/s (1353–1395) | +87.6% | 3053.1 MB/s (2808–3357) | 2540.4 MB/s (2460–2602) | +20.2% |
| `ss-chacha20` | 1315.0 MB/s (1256–1338) | 1009.1 MB/s (969–1041) | +30.3% | 1390.6 MB/s (1348–1526) | 1507.5 MB/s (1429–1531) | -7.8% |
| `ss-2022` | 2105.1 MB/s (1597–2216) | 1659.5 MB/s (1644–2129) | +26.9% | 2477.7 MB/s (2387–2630) | 2628.5 MB/s (2513–2704) | -5.7% |
| `ss-2022-multi` | 2162.8 MB/s (1740–2189) | N/A | N/A | 2727.9 MB/s (2561–2807) | N/A | N/A |
| `vless-plain` | 5221.3 MB/s (4480–5393) | 3835.4 MB/s (3440–3965) | +36.1% | 5952.4 MB/s (5445–6189) | 5301.5 MB/s (5001–6208) | +12.3% |
| `vless-tls-vision` | 2131.3 MB/s (1995–2431) | 1884.5 MB/s (1772–1939) | +13.1% | 2621.9 MB/s (2527–2705) | 2583.3 MB/s (2534–2678) | +1.5% |
| `vless-reality-vision` | 1911.3 MB/s (1795–2108) | 1476.7 MB/s (1389–1590) | +29.4% | 2732.2 MB/s (2550–2757) | 2311.3 MB/s (2097–2400) | +18.2% |
| `trojan-tls` | 2234.9 MB/s (2076–2583) | 1804.8 MB/s (1763–2196) | +23.8% | 3108.4 MB/s (2765–3174) | 2669.9 MB/s (2630–2726) | +16.4% |
| `hysteria2` | 862.2 MB/s (732–935) | 641.2 MB/s (634–651) | +34.5% | 842.9 MB/s (827–875) | 697.0 MB/s (685–701) | +20.9% |
| `snell-v6` | 2034.2 MB/s (2026–2085) | 1238.0 MB/s (1157–1328) | +64.3% | 2699.2 MB/s (2513–2715) | 2230.6 MB/s (1990–2310) | +21.0% |
| `vmess` | 1811.3 MB/s (1520–1927) | N/A | N/A | 2500.4 MB/s (2379–2640) | N/A | N/A |
| `anytls` | 1477.8 MB/s (1047–2358) | N/A | N/A | 2393.7 MB/s (2051–2462) | N/A | N/A |
| `tuic` | 678.5 MB/s (654–735) | N/A | N/A | 687.5 MB/s (684–704) | N/A | N/A |
| `naive` | 1775.8 MB/s (1377–1807) | N/A | N/A | 1771.2 MB/s (1641–1858) | N/A | N/A |
| `http` | 5061.7 MB/s (4714–5846) | N/A | N/A | 6235.0 MB/s (5560–6354) | N/A | N/A |
| `socks` | 4805.8 MB/s (4597–5014) | N/A | N/A | 5937.4 MB/s (5809–6347) | N/A | N/A |
| `shadowtls` | 2304.7 MB/s (2097–2436) | N/A | N/A | 3120.2 MB/s (2781–3205) | N/A | N/A |
| `shadowtls-ss2022` | 2177.6 MB/s (1736–2202) | N/A | N/A | 2766.1 MB/s (2704–2787) | N/A | N/A |
| `shadowtls-snell-v6` | 2118.8 MB/s (1945–2371) | N/A | N/A | 2732.3 MB/s (2705–2799) | N/A | N/A |
| `shadowtls-vless-plain` | 4851.2 MB/s (4264–5190) | N/A | N/A | 5991.9 MB/s (5687–6521) | N/A | N/A |
| `shadowtls-vmess` | 1884.3 MB/s (1551–2094) | N/A | N/A | 2535.0 MB/s (2462–2610) | N/A | N/A |
| `shadowtls-trojan` | 2490.9 MB/s (2243–2525) | N/A | N/A | 3114.1 MB/s (2980–3302) | N/A | N/A |
| `trusttunnel-h2` | 1705.1 MB/s (1568–1756) | N/A | N/A | 2271.4 MB/s (2222–2365) | N/A | N/A |
| `trusttunnel-h3` | 754.9 MB/s (615–778) | N/A | N/A | 1098.2 MB/s (1032–1174) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1705.1 MB/s (1568–1756) | 827.1 MB/s (784–865) | +106.2% | 2271.4 MB/s (2222–2365) | 996.8 MB/s (949–1004) | +127.9% | 2.54 / 2.46 ms | 0.531 / 1.938 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2590.5 MB/s (2351–2614) | 1788.0 MB/s (1629–2364) | +44.9% | 3053.1 MB/s (2808–3357) | 2793.5 MB/s (2675–2886) | +9.3% | 2.32 / 2.44 ms |
| `ss-chacha20` | 1315.0 MB/s (1256–1338) | 1096.2 MB/s (1070–1167) | +20.0% | 1390.6 MB/s (1348–1526) | 1544.5 MB/s (1331–1596) | -10.0% | 2.13 / 2.54 ms |
| `ss-2022` | 2105.1 MB/s (1597–2216) | 2288.4 MB/s (1964–2587) | -8.0% | 2477.7 MB/s (2387–2630) | 2862.5 MB/s (2739–2968) | -13.4% | 2.35 / 2.33 ms |
| `ss-2022-multi` | 2162.8 MB/s (1740–2189) | 2094.6 MB/s (1996–2293) | +3.3% | 2727.9 MB/s (2561–2807) | 3035.3 MB/s (2744–3296) | -10.1% | 2.07 / 2.44 ms |
| `vless-plain` | 5221.3 MB/s (4480–5393) | 3103.0 MB/s (2130–3276) | +68.3% | 5952.4 MB/s (5445–6189) | 4055.0 MB/s (3857–4187) | +46.8% | 2.35 / 2.50 ms |
| `vless-tls-vision` | 2131.3 MB/s (1995–2431) | 1733.1 MB/s (1673–1891) | +23.0% | 2621.9 MB/s (2527–2705) | 2589.0 MB/s (2564–2684) | +1.3% | 5.81 / 4.71 ms |
| `vless-reality-vision` | 1911.3 MB/s (1795–2108) | N/A | N/A | 2732.2 MB/s (2550–2757) | N/A | N/A | 7.44 / N/A ms |
| `trojan-tls` | 2234.9 MB/s (2076–2583) | 2041.6 MB/s (1905–2377) | +9.5% | 3108.4 MB/s (2765–3174) | 2713.7 MB/s (2575–2859) | +14.5% | 3.63 / 3.12 ms |
| `hysteria2` | 862.2 MB/s (732–935) | 817.2 MB/s (709–835) | +5.5% | 842.9 MB/s (827–875) | 804.8 MB/s (790–826) | +4.7% | 2.49 / 2.30 ms |
| `snell-v6` | 2034.2 MB/s (2026–2085) | 2107.7 MB/s (2051–2217) | -3.5% | 2699.2 MB/s (2513–2715) | 2388.8 MB/s (2365–2460) | +13.0% | 2.66 / 2.95 ms |
| `vmess` | 1811.3 MB/s (1520–1927) | N/A | N/A | 2500.4 MB/s (2379–2640) | N/A | N/A | 2.56 / N/A ms |
| `anytls` | 1477.8 MB/s (1047–2358) | N/A | N/A | 2393.7 MB/s (2051–2462) | N/A | N/A | 2.74 / N/A ms |
| `tuic` | 678.5 MB/s (654–735) | N/A | N/A | 687.5 MB/s (684–704) | N/A | N/A | 2.33 / N/A ms |
| `naive` | 1775.8 MB/s (1377–1807) | N/A | N/A | 1771.2 MB/s (1641–1858) | N/A | N/A | 2.55 / N/A ms |
| `http` | 5061.7 MB/s (4714–5846) | N/A | N/A | 6235.0 MB/s (5560–6354) | N/A | N/A | 2.33 / N/A ms |
| `socks` | 4805.8 MB/s (4597–5014) | N/A | N/A | 5937.4 MB/s (5809–6347) | N/A | N/A | 2.44 / N/A ms |
| `shadowtls` | 2304.7 MB/s (2097–2436) | N/A | N/A | 3120.2 MB/s (2781–3205) | N/A | N/A | 2.59 / N/A ms |
| `shadowtls-ss2022` | 2177.6 MB/s (1736–2202) | N/A | N/A | 2766.1 MB/s (2704–2787) | N/A | N/A | 2.39 / N/A ms |
| `shadowtls-snell-v6` | 2118.8 MB/s (1945–2371) | N/A | N/A | 2732.3 MB/s (2705–2799) | N/A | N/A | 3.12 / N/A ms |
| `shadowtls-vless-plain` | 4851.2 MB/s (4264–5190) | N/A | N/A | 5991.9 MB/s (5687–6521) | N/A | N/A | 2.44 / N/A ms |
| `shadowtls-vmess` | 1884.3 MB/s (1551–2094) | N/A | N/A | 2535.0 MB/s (2462–2610) | N/A | N/A | 2.62 / N/A ms |
| `shadowtls-trojan` | 2490.9 MB/s (2243–2525) | N/A | N/A | 3114.1 MB/s (2980–3302) | N/A | N/A | 6.18 / N/A ms |
| `trusttunnel-h2` | 1705.1 MB/s (1568–1756) | N/A | N/A | 2271.4 MB/s (2222–2365) | N/A | N/A | 2.54 / N/A ms |
| `trusttunnel-h3` | 754.9 MB/s (615–778) | N/A | N/A | 1098.2 MB/s (1032–1174) | N/A | N/A | 2.87 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2590.5 MB/s (2351–2614) | 1252.7 MB/s (1216–1368) | +106.8% | 3053.1 MB/s (2808–3357) | 2167.1 MB/s (2048–2347) | +40.9% | 2.32 / 2.63 ms |
| `ss-chacha20` | 1315.0 MB/s (1256–1338) | 935.0 MB/s (915–1028) | +40.6% | 1390.6 MB/s (1348–1526) | 1284.8 MB/s (1274–1383) | +8.2% | 2.13 / 2.96 ms |
| `ss-2022` | 2105.1 MB/s (1597–2216) | 1903.8 MB/s (1650–2209) | +10.6% | 2477.7 MB/s (2387–2630) | 2730.8 MB/s (2624–2887) | -9.3% | 2.35 / 2.97 ms |
| `ss-2022-multi` | 2162.8 MB/s (1740–2189) | 1671.6 MB/s (1556–1729) | +29.4% | 2727.9 MB/s (2561–2807) | 2854.5 MB/s (2801–2971) | -4.4% | 2.07 / 2.97 ms |
| `vless-plain` | 5221.3 MB/s (4480–5393) | 1871.7 MB/s (1720–1987) | +179.0% | 5952.4 MB/s (5445–6189) | 4479.0 MB/s (4386–5403) | +32.9% | 2.35 / 2.63 ms |
| `vless-tls-vision` | 2131.3 MB/s (1995–2431) | 1282.6 MB/s (1228–1433) | +66.2% | 2621.9 MB/s (2527–2705) | 2116.2 MB/s (1889–2157) | +23.9% | 5.81 / 8.44 ms |
| `vless-reality-vision` | 1911.3 MB/s (1795–2108) | N/A | N/A | 2732.2 MB/s (2550–2757) | N/A | N/A | 7.44 / N/A ms |
| `trojan-tls` | 2234.9 MB/s (2076–2583) | 1314.0 MB/s (1308–1396) | +70.1% | 3108.4 MB/s (2765–3174) | 2104.9 MB/s (2066–2178) | +47.7% | 3.63 / 7.66 ms |
| `hysteria2` | 862.2 MB/s (732–935) | 607.7 MB/s (580–613) | +41.9% | 842.9 MB/s (827–875) | 526.8 MB/s (518–541) | +60.0% | 2.49 / 2.91 ms |
| `snell-v6` | 2034.2 MB/s (2026–2085) | 1222.3 MB/s (1162–1376) | +66.4% | 2699.2 MB/s (2513–2715) | 1865.0 MB/s (1656–2011) | +44.7% | 2.66 / 3.42 ms |
| `vmess` | 1811.3 MB/s (1520–1927) | 1228.5 MB/s (1154–1253) | +47.4% | 2500.4 MB/s (2379–2640) | 1974.2 MB/s (1931–2189) | +26.7% | 2.56 / 2.69 ms |
| `anytls` | 1477.8 MB/s (1047–2358) | 1638.3 MB/s (1292–1709) | -9.8% | 2393.7 MB/s (2051–2462) | 2165.9 MB/s (1971–2296) | +10.5% | 2.74 / 5.26 ms |
| `tuic` | 678.5 MB/s (654–735) | 498.7 MB/s (482–529) | +36.0% | 687.5 MB/s (684–704) | 490.5 MB/s (479–499) | +40.2% | 2.33 / 2.77 ms |
| `naive` | 1775.8 MB/s (1377–1807) | N/A | N/A | 1771.2 MB/s (1641–1858) | N/A | N/A | 2.55 / N/A ms |
| `http` | 5061.7 MB/s (4714–5846) | 4581.1 MB/s (4358–5046) | +10.5% | 6235.0 MB/s (5560–6354) | 5854.0 MB/s (4467–6099) | +6.5% | 2.33 / 2.66 ms |
| `socks` | 4805.8 MB/s (4597–5014) | 1774.9 MB/s (1674–2031) | +170.8% | 5937.4 MB/s (5809–6347) | 3993.3 MB/s (3460–4358) | +48.7% | 2.44 / 3.09 ms |
| `shadowtls` | 2304.7 MB/s (2097–2436) | 683.9 MB/s (628–718) | +237.0% | 3120.2 MB/s (2781–3205) | 936.1 MB/s (923–971) | +233.3% | 2.59 / 21.28 ms |
| `shadowtls-ss2022` | 2177.6 MB/s (1736–2202) | 783.2 MB/s (731–829) | +178.0% | 2766.1 MB/s (2704–2787) | 996.2 MB/s (971–1039) | +177.7% | 2.39 / 19.85 ms |
| `shadowtls-snell-v6` | 2118.8 MB/s (1945–2371) | 629.8 MB/s (606–691) | +236.4% | 2732.3 MB/s (2705–2799) | 878.9 MB/s (863–916) | +210.9% | 3.12 / 22.61 ms |
| `shadowtls-vless-plain` | 4851.2 MB/s (4264–5190) | 805.0 MB/s (775–841) | +502.7% | 5991.9 MB/s (5687–6521) | 1116.4 MB/s (1084–1144) | +436.7% | 2.44 / 20.28 ms |
| `shadowtls-vmess` | 1884.3 MB/s (1551–2094) | 665.4 MB/s (640–702) | +183.2% | 2535.0 MB/s (2462–2610) | 930.1 MB/s (877–965) | +172.5% | 2.62 / 22.65 ms |
| `shadowtls-trojan` | 2490.9 MB/s (2243–2525) | 645.7 MB/s (628–664) | +285.8% | 3114.1 MB/s (2980–3302) | 944.4 MB/s (900–946) | +229.7% | 6.18 / 24.14 ms |
| `trusttunnel-h2` | 1705.1 MB/s (1568–1756) | N/A | N/A | 2271.4 MB/s (2222–2365) | N/A | N/A | 2.54 / N/A ms |
| `trusttunnel-h3` | 754.9 MB/s (615–778) | N/A | N/A | 1098.2 MB/s (1032–1174) | N/A | N/A | 2.87 / N/A ms |
