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
| `ss-aes256` | **2286.5 MB/s (2209–2494)** | 1187.1 MB/s (1104–1373) | +92.6% | **3091.8 MB/s (2590–3158)** | 1899.9 MB/s (1834–1985) | +62.7% | 2.16 / 3.28 ms |
| `ss-chacha20` | **1277.6 MB/s (948–1346)** | 928.1 MB/s (827–955) | +37.6% | **1503.2 MB/s (1339–1686)** | 1305.3 MB/s (1289–1371) | +15.2% | 2.26 / 2.83 ms |
| `ss-2022` | **1647.0 MB/s (1518–1724)** | 1776.3 MB/s (1476–1989) | -7.3% | **2585.8 MB/s (2521–2851)** | 2366.4 MB/s (2307–2382) | +9.3% | 2.44 / 3.44 ms |
| `ss-2022-multi` | **2166.2 MB/s (1669–2242)** | 1776.5 MB/s (1558–1939) | +21.9% | **2551.1 MB/s (2477–2686)** | 2503.9 MB/s (2275–2540) | +1.9% | 2.08 / 3.70 ms |
| `vless-plain` | **4846.7 MB/s (4285–5374)** | 3350.8 MB/s (2903–3690) | +44.6% | **5951.3 MB/s (5592–6246)** | 4316.6 MB/s (3968–4399) | +37.9% | 2.16 / 4.01 ms |
| `vless-tls-vision` | **2102.0 MB/s (1991–2266)** | 1339.8 MB/s (1255–1407) | +56.9% | **2607.4 MB/s (2516–2675)** | 1888.7 MB/s (1584–1934) | +38.1% | 5.57 / 12.87 ms |
| `vless-reality-vision` | **2122.0 MB/s (1962–2232)** | 1276.5 MB/s (1048–1365) | +66.2% | **2786.1 MB/s (2658–2903)** | 1644.8 MB/s (1613–1723) | +69.4% | 4.79 / 25.25 ms |
| `trojan-tls` | **2280.3 MB/s (2071–2599)** | 1239.3 MB/s (1231–1436) | +84.0% | **2987.9 MB/s (2786–3072)** | 1958.9 MB/s (1738–1988) | +52.5% | 4.44 / 12.08 ms |
| `hysteria2` | **866.9 MB/s (687–927)** | 548.7 MB/s (518–571) | +58.0% | **845.1 MB/s (822–858)** | 459.4 MB/s (453–481) | +84.0% | 2.46 / 3.32 ms |
| `snell-v6` | **2135.8 MB/s (2003–2195)** | 1019.6 MB/s (909–1071) | +109.5% | **2674.6 MB/s (2633–2723)** | 1537.0 MB/s (1362–1651) | +74.0% | 2.43 / 3.62 ms |
| `vmess` | **1930.0 MB/s (1837–1977)** | 1189.5 MB/s (1093–1219) | +62.3% | **2362.4 MB/s (2208–2485)** | 1820.0 MB/s (1689–1841) | +29.8% | 2.48 / 3.53 ms |
| `anytls` | **1606.5 MB/s (1330–1775)** | 1308.9 MB/s (1212–1351) | +22.7% | **2240.7 MB/s (1766–2328)** | 2101.5 MB/s (1931–2163) | +6.6% | 2.30 / 4.32 ms |
| `tuic` | **701.6 MB/s (644–730)** | 549.7 MB/s (518–569) | +27.6% | **689.8 MB/s (658–695)** | 492.0 MB/s (473–499) | +40.2% | 2.44 / 3.20 ms |
| `naive` | **1676.4 MB/s (1501–1821)** | 848.2 MB/s (829–887) | +97.6% | **1772.3 MB/s (1668–1805)** | 1063.7 MB/s (957–1088) | +66.6% | 2.73 / 5.42 ms |
| `http` | **5132.9 MB/s (3928–5433)** | 4803.0 MB/s (4319–4951) | +6.9% | **6352.3 MB/s (5718–6492)** | 5736.8 MB/s (5336–6540) | +10.7% | 2.18 / 3.18 ms |
| `socks` | **4857.7 MB/s (3640–5199)** | 4440.5 MB/s (4069–4639) | +9.4% | **6196.9 MB/s (5604–6635)** | 5705.0 MB/s (5543–5873) | +8.6% | 2.50 / 3.14 ms |
| `shadowtls` | **2528.9 MB/s (2264–2629)** | 571.2 MB/s (546–627) | +342.8% | **3114.0 MB/s (2847–3301)** | 838.2 MB/s (814–880) | +271.5% | 2.56 / 22.98 ms |
| `shadowtls-ss2022` | **1882.2 MB/s (1628–2219)** | 710.1 MB/s (580–764) | +165.0% | **2661.4 MB/s (2565–2937)** | 1013.4 MB/s (971–1039) | +162.6% | 2.52 / 24.19 ms |
| `shadowtls-snell-v6` | **2173.6 MB/s (2023–2282)** | 593.0 MB/s (518–632) | +266.5% | **2770.4 MB/s (2602–2809)** | 887.9 MB/s (846–911) | +212.0% | 2.71 / 22.86 ms |
| `shadowtls-vless-plain` | **4846.9 MB/s (4112–5178)** | 801.7 MB/s (677–854) | +504.6% | **5277.2 MB/s (5082–5872)** | 1240.5 MB/s (1108–1267) | +325.4% | 2.21 / 18.94 ms |
| `shadowtls-vmess` | **1651.6 MB/s (1591–2103)** | 617.2 MB/s (521–627) | +167.6% | **2498.3 MB/s (2464–2612)** | 874.9 MB/s (780–884) | +185.6% | 2.57 / 23.74 ms |
| `shadowtls-trojan` | **2348.8 MB/s (2232–2617)** | 683.9 MB/s (619–737) | +243.4% | **3119.1 MB/s (2780–3187)** | 927.8 MB/s (891–950) | +236.2% | 5.68 / 31.06 ms |
| `trusttunnel-h2` | **1709.5 MB/s (1489–1786)** | - | - | **2291.9 MB/s (2213–2485)** | - | - | 2.33 / - ms |
| `trusttunnel-h3` | **749.5 MB/s (641–780)** | - | - | **1137.2 MB/s (1104–1209)** | - | - | 2.57 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2286.5 MB/s (2209–2494) | 1477.4 MB/s (1375–1542) | +54.8% | 3091.8 MB/s (2590–3158) | 2693.6 MB/s (2443–2728) | +14.8% |
| `ss-chacha20` | 1277.6 MB/s (948–1346) | 933.8 MB/s (873–1026) | +36.8% | 1503.2 MB/s (1339–1686) | 1502.0 MB/s (1467–1545) | +0.1% |
| `ss-2022` | 1647.0 MB/s (1518–1724) | 1884.5 MB/s (1736–2069) | -12.6% | 2585.8 MB/s (2521–2851) | 2623.5 MB/s (2584–2752) | -1.4% |
| `ss-2022-multi` | 2166.2 MB/s (1669–2242) | N/A | N/A | 2551.1 MB/s (2477–2686) | N/A | N/A |
| `vless-plain` | 4846.7 MB/s (4285–5374) | 3824.8 MB/s (3487–4329) | +26.7% | 5951.3 MB/s (5592–6246) | 5654.5 MB/s (5400–6067) | +5.2% |
| `vless-tls-vision` | 2102.0 MB/s (1991–2266) | 1938.2 MB/s (1614–2457) | +8.4% | 2607.4 MB/s (2516–2675) | 2597.5 MB/s (2425–2640) | +0.4% |
| `vless-reality-vision` | 2122.0 MB/s (1962–2232) | 1649.8 MB/s (1483–1694) | +28.6% | 2786.1 MB/s (2658–2903) | 2222.9 MB/s (2156–2370) | +25.3% |
| `trojan-tls` | 2280.3 MB/s (2071–2599) | 1828.3 MB/s (1751–2043) | +24.7% | 2987.9 MB/s (2786–3072) | 2796.4 MB/s (2713–2852) | +6.8% |
| `hysteria2` | 866.9 MB/s (687–927) | 635.6 MB/s (613–648) | +36.4% | 845.1 MB/s (822–858) | 695.1 MB/s (681–713) | +21.6% |
| `snell-v6` | 2135.8 MB/s (2003–2195) | 1286.8 MB/s (1253–1415) | +66.0% | 2674.6 MB/s (2633–2723) | 2170.5 MB/s (2049–2263) | +23.2% |
| `vmess` | 1930.0 MB/s (1837–1977) | N/A | N/A | 2362.4 MB/s (2208–2485) | N/A | N/A |
| `anytls` | 1606.5 MB/s (1330–1775) | N/A | N/A | 2240.7 MB/s (1766–2328) | N/A | N/A |
| `tuic` | 701.6 MB/s (644–730) | N/A | N/A | 689.8 MB/s (658–695) | N/A | N/A |
| `naive` | 1676.4 MB/s (1501–1821) | N/A | N/A | 1772.3 MB/s (1668–1805) | N/A | N/A |
| `http` | 5132.9 MB/s (3928–5433) | N/A | N/A | 6352.3 MB/s (5718–6492) | N/A | N/A |
| `socks` | 4857.7 MB/s (3640–5199) | N/A | N/A | 6196.9 MB/s (5604–6635) | N/A | N/A |
| `shadowtls` | 2528.9 MB/s (2264–2629) | N/A | N/A | 3114.0 MB/s (2847–3301) | N/A | N/A |
| `shadowtls-ss2022` | 1882.2 MB/s (1628–2219) | N/A | N/A | 2661.4 MB/s (2565–2937) | N/A | N/A |
| `shadowtls-snell-v6` | 2173.6 MB/s (2023–2282) | N/A | N/A | 2770.4 MB/s (2602–2809) | N/A | N/A |
| `shadowtls-vless-plain` | 4846.9 MB/s (4112–5178) | N/A | N/A | 5277.2 MB/s (5082–5872) | N/A | N/A |
| `shadowtls-vmess` | 1651.6 MB/s (1591–2103) | N/A | N/A | 2498.3 MB/s (2464–2612) | N/A | N/A |
| `shadowtls-trojan` | 2348.8 MB/s (2232–2617) | N/A | N/A | 3119.1 MB/s (2780–3187) | N/A | N/A |
| `trusttunnel-h2` | 1709.5 MB/s (1489–1786) | N/A | N/A | 2291.9 MB/s (2213–2485) | N/A | N/A |
| `trusttunnel-h3` | 749.5 MB/s (641–780) | N/A | N/A | 1137.2 MB/s (1104–1209) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1709.5 MB/s (1489–1786) | 812.4 MB/s (728–855) | +110.4% | 2291.9 MB/s (2213–2485) | 953.9 MB/s (929–1003) | +140.3% | 2.33 / 2.50 ms | 0.500 / 2.000 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2286.5 MB/s (2209–2494) | 1855.6 MB/s (1631–2575) | +23.2% | 3091.8 MB/s (2590–3158) | 2908.6 MB/s (2881–3038) | +6.3% | 2.16 / 2.40 ms |
| `ss-chacha20` | 1277.6 MB/s (948–1346) | 1193.8 MB/s (902–1260) | +7.0% | 1503.2 MB/s (1339–1686) | 1481.1 MB/s (1394–1538) | +1.5% | 2.26 / 2.17 ms |
| `ss-2022` | 1647.0 MB/s (1518–1724) | 2092.9 MB/s (2067–2162) | -21.3% | 2585.8 MB/s (2521–2851) | 3054.1 MB/s (3017–3292) | -15.3% | 2.44 / 2.47 ms |
| `ss-2022-multi` | 2166.2 MB/s (1669–2242) | 2291.0 MB/s (2193–2782) | -5.4% | 2551.1 MB/s (2477–2686) | 3243.0 MB/s (2882–3326) | -21.3% | 2.08 / 2.38 ms |
| `vless-plain` | 4846.7 MB/s (4285–5374) | 2139.0 MB/s (2123–2262) | +126.6% | 5951.3 MB/s (5592–6246) | 4404.4 MB/s (4031–4816) | +35.1% | 2.16 / 2.67 ms |
| `vless-tls-vision` | 2102.0 MB/s (1991–2266) | 1677.7 MB/s (1633–1773) | +25.3% | 2607.4 MB/s (2516–2675) | 2770.5 MB/s (2471–2821) | -5.9% | 5.57 / 4.50 ms |
| `vless-reality-vision` | 2122.0 MB/s (1962–2232) | N/A | N/A | 2786.1 MB/s (2658–2903) | N/A | N/A | 4.79 / N/A ms |
| `trojan-tls` | 2280.3 MB/s (2071–2599) | 2215.9 MB/s (2052–2295) | +2.9% | 2987.9 MB/s (2786–3072) | 2841.2 MB/s (2715–2908) | +5.2% | 4.44 / 7.00 ms |
| `hysteria2` | 866.9 MB/s (687–927) | 877.6 MB/s (742–899) | -1.2% | 845.1 MB/s (822–858) | 871.0 MB/s (853–898) | -3.0% | 2.46 / 2.51 ms |
| `snell-v6` | 2135.8 MB/s (2003–2195) | 1560.0 MB/s (1466–2321) | +36.9% | 2674.6 MB/s (2633–2723) | 2498.9 MB/s (2402–2532) | +7.0% | 2.43 / 2.52 ms |
| `vmess` | 1930.0 MB/s (1837–1977) | N/A | N/A | 2362.4 MB/s (2208–2485) | N/A | N/A | 2.48 / N/A ms |
| `anytls` | 1606.5 MB/s (1330–1775) | N/A | N/A | 2240.7 MB/s (1766–2328) | N/A | N/A | 2.30 / N/A ms |
| `tuic` | 701.6 MB/s (644–730) | N/A | N/A | 689.8 MB/s (658–695) | N/A | N/A | 2.44 / N/A ms |
| `naive` | 1676.4 MB/s (1501–1821) | N/A | N/A | 1772.3 MB/s (1668–1805) | N/A | N/A | 2.73 / N/A ms |
| `http` | 5132.9 MB/s (3928–5433) | N/A | N/A | 6352.3 MB/s (5718–6492) | N/A | N/A | 2.18 / N/A ms |
| `socks` | 4857.7 MB/s (3640–5199) | N/A | N/A | 6196.9 MB/s (5604–6635) | N/A | N/A | 2.50 / N/A ms |
| `shadowtls` | 2528.9 MB/s (2264–2629) | N/A | N/A | 3114.0 MB/s (2847–3301) | N/A | N/A | 2.56 / N/A ms |
| `shadowtls-ss2022` | 1882.2 MB/s (1628–2219) | N/A | N/A | 2661.4 MB/s (2565–2937) | N/A | N/A | 2.52 / N/A ms |
| `shadowtls-snell-v6` | 2173.6 MB/s (2023–2282) | N/A | N/A | 2770.4 MB/s (2602–2809) | N/A | N/A | 2.71 / N/A ms |
| `shadowtls-vless-plain` | 4846.9 MB/s (4112–5178) | N/A | N/A | 5277.2 MB/s (5082–5872) | N/A | N/A | 2.21 / N/A ms |
| `shadowtls-vmess` | 1651.6 MB/s (1591–2103) | N/A | N/A | 2498.3 MB/s (2464–2612) | N/A | N/A | 2.57 / N/A ms |
| `shadowtls-trojan` | 2348.8 MB/s (2232–2617) | N/A | N/A | 3119.1 MB/s (2780–3187) | N/A | N/A | 5.68 / N/A ms |
| `trusttunnel-h2` | 1709.5 MB/s (1489–1786) | N/A | N/A | 2291.9 MB/s (2213–2485) | N/A | N/A | 2.33 / N/A ms |
| `trusttunnel-h3` | 749.5 MB/s (641–780) | N/A | N/A | 1137.2 MB/s (1104–1209) | N/A | N/A | 2.57 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2286.5 MB/s (2209–2494) | 1308.0 MB/s (1231–1522) | +74.8% | 3091.8 MB/s (2590–3158) | 2283.6 MB/s (2204–2472) | +35.4% | 2.16 / 2.74 ms |
| `ss-chacha20` | 1277.6 MB/s (948–1346) | 995.1 MB/s (960–1048) | +28.4% | 1503.2 MB/s (1339–1686) | 1425.7 MB/s (1307–1494) | +5.4% | 2.26 / 2.50 ms |
| `ss-2022` | 1647.0 MB/s (1518–1724) | 1763.8 MB/s (1676–1926) | -6.6% | 2585.8 MB/s (2521–2851) | 2805.1 MB/s (2728–2949) | -7.8% | 2.44 / 2.73 ms |
| `ss-2022-multi` | 2166.2 MB/s (1669–2242) | 2056.4 MB/s (1955–2364) | +5.3% | 2551.1 MB/s (2477–2686) | 2901.8 MB/s (2738–2975) | -12.1% | 2.08 / 2.73 ms |
| `vless-plain` | 4846.7 MB/s (4285–5374) | 4275.1 MB/s (3599–5122) | +13.4% | 5951.3 MB/s (5592–6246) | 6035.6 MB/s (5790–6529) | -1.4% | 2.16 / 2.76 ms |
| `vless-tls-vision` | 2102.0 MB/s (1991–2266) | 1343.4 MB/s (1315–1467) | +56.5% | 2607.4 MB/s (2516–2675) | 2240.4 MB/s (2104–2316) | +16.4% | 5.57 / 9.50 ms |
| `vless-reality-vision` | 2122.0 MB/s (1962–2232) | N/A | N/A | 2786.1 MB/s (2658–2903) | N/A | N/A | 4.79 / N/A ms |
| `trojan-tls` | 2280.3 MB/s (2071–2599) | 1360.8 MB/s (1288–1476) | +67.6% | 2987.9 MB/s (2786–3072) | 2154.8 MB/s (1950–2230) | +38.7% | 4.44 / 7.51 ms |
| `hysteria2` | 866.9 MB/s (687–927) | 609.3 MB/s (586–654) | +42.3% | 845.1 MB/s (822–858) | 540.3 MB/s (524–548) | +56.4% | 2.46 / 2.55 ms |
| `snell-v6` | 2135.8 MB/s (2003–2195) | 1141.3 MB/s (1124–1431) | +87.1% | 2674.6 MB/s (2633–2723) | 2071.4 MB/s (2015–2112) | +29.1% | 2.43 / 3.34 ms |
| `vmess` | 1930.0 MB/s (1837–1977) | 1255.9 MB/s (1211–1347) | +53.7% | 2362.4 MB/s (2208–2485) | 2060.7 MB/s (1989–2098) | +14.6% | 2.48 / 3.44 ms |
| `anytls` | 1606.5 MB/s (1330–1775) | 1659.5 MB/s (1489–1755) | -3.2% | 2240.7 MB/s (1766–2328) | 2090.7 MB/s (1918–2345) | +7.2% | 2.30 / 5.24 ms |
| `tuic` | 701.6 MB/s (644–730) | 493.2 MB/s (462–498) | +42.3% | 689.8 MB/s (658–695) | 483.2 MB/s (468–491) | +42.7% | 2.44 / 2.71 ms |
| `naive` | 1676.4 MB/s (1501–1821) | N/A | N/A | 1772.3 MB/s (1668–1805) | N/A | N/A | 2.73 / N/A ms |
| `http` | 5132.9 MB/s (3928–5433) | 4913.7 MB/s (4423–5336) | +4.5% | 6352.3 MB/s (5718–6492) | 5893.3 MB/s (4479–6262) | +7.8% | 2.18 / 2.71 ms |
| `socks` | 4857.7 MB/s (3640–5199) | 4736.6 MB/s (4150–5321) | +2.6% | 6196.9 MB/s (5604–6635) | 4009.4 MB/s (3059–5288) | +54.6% | 2.50 / 3.28 ms |
| `shadowtls` | 2528.9 MB/s (2264–2629) | 685.4 MB/s (673–710) | +269.0% | 3114.0 MB/s (2847–3301) | 968.3 MB/s (920–1018) | +221.6% | 2.56 / 20.16 ms |
| `shadowtls-ss2022` | 1882.2 MB/s (1628–2219) | 844.4 MB/s (791–907) | +122.9% | 2661.4 MB/s (2565–2937) | 1076.7 MB/s (1033–1114) | +147.2% | 2.52 / 19.00 ms |
| `shadowtls-snell-v6` | 2173.6 MB/s (2023–2282) | 684.3 MB/s (590–739) | +217.6% | 2770.4 MB/s (2602–2809) | 966.5 MB/s (893–982) | +186.6% | 2.71 / 21.30 ms |
| `shadowtls-vless-plain` | 4846.9 MB/s (4112–5178) | 817.9 MB/s (792–854) | +492.6% | 5277.2 MB/s (5082–5872) | 1116.5 MB/s (1098–1158) | +372.7% | 2.21 / 19.79 ms |
| `shadowtls-vmess` | 1651.6 MB/s (1591–2103) | 704.0 MB/s (657–729) | +134.6% | 2498.3 MB/s (2464–2612) | 980.5 MB/s (929–994) | +154.8% | 2.57 / 21.13 ms |
| `shadowtls-trojan` | 2348.8 MB/s (2232–2617) | 711.4 MB/s (666–752) | +230.1% | 3119.1 MB/s (2780–3187) | 990.5 MB/s (944–1010) | +214.9% | 5.68 / 24.55 ms |
| `trusttunnel-h2` | 1709.5 MB/s (1489–1786) | N/A | N/A | 2291.9 MB/s (2213–2485) | N/A | N/A | 2.33 / N/A ms |
| `trusttunnel-h3` | 749.5 MB/s (641–780) | N/A | N/A | 1137.2 MB/s (1104–1209) | N/A | N/A | 2.57 / N/A ms |
