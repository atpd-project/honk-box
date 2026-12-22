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
| `ss-aes256` | **2458.5 MB/s (2178–2528)** | 1244.4 MB/s (1060–1316) | +97.6% | **3049.5 MB/s (2725–3076)** | 1821.8 MB/s (1730–1852) | +67.4% | 2.03 / 3.38 ms |
| `ss-chacha20` | **1257.6 MB/s (1227–1310)** | 749.3 MB/s (728–928) | +67.8% | **1450.5 MB/s (1384–1720)** | 1289.5 MB/s (1121–1296) | +12.5% | 2.32 / 2.92 ms |
| `ss-2022` | **2190.1 MB/s (1534–2226)** | 1728.6 MB/s (1484–1811) | +26.7% | **2552.4 MB/s (2468–2707)** | 2243.6 MB/s (2107–2367) | +13.8% | 2.60 / 3.57 ms |
| `ss-2022-multi` | **1781.4 MB/s (1670–2095)** | 1844.9 MB/s (1524–1940) | -3.4% | **2660.7 MB/s (2536–2746)** | 2300.8 MB/s (1870–2502) | +15.6% | 2.15 / 3.51 ms |
| `vless-plain` | **4778.6 MB/s (4443–5004)** | 3156.5 MB/s (2945–3418) | +51.4% | **5882.2 MB/s (5475–6392)** | 4105.9 MB/s (3847–4495) | +43.3% | 2.35 / 3.57 ms |
| `vless-tls-vision` | **2155.5 MB/s (1944–2345)** | 1403.1 MB/s (1249–1441) | +53.6% | **2794.6 MB/s (2679–2813)** | 1771.4 MB/s (1709–1848) | +57.8% | 6.70 / 9.45 ms |
| `vless-reality-vision` | **2225.3 MB/s (1851–2566)** | 1279.2 MB/s (1099–1326) | +74.0% | **2765.9 MB/s (2702–2895)** | 1635.3 MB/s (1584–1805) | +69.1% | 6.98 / 25.66 ms |
| `trojan-tls` | **2265.3 MB/s (2081–2392)** | 1324.0 MB/s (1251–1390) | +71.1% | **2904.0 MB/s (2802–2956)** | 1907.7 MB/s (1762–1940) | +52.2% | 5.89 / 10.84 ms |
| `hysteria2` | **795.2 MB/s (657–836)** | 536.9 MB/s (513–544) | +48.1% | **833.5 MB/s (813–839)** | 461.0 MB/s (447–488) | +80.8% | 2.16 / 2.67 ms |
| `snell-v6` | **2047.6 MB/s (2007–2197)** | 1053.5 MB/s (993–1101) | +94.4% | **2677.6 MB/s (2505–2788)** | 1468.6 MB/s (1347–1621) | +82.3% | 2.59 / 2.93 ms |
| `vmess` | **1839.6 MB/s (1615–2026)** | 1204.2 MB/s (1134–1376) | +52.8% | **2394.2 MB/s (2350–2435)** | 1847.0 MB/s (1755–1922) | +29.6% | 2.53 / 4.38 ms |
| `anytls` | **1375.8 MB/s (993–1938)** | 1363.5 MB/s (1276–1490) | +0.9% | **1763.7 MB/s (1565–1790)** | 2057.3 MB/s (1838–2170) | -14.3% | 2.57 / 6.08 ms |
| `tuic` | **696.4 MB/s (625–725)** | 541.6 MB/s (515–564) | +28.6% | **674.4 MB/s (648–689)** | 498.4 MB/s (465–501) | +35.3% | 2.81 / 2.91 ms |
| `naive` | **1643.8 MB/s (1360–1719)** | 840.4 MB/s (815–860) | +95.6% | **1750.6 MB/s (1735–1820)** | 971.2 MB/s (920–1104) | +80.3% | 2.75 / 5.64 ms |
| `http` | **5322.0 MB/s (4317–5682)** | 4721.2 MB/s (4152–4963) | +12.7% | **5620.7 MB/s (5331–5947)** | 5377.1 MB/s (4646–5607) | +4.5% | 2.23 / 3.40 ms |
| `socks` | **4604.6 MB/s (4439–5016)** | 4622.5 MB/s (4549–5028) | -0.4% | **5547.2 MB/s (5494–5998)** | 5539.9 MB/s (5246–5914) | +0.1% | 2.75 / 2.87 ms |
| `shadowtls` | **2453.7 MB/s (2280–2646)** | 558.7 MB/s (523–593) | +339.2% | **3101.6 MB/s (3052–3275)** | 820.7 MB/s (799–839) | +277.9% | 2.53 / 20.07 ms |
| `shadowtls-ss2022` | **2219.4 MB/s (2129–2293)** | 652.0 MB/s (581–755) | +240.4% | **2583.4 MB/s (2510–2805)** | 945.0 MB/s (930–1021) | +173.4% | 2.43 / 25.16 ms |
| `shadowtls-snell-v6` | **2329.6 MB/s (2024–2454)** | 556.9 MB/s (494–641) | +318.3% | **2661.3 MB/s (2612–2742)** | 861.8 MB/s (812–865) | +208.8% | 2.92 / 23.06 ms |
| `shadowtls-vless-plain` | **5227.1 MB/s (4524–5297)** | 764.7 MB/s (688–856) | +583.5% | **6167.1 MB/s (5826–6672)** | 1181.0 MB/s (1114–1187) | +422.2% | 2.28 / 21.31 ms |
| `shadowtls-vmess` | **1667.6 MB/s (1556–1799)** | 610.8 MB/s (551–615) | +173.0% | **2411.6 MB/s (2351–2614)** | 848.7 MB/s (785–879) | +184.1% | 2.62 / 22.08 ms |
| `shadowtls-trojan` | **2459.2 MB/s (2057–2532)** | 622.4 MB/s (584–726) | +295.1% | **2990.7 MB/s (2772–3120)** | 924.4 MB/s (887–947) | +223.5% | 5.02 / 29.21 ms |
| `trusttunnel-h2` | **1663.0 MB/s (1514–1718)** | - | - | **2275.4 MB/s (2043–2344)** | - | - | 2.37 / - ms |
| `trusttunnel-h3` | **721.8 MB/s (611–768)** | - | - | **1149.6 MB/s (1115–1157)** | - | - | 2.55 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2458.5 MB/s (2178–2528) | 1418.4 MB/s (1381–1551) | +73.3% | 3049.5 MB/s (2725–3076) | 2562.2 MB/s (2335–2624) | +19.0% |
| `ss-chacha20` | 1257.6 MB/s (1227–1310) | 912.9 MB/s (903–918) | +37.8% | 1450.5 MB/s (1384–1720) | 1483.0 MB/s (1481–1493) | -2.2% |
| `ss-2022` | 2190.1 MB/s (1534–2226) | 1872.8 MB/s (1639–2045) | +16.9% | 2552.4 MB/s (2468–2707) | 2565.5 MB/s (2507–2770) | -0.5% |
| `ss-2022-multi` | 1781.4 MB/s (1670–2095) | N/A | N/A | 2660.7 MB/s (2536–2746) | N/A | N/A |
| `vless-plain` | 4778.6 MB/s (4443–5004) | 3696.5 MB/s (3227–3876) | +29.3% | 5882.2 MB/s (5475–6392) | 5387.8 MB/s (5071–5653) | +9.2% |
| `vless-tls-vision` | 2155.5 MB/s (1944–2345) | 1750.1 MB/s (1573–2104) | +23.2% | 2794.6 MB/s (2679–2813) | 2554.6 MB/s (2366–2592) | +9.4% |
| `vless-reality-vision` | 2225.3 MB/s (1851–2566) | 1518.6 MB/s (1382–1625) | +46.5% | 2765.9 MB/s (2702–2895) | 2188.8 MB/s (2035–2265) | +26.4% |
| `trojan-tls` | 2265.3 MB/s (2081–2392) | 1991.6 MB/s (1813–2122) | +13.7% | 2904.0 MB/s (2802–2956) | 2792.1 MB/s (2646–2816) | +4.0% |
| `hysteria2` | 795.2 MB/s (657–836) | 628.5 MB/s (602–643) | +26.5% | 833.5 MB/s (813–839) | 675.0 MB/s (656–684) | +23.5% |
| `snell-v6` | 2047.6 MB/s (2007–2197) | 1285.8 MB/s (1275–1308) | +59.2% | 2677.6 MB/s (2505–2788) | 2136.6 MB/s (2048–2332) | +25.3% |
| `vmess` | 1839.6 MB/s (1615–2026) | N/A | N/A | 2394.2 MB/s (2350–2435) | N/A | N/A |
| `anytls` | 1375.8 MB/s (993–1938) | N/A | N/A | 1763.7 MB/s (1565–1790) | N/A | N/A |
| `tuic` | 696.4 MB/s (625–725) | N/A | N/A | 674.4 MB/s (648–689) | N/A | N/A |
| `naive` | 1643.8 MB/s (1360–1719) | N/A | N/A | 1750.6 MB/s (1735–1820) | N/A | N/A |
| `http` | 5322.0 MB/s (4317–5682) | N/A | N/A | 5620.7 MB/s (5331–5947) | N/A | N/A |
| `socks` | 4604.6 MB/s (4439–5016) | N/A | N/A | 5547.2 MB/s (5494–5998) | N/A | N/A |
| `shadowtls` | 2453.7 MB/s (2280–2646) | N/A | N/A | 3101.6 MB/s (3052–3275) | N/A | N/A |
| `shadowtls-ss2022` | 2219.4 MB/s (2129–2293) | N/A | N/A | 2583.4 MB/s (2510–2805) | N/A | N/A |
| `shadowtls-snell-v6` | 2329.6 MB/s (2024–2454) | N/A | N/A | 2661.3 MB/s (2612–2742) | N/A | N/A |
| `shadowtls-vless-plain` | 5227.1 MB/s (4524–5297) | N/A | N/A | 6167.1 MB/s (5826–6672) | N/A | N/A |
| `shadowtls-vmess` | 1667.6 MB/s (1556–1799) | N/A | N/A | 2411.6 MB/s (2351–2614) | N/A | N/A |
| `shadowtls-trojan` | 2459.2 MB/s (2057–2532) | N/A | N/A | 2990.7 MB/s (2772–3120) | N/A | N/A |
| `trusttunnel-h2` | 1663.0 MB/s (1514–1718) | N/A | N/A | 2275.4 MB/s (2043–2344) | N/A | N/A |
| `trusttunnel-h3` | 721.8 MB/s (611–768) | N/A | N/A | 1149.6 MB/s (1115–1157) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1663.0 MB/s (1514–1718) | 853.9 MB/s (727–932) | +94.7% | 2275.4 MB/s (2043–2344) | 888.9 MB/s (816–931) | +156.0% | 2.37 / 2.96 ms | 0.500 / 1.906 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2458.5 MB/s (2178–2528) | 2149.5 MB/s (2032–2353) | +14.4% | 3049.5 MB/s (2725–3076) | 2740.5 MB/s (2642–2842) | +11.3% | 2.03 / 2.52 ms |
| `ss-chacha20` | 1257.6 MB/s (1227–1310) | 1155.2 MB/s (1073–1187) | +8.9% | 1450.5 MB/s (1384–1720) | 1479.6 MB/s (1407–1487) | -2.0% | 2.32 / 2.76 ms |
| `ss-2022` | 2190.1 MB/s (1534–2226) | 2075.7 MB/s (2001–2388) | +5.5% | 2552.4 MB/s (2468–2707) | 3050.3 MB/s (2987–3154) | -16.3% | 2.60 / 2.44 ms |
| `ss-2022-multi` | 1781.4 MB/s (1670–2095) | 2184.5 MB/s (1926–2291) | -18.5% | 2660.7 MB/s (2536–2746) | 3078.5 MB/s (2772–3146) | -13.6% | 2.15 / 2.45 ms |
| `vless-plain` | 4778.6 MB/s (4443–5004) | 3000.7 MB/s (2458–3463) | +59.3% | 5882.2 MB/s (5475–6392) | 4019.8 MB/s (3983–4136) | +46.3% | 2.35 / 2.54 ms |
| `vless-tls-vision` | 2155.5 MB/s (1944–2345) | 1773.0 MB/s (1622–1801) | +21.6% | 2794.6 MB/s (2679–2813) | 2567.1 MB/s (2363–2665) | +8.9% | 6.70 / 6.59 ms |
| `vless-reality-vision` | 2225.3 MB/s (1851–2566) | N/A | N/A | 2765.9 MB/s (2702–2895) | N/A | N/A | 6.98 / N/A ms |
| `trojan-tls` | 2265.3 MB/s (2081–2392) | 2319.7 MB/s (1982–2394) | -2.3% | 2904.0 MB/s (2802–2956) | 2747.3 MB/s (2649–2831) | +5.7% | 5.89 / 4.92 ms |
| `hysteria2` | 795.2 MB/s (657–836) | 820.2 MB/s (757–865) | -3.0% | 833.5 MB/s (813–839) | 841.8 MB/s (801–862) | -1.0% | 2.16 / 2.50 ms |
| `snell-v6` | 2047.6 MB/s (2007–2197) | 2046.5 MB/s (1520–2249) | +0.1% | 2677.6 MB/s (2505–2788) | 2497.4 MB/s (2148–2617) | +7.2% | 2.59 / 2.84 ms |
| `vmess` | 1839.6 MB/s (1615–2026) | N/A | N/A | 2394.2 MB/s (2350–2435) | N/A | N/A | 2.53 / N/A ms |
| `anytls` | 1375.8 MB/s (993–1938) | N/A | N/A | 1763.7 MB/s (1565–1790) | N/A | N/A | 2.57 / N/A ms |
| `tuic` | 696.4 MB/s (625–725) | N/A | N/A | 674.4 MB/s (648–689) | N/A | N/A | 2.81 / N/A ms |
| `naive` | 1643.8 MB/s (1360–1719) | N/A | N/A | 1750.6 MB/s (1735–1820) | N/A | N/A | 2.75 / N/A ms |
| `http` | 5322.0 MB/s (4317–5682) | N/A | N/A | 5620.7 MB/s (5331–5947) | N/A | N/A | 2.23 / N/A ms |
| `socks` | 4604.6 MB/s (4439–5016) | N/A | N/A | 5547.2 MB/s (5494–5998) | N/A | N/A | 2.75 / N/A ms |
| `shadowtls` | 2453.7 MB/s (2280–2646) | N/A | N/A | 3101.6 MB/s (3052–3275) | N/A | N/A | 2.53 / N/A ms |
| `shadowtls-ss2022` | 2219.4 MB/s (2129–2293) | N/A | N/A | 2583.4 MB/s (2510–2805) | N/A | N/A | 2.43 / N/A ms |
| `shadowtls-snell-v6` | 2329.6 MB/s (2024–2454) | N/A | N/A | 2661.3 MB/s (2612–2742) | N/A | N/A | 2.92 / N/A ms |
| `shadowtls-vless-plain` | 5227.1 MB/s (4524–5297) | N/A | N/A | 6167.1 MB/s (5826–6672) | N/A | N/A | 2.28 / N/A ms |
| `shadowtls-vmess` | 1667.6 MB/s (1556–1799) | N/A | N/A | 2411.6 MB/s (2351–2614) | N/A | N/A | 2.62 / N/A ms |
| `shadowtls-trojan` | 2459.2 MB/s (2057–2532) | N/A | N/A | 2990.7 MB/s (2772–3120) | N/A | N/A | 5.02 / N/A ms |
| `trusttunnel-h2` | 1663.0 MB/s (1514–1718) | N/A | N/A | 2275.4 MB/s (2043–2344) | N/A | N/A | 2.37 / N/A ms |
| `trusttunnel-h3` | 721.8 MB/s (611–768) | N/A | N/A | 1149.6 MB/s (1115–1157) | N/A | N/A | 2.55 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2458.5 MB/s (2178–2528) | 1231.6 MB/s (1177–1307) | +99.6% | 3049.5 MB/s (2725–3076) | 2212.1 MB/s (1874–2247) | +37.9% | 2.03 / 2.78 ms |
| `ss-chacha20` | 1257.6 MB/s (1227–1310) | 1006.4 MB/s (788–1044) | +25.0% | 1450.5 MB/s (1384–1720) | 1362.0 MB/s (1306–1438) | +6.5% | 2.32 / 2.52 ms |
| `ss-2022` | 2190.1 MB/s (1534–2226) | 1715.8 MB/s (1632–2383) | +27.6% | 2552.4 MB/s (2468–2707) | 2853.8 MB/s (2639–2970) | -10.6% | 2.60 / 2.87 ms |
| `ss-2022-multi` | 1781.4 MB/s (1670–2095) | 1773.0 MB/s (1666–2368) | +0.5% | 2660.7 MB/s (2536–2746) | 2780.4 MB/s (2633–3045) | -4.3% | 2.15 / 2.81 ms |
| `vless-plain` | 4778.6 MB/s (4443–5004) | 4197.7 MB/s (3476–4716) | +13.8% | 5882.2 MB/s (5475–6392) | 6224.0 MB/s (5824–6529) | -5.5% | 2.35 / 2.62 ms |
| `vless-tls-vision` | 2155.5 MB/s (1944–2345) | 1359.1 MB/s (1290–1405) | +58.6% | 2794.6 MB/s (2679–2813) | 2135.9 MB/s (1970–2321) | +30.8% | 6.70 / 9.35 ms |
| `vless-reality-vision` | 2225.3 MB/s (1851–2566) | 1311.5 MB/s (1275–1412) | +69.7% | 2765.9 MB/s (2702–2895) | 2083.1 MB/s (1919–2284) | +32.8% | 6.98 / 13.93 ms |
| `trojan-tls` | 2265.3 MB/s (2081–2392) | 1357.7 MB/s (1347–1452) | +66.8% | 2904.0 MB/s (2802–2956) | 2227.5 MB/s (2033–2311) | +30.4% | 5.89 / 6.38 ms |
| `hysteria2` | 795.2 MB/s (657–836) | 614.9 MB/s (577–626) | +29.3% | 833.5 MB/s (813–839) | 526.3 MB/s (506–543) | +58.4% | 2.16 / 2.97 ms |
| `snell-v6` | 2047.6 MB/s (2007–2197) | 1206.3 MB/s (1135–1430) | +69.7% | 2677.6 MB/s (2505–2788) | 1934.4 MB/s (1877–2125) | +38.4% | 2.59 / 3.21 ms |
| `vmess` | 1839.6 MB/s (1615–2026) | 1210.8 MB/s (1172–1240) | +51.9% | 2394.2 MB/s (2350–2435) | 2136.7 MB/s (1792–2263) | +12.1% | 2.53 / 2.92 ms |
| `anytls` | 1375.8 MB/s (993–1938) | 1589.9 MB/s (1388–1654) | -13.5% | 1763.7 MB/s (1565–1790) | 2227.3 MB/s (2135–2254) | -20.8% | 2.57 / 4.60 ms |
| `tuic` | 696.4 MB/s (625–725) | 495.8 MB/s (443–508) | +40.5% | 674.4 MB/s (648–689) | 467.8 MB/s (467–494) | +44.2% | 2.81 / 2.77 ms |
| `naive` | 1643.8 MB/s (1360–1719) | **FAIL** | timed out | 1750.6 MB/s (1735–1820) | **FAIL** | — | 2.75 / FAIL |
| `http` | 5322.0 MB/s (4317–5682) | 4593.8 MB/s (3811–4914) | +15.9% | 5620.7 MB/s (5331–5947) | 5717.1 MB/s (5088–6132) | -1.7% | 2.23 / 3.21 ms |
| `socks` | 4604.6 MB/s (4439–5016) | 4616.5 MB/s (4539–5421) | -0.3% | 5547.2 MB/s (5494–5998) | 3907.2 MB/s (3850–5777) | +42.0% | 2.75 / 2.54 ms |
| `shadowtls` | 2453.7 MB/s (2280–2646) | 670.1 MB/s (666–762) | +266.2% | 3101.6 MB/s (3052–3275) | 984.4 MB/s (969–1018) | +215.1% | 2.53 / 19.48 ms |
| `shadowtls-ss2022` | 2219.4 MB/s (2129–2293) | 809.4 MB/s (733–880) | +174.2% | 2583.4 MB/s (2510–2805) | 1078.2 MB/s (1047–1097) | +139.6% | 2.43 / 20.21 ms |
| `shadowtls-snell-v6` | 2329.6 MB/s (2024–2454) | 645.2 MB/s (630–673) | +261.1% | 2661.3 MB/s (2612–2742) | 934.7 MB/s (909–977) | +184.7% | 2.92 / 19.05 ms |
| `shadowtls-vless-plain` | 5227.1 MB/s (4524–5297) | 805.3 MB/s (771–876) | +549.1% | 6167.1 MB/s (5826–6672) | 1163.7 MB/s (1120–1201) | +430.0% | 2.28 / 18.47 ms |
| `shadowtls-vmess` | 1667.6 MB/s (1556–1799) | 689.0 MB/s (646–713) | +142.0% | 2411.6 MB/s (2351–2614) | 952.6 MB/s (916–978) | +153.2% | 2.62 / 20.64 ms |
| `shadowtls-trojan` | 2459.2 MB/s (2057–2532) | 655.2 MB/s (643–689) | +275.4% | 2990.7 MB/s (2772–3120) | 958.9 MB/s (937–986) | +211.9% | 5.02 / 25.24 ms |
| `trusttunnel-h2` | 1663.0 MB/s (1514–1718) | N/A | N/A | 2275.4 MB/s (2043–2344) | N/A | N/A | 2.37 / N/A ms |
| `trusttunnel-h3` | 721.8 MB/s (611–768) | N/A | N/A | 1149.6 MB/s (1115–1157) | N/A | N/A | 2.55 / N/A ms |
