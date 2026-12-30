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
| `ss-aes256` | **2838.4 MB/s (2624–3043)** | 810.7 MB/s (793–845) | +250.1% | **3097.5 MB/s (2894–3429)** | 1441.1 MB/s (1392–1645) | +114.9% | 2.78 / 3.24 ms |
| `ss-chacha20` | **1522.4 MB/s (1423–1541)** | 691.5 MB/s (677–728) | +120.2% | **1815.4 MB/s (1678–1853)** | 1223.8 MB/s (1178–1276) | +48.3% | 2.93 / 4.44 ms |
| `ss-2022` | **2814.5 MB/s (2794–2963)** | 1487.2 MB/s (1284–1629) | +89.3% | **3478.9 MB/s (3400–3731)** | 1964.6 MB/s (1085–2057) | +77.1% | 2.66 / 2.88 ms |
| `ss-2022-multi` | **3088.0 MB/s (2977–3106)** | 1575.8 MB/s (1380–1621) | +96.0% | **3537.0 MB/s (3395–3582)** | 1952.3 MB/s (1875–2072) | +81.2% | 2.80 / 3.17 ms |
| `vless-plain` | **2941.9 MB/s (1478–5749)** | 3263.9 MB/s (3013–3309) | -9.9% | **5818.7 MB/s (3014–6018)** | 3958.3 MB/s (3712–4355) | +47.0% | 2.72 / 4.36 ms |
| `vless-tls-vision` | **2651.8 MB/s (1454–2744)** | 976.5 MB/s (942–1050) | +171.6% | **3064.7 MB/s (2999–3132)** | 1455.8 MB/s (1388–1692) | +110.5% | 5.19 / 9.78 ms |
| `vless-reality-vision` | **2521.2 MB/s (2504–2821)** | 933.1 MB/s (901–1042) | +170.2% | **3063.9 MB/s (2845–3228)** | 1326.2 MB/s (1210–1398) | +131.0% | 6.07 / 23.73 ms |
| `trojan-tls` | **2547.5 MB/s (2445–2618)** | 983.7 MB/s (953–1075) | +159.0% | **3031.7 MB/s (2971–3320)** | 1557.3 MB/s (1428–1694) | +94.7% | 5.69 / 12.34 ms |
| `hysteria2` | **698.2 MB/s (552–734)** | 535.1 MB/s (499–548) | +30.5% | **663.4 MB/s (620–679)** | 489.0 MB/s (460–491) | +35.7% | 2.44 / 3.19 ms |
| `snell-v6` | **2217.7 MB/s (2009–2452)** | 632.5 MB/s (588–671) | +250.6% | **3057.2 MB/s (2922–3133)** | 968.5 MB/s (859–1245) | +215.7% | 2.90 / 5.29 ms |
| `vmess` | **1430.3 MB/s (1422–1880)** | 727.3 MB/s (669–782) | +96.7% | **2518.6 MB/s (2425–2574)** | 1252.6 MB/s (869–1398) | +101.1% | 3.17 / 5.84 ms |
| `anytls` | **1773.8 MB/s (1551–2037)** | 970.4 MB/s (962–1014) | +82.8% | **2345.2 MB/s (2328–2635)** | 1675.0 MB/s (1512–1800) | +40.0% | 2.23 / 5.03 ms |
| `tuic` | **562.9 MB/s (552–587)** | 496.3 MB/s (472–519) | +13.4% | **595.8 MB/s (475–618)** | 458.6 MB/s (351–487) | +29.9% | 2.55 / 4.07 ms |
| `naive` | **1801.9 MB/s (1551–2033)** | 620.9 MB/s (600–712) | +190.2% | **1896.0 MB/s (1811–2073)** | 710.8 MB/s (675–722) | +166.7% | 2.73 / 4.38 ms |
| `http` | **5155.7 MB/s (4368–5188)** | 4889.4 MB/s (4079–5165) | +5.4% | **5337.4 MB/s (4917–5642)** | 5101.5 MB/s (4709–5435) | +4.6% | 3.83 / 3.14 ms |
| `socks` | **5008.2 MB/s (4259–5420)** | 4779.0 MB/s (3814–5082) | +4.8% | **5525.1 MB/s (5217–5682)** | 5088.2 MB/s (4802–5177) | +8.6% | 3.59 / 3.10 ms |
| `shadowtls` | **772.1 MB/s (761–928)** | 424.8 MB/s (416–478) | +81.7% | **1262.8 MB/s (1183–1317)** | 711.9 MB/s (699–745) | +77.4% | 15.77 / 22.59 ms |
| `shadowtls-ss2022` | **778.7 MB/s (769–815)** | 608.3 MB/s (576–659) | +28.0% | **1277.2 MB/s (1180–1303)** | 917.6 MB/s (907–949) | +39.2% | 17.38 / 21.81 ms |
| `shadowtls-snell-v6` | **806.1 MB/s (748–808)** | 480.4 MB/s (459–496) | +67.8% | **1246.5 MB/s (1233–1289)** | 814.0 MB/s (784–839) | +53.1% | 16.42 / 20.39 ms |
| `shadowtls-vless-plain` | **763.4 MB/s (743–809)** | 656.6 MB/s (603–676) | +16.3% | **1183.2 MB/s (1127–1365)** | 1208.7 MB/s (988–1239) | -2.1% | 17.24 / 22.19 ms |
| `shadowtls-vmess` | **808.7 MB/s (797–831)** | 424.1 MB/s (412–440) | +90.7% | **1249.9 MB/s (1173–1278)** | 704.9 MB/s (613–721) | +77.3% | 18.38 / 21.83 ms |
| `shadowtls-trojan` | **792.5 MB/s (747–947)** | 551.6 MB/s (514–579) | +43.7% | **1293.2 MB/s (1215–1315)** | 894.4 MB/s (860–903) | +44.6% | 20.12 / 27.34 ms |
| `trusttunnel-h2` | **1482.1 MB/s (1448–1540)** | - | - | **2226.1 MB/s (2186–2304)** | - | - | 2.68 / - ms |
| `trusttunnel-h3` | **602.6 MB/s (554–666)** | - | - | **1037.9 MB/s (975–1079)** | - | - | 3.00 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2838.4 MB/s (2624–3043) | 1337.7 MB/s (1287–1340) | +112.2% | 3097.5 MB/s (2894–3429) | 2285.1 MB/s (2148–2353) | +35.6% |
| `ss-chacha20` | 1522.4 MB/s (1423–1541) | 858.9 MB/s (843–879) | +77.3% | 1815.4 MB/s (1678–1853) | 1695.0 MB/s (1671–1719) | +7.1% |
| `ss-2022` | 2814.5 MB/s (2794–2963) | 1688.3 MB/s (1531–1778) | +66.7% | 3478.9 MB/s (3400–3731) | 2789.9 MB/s (2742–2982) | +24.7% |
| `ss-2022-multi` | 3088.0 MB/s (2977–3106) | N/A | N/A | 3537.0 MB/s (3395–3582) | N/A | N/A |
| `vless-plain` | 2941.9 MB/s (1478–5749) | 3234.3 MB/s (3037–3426) | -9.0% | 5818.7 MB/s (3014–6018) | 4644.9 MB/s (3903–4976) | +25.3% |
| `vless-tls-vision` | 2651.8 MB/s (1454–2744) | 1749.2 MB/s (1620–1818) | +51.6% | 3064.7 MB/s (2999–3132) | 2848.7 MB/s (2705–2986) | +7.6% |
| `vless-reality-vision` | 2521.2 MB/s (2504–2821) | 1583.9 MB/s (1447–1637) | +59.2% | 3063.9 MB/s (2845–3228) | 2265.5 MB/s (2242–2331) | +35.2% |
| `trojan-tls` | 2547.5 MB/s (2445–2618) | 1745.3 MB/s (1694–1885) | +46.0% | 3031.7 MB/s (2971–3320) | 2904.1 MB/s (2638–3051) | +4.4% |
| `hysteria2` | 698.2 MB/s (552–734) | 586.9 MB/s (551–622) | +19.0% | 663.4 MB/s (620–679) | 655.0 MB/s (638–658) | +1.3% |
| `snell-v6` | 2217.7 MB/s (2009–2452) | 1347.5 MB/s (1234–1468) | +64.6% | 3057.2 MB/s (2922–3133) | 2238.3 MB/s (2193–2320) | +36.6% |
| `vmess` | 1430.3 MB/s (1422–1880) | N/A | N/A | 2518.6 MB/s (2425–2574) | N/A | N/A |
| `anytls` | 1773.8 MB/s (1551–2037) | N/A | N/A | 2345.2 MB/s (2328–2635) | N/A | N/A |
| `tuic` | 562.9 MB/s (552–587) | N/A | N/A | 595.8 MB/s (475–618) | N/A | N/A |
| `naive` | 1801.9 MB/s (1551–2033) | N/A | N/A | 1896.0 MB/s (1811–2073) | N/A | N/A |
| `http` | 5155.7 MB/s (4368–5188) | N/A | N/A | 5337.4 MB/s (4917–5642) | N/A | N/A |
| `socks` | 5008.2 MB/s (4259–5420) | N/A | N/A | 5525.1 MB/s (5217–5682) | N/A | N/A |
| `shadowtls` | 772.1 MB/s (761–928) | N/A | N/A | 1262.8 MB/s (1183–1317) | N/A | N/A |
| `shadowtls-ss2022` | 778.7 MB/s (769–815) | N/A | N/A | 1277.2 MB/s (1180–1303) | N/A | N/A |
| `shadowtls-snell-v6` | 806.1 MB/s (748–808) | N/A | N/A | 1246.5 MB/s (1233–1289) | N/A | N/A |
| `shadowtls-vless-plain` | 763.4 MB/s (743–809) | N/A | N/A | 1183.2 MB/s (1127–1365) | N/A | N/A |
| `shadowtls-vmess` | 808.7 MB/s (797–831) | N/A | N/A | 1249.9 MB/s (1173–1278) | N/A | N/A |
| `shadowtls-trojan` | 792.5 MB/s (747–947) | N/A | N/A | 1293.2 MB/s (1215–1315) | N/A | N/A |
| `trusttunnel-h2` | 1482.1 MB/s (1448–1540) | N/A | N/A | 2226.1 MB/s (2186–2304) | N/A | N/A |
| `trusttunnel-h3` | 602.6 MB/s (554–666) | N/A | N/A | 1037.9 MB/s (975–1079) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1482.1 MB/s (1448–1540) | 513.9 MB/s (391–597) | +188.4% | 2226.1 MB/s (2186–2304) | 797.5 MB/s (748–845) | +179.2% | 2.68 / 2.62 ms | 0.469 / 2.438 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2838.4 MB/s (2624–3043) | 1715.1 MB/s (1129–1835) | +65.5% | 3097.5 MB/s (2894–3429) | 2781.6 MB/s (2573–2840) | +11.4% | 2.78 / 2.38 ms |
| `ss-chacha20` | 1522.4 MB/s (1423–1541) | 1062.4 MB/s (551–1107) | +43.3% | 1815.4 MB/s (1678–1853) | 1668.8 MB/s (1643–1826) | +8.8% | 2.93 / 2.82 ms |
| `ss-2022` | 2814.5 MB/s (2794–2963) | 2333.1 MB/s (2047–2378) | +20.6% | 3478.9 MB/s (3400–3731) | 3243.1 MB/s (3042–3436) | +7.3% | 2.66 / 2.88 ms |
| `ss-2022-multi` | 3088.0 MB/s (2977–3106) | 2313.5 MB/s (2047–2396) | +33.5% | 3537.0 MB/s (3395–3582) | 3273.8 MB/s (3006–3563) | +8.0% | 2.80 / 3.54 ms |
| `vless-plain` | 2941.9 MB/s (1478–5749) | 2562.3 MB/s (2413–2605) | +14.8% | 5818.7 MB/s (3014–6018) | 3876.3 MB/s (3595–4151) | +50.1% | 2.72 / 3.07 ms |
| `vless-tls-vision` | 2651.8 MB/s (1454–2744) | 1682.4 MB/s (1499–1753) | +57.6% | 3064.7 MB/s (2999–3132) | 2582.9 MB/s (2406–2597) | +18.7% | 5.19 / 6.19 ms |
| `vless-reality-vision` | 2521.2 MB/s (2504–2821) | N/A | N/A | 3063.9 MB/s (2845–3228) | N/A | N/A | 6.07 / N/A ms |
| `trojan-tls` | 2547.5 MB/s (2445–2618) | 2246.8 MB/s (2146–2304) | +13.4% | 3031.7 MB/s (2971–3320) | 2960.4 MB/s (2930–3121) | +2.4% | 5.69 / 6.59 ms |
| `hysteria2` | 698.2 MB/s (552–734) | 697.6 MB/s (636–740) | +0.1% | 663.4 MB/s (620–679) | 664.0 MB/s (643–679) | -0.1% | 2.44 / 2.58 ms |
| `snell-v6` | 2217.7 MB/s (2009–2452) | 1728.6 MB/s (1592–1754) | +28.3% | 3057.2 MB/s (2922–3133) | 2619.5 MB/s (2484–2650) | +16.7% | 2.90 / 2.87 ms |
| `vmess` | 1430.3 MB/s (1422–1880) | N/A | N/A | 2518.6 MB/s (2425–2574) | N/A | N/A | 3.17 / N/A ms |
| `anytls` | 1773.8 MB/s (1551–2037) | N/A | N/A | 2345.2 MB/s (2328–2635) | N/A | N/A | 2.23 / N/A ms |
| `tuic` | 562.9 MB/s (552–587) | N/A | N/A | 595.8 MB/s (475–618) | N/A | N/A | 2.55 / N/A ms |
| `naive` | 1801.9 MB/s (1551–2033) | N/A | N/A | 1896.0 MB/s (1811–2073) | N/A | N/A | 2.73 / N/A ms |
| `http` | 5155.7 MB/s (4368–5188) | N/A | N/A | 5337.4 MB/s (4917–5642) | N/A | N/A | 3.83 / N/A ms |
| `socks` | 5008.2 MB/s (4259–5420) | N/A | N/A | 5525.1 MB/s (5217–5682) | N/A | N/A | 3.59 / N/A ms |
| `shadowtls` | 772.1 MB/s (761–928) | N/A | N/A | 1262.8 MB/s (1183–1317) | N/A | N/A | 15.77 / N/A ms |
| `shadowtls-ss2022` | 778.7 MB/s (769–815) | N/A | N/A | 1277.2 MB/s (1180–1303) | N/A | N/A | 17.38 / N/A ms |
| `shadowtls-snell-v6` | 806.1 MB/s (748–808) | N/A | N/A | 1246.5 MB/s (1233–1289) | N/A | N/A | 16.42 / N/A ms |
| `shadowtls-vless-plain` | 763.4 MB/s (743–809) | N/A | N/A | 1183.2 MB/s (1127–1365) | N/A | N/A | 17.24 / N/A ms |
| `shadowtls-vmess` | 808.7 MB/s (797–831) | N/A | N/A | 1249.9 MB/s (1173–1278) | N/A | N/A | 18.38 / N/A ms |
| `shadowtls-trojan` | 792.5 MB/s (747–947) | N/A | N/A | 1293.2 MB/s (1215–1315) | N/A | N/A | 20.12 / N/A ms |
| `trusttunnel-h2` | 1482.1 MB/s (1448–1540) | N/A | N/A | 2226.1 MB/s (2186–2304) | N/A | N/A | 2.68 / N/A ms |
| `trusttunnel-h3` | 602.6 MB/s (554–666) | N/A | N/A | 1037.9 MB/s (975–1079) | N/A | N/A | 3.00 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2838.4 MB/s (2624–3043) | 815.9 MB/s (773–969) | +247.9% | 3097.5 MB/s (2894–3429) | 1850.4 MB/s (1567–1929) | +67.4% | 2.78 / 3.06 ms |
| `ss-chacha20` | 1522.4 MB/s (1423–1541) | 749.6 MB/s (373–783) | +103.1% | 1815.4 MB/s (1678–1853) | 1426.4 MB/s (1337–1459) | +27.3% | 2.93 / 3.27 ms |
| `ss-2022` | 2814.5 MB/s (2794–2963) | 1733.5 MB/s (1614–1791) | +62.4% | 3478.9 MB/s (3400–3731) | 2667.1 MB/s (2348–2819) | +30.4% | 2.66 / 2.95 ms |
| `ss-2022-multi` | 3088.0 MB/s (2977–3106) | 1659.0 MB/s (1566–1715) | +86.1% | 3537.0 MB/s (3395–3582) | 2522.5 MB/s (2111–2717) | +40.2% | 2.80 / 2.31 ms |
| `vless-plain` | 2941.9 MB/s (1478–5749) | 5433.2 MB/s (4314–5641) | -45.9% | 5818.7 MB/s (3014–6018) | 5584.8 MB/s (5402–5738) | +4.2% | 2.72 / 2.58 ms |
| `vless-tls-vision` | 2651.8 MB/s (1454–2744) | 975.3 MB/s (903–995) | +171.9% | 3064.7 MB/s (2999–3132) | 1812.5 MB/s (1743–1976) | +69.1% | 5.19 / 6.53 ms |
| `vless-reality-vision` | 2521.2 MB/s (2504–2821) | 941.4 MB/s (883–971) | +167.8% | 3063.9 MB/s (2845–3228) | 1676.8 MB/s (1568–1983) | +82.7% | 6.07 / 7.92 ms |
| `trojan-tls` | 2547.5 MB/s (2445–2618) | 947.8 MB/s (926–1050) | +168.8% | 3031.7 MB/s (2971–3320) | 1812.3 MB/s (1479–1946) | +67.3% | 5.69 / 9.50 ms |
| `hysteria2` | 698.2 MB/s (552–734) | 514.8 MB/s (474–521) | +35.6% | 663.4 MB/s (620–679) | 462.5 MB/s (453–487) | +43.4% | 2.44 / 3.01 ms |
| `snell-v6` | 2217.7 MB/s (2009–2452) | 856.5 MB/s (717–891) | +158.9% | 3057.2 MB/s (2922–3133) | 1611.1 MB/s (1531–1646) | +89.8% | 2.90 / 3.01 ms |
| `vmess` | 1430.3 MB/s (1422–1880) | 837.4 MB/s (736–872) | +70.8% | 2518.6 MB/s (2425–2574) | 1526.9 MB/s (1499–1675) | +64.9% | 3.17 / 3.28 ms |
| `anytls` | 1773.8 MB/s (1551–2037) | 1587.9 MB/s (1437–1698) | +11.7% | 2345.2 MB/s (2328–2635) | 2052.5 MB/s (2035–2170) | +14.3% | 2.23 / 2.73 ms |
| `tuic` | 562.9 MB/s (552–587) | 436.0 MB/s (422–447) | +29.1% | 595.8 MB/s (475–618) | 459.0 MB/s (451–468) | +29.8% | 2.55 / 2.54 ms |
| `naive` | 1801.9 MB/s (1551–2033) | 939.7 MB/s (896–1049) | +91.7% | 1896.0 MB/s (1811–2073) | 827.5 MB/s (767–872) | +129.1% | 2.73 / 4.83 ms |
| `http` | 5155.7 MB/s (4368–5188) | 5439.6 MB/s (5269–5525) | -5.2% | 5337.4 MB/s (4917–5642) | 5857.8 MB/s (5182–5980) | -8.9% | 3.83 / 3.55 ms |
| `socks` | 5008.2 MB/s (4259–5420) | 4783.9 MB/s (3973–5603) | +4.7% | 5525.1 MB/s (5217–5682) | 3206.3 MB/s (2902–5844) | +72.3% | 3.59 / 3.27 ms |
| `shadowtls` | 772.1 MB/s (761–928) | 593.6 MB/s (592–624) | +30.1% | 1262.8 MB/s (1183–1317) | 1011.8 MB/s (982–1068) | +24.8% | 15.77 / 17.39 ms |
| `shadowtls-ss2022` | 778.7 MB/s (769–815) | 731.4 MB/s (700–760) | +6.5% | 1277.2 MB/s (1180–1303) | 1110.9 MB/s (1074–1118) | +15.0% | 17.38 / 18.18 ms |
| `shadowtls-snell-v6` | 806.1 MB/s (748–808) | 562.3 MB/s (532–576) | +43.3% | 1246.5 MB/s (1233–1289) | 890.4 MB/s (847–948) | +40.0% | 16.42 / 19.79 ms |
| `shadowtls-vless-plain` | 763.4 MB/s (743–809) | 664.5 MB/s (416–688) | +14.9% | 1183.2 MB/s (1127–1365) | 1097.5 MB/s (1067–1204) | +7.8% | 17.24 / 18.88 ms |
| `shadowtls-vmess` | 808.7 MB/s (797–831) | 539.5 MB/s (398–583) | +49.9% | 1249.9 MB/s (1173–1278) | 935.1 MB/s (878–978) | +33.7% | 18.38 / 20.33 ms |
| `shadowtls-trojan` | 792.5 MB/s (747–947) | 615.9 MB/s (577–624) | +28.7% | 1293.2 MB/s (1215–1315) | 979.0 MB/s (892–989) | +32.1% | 20.12 / 16.90 ms |
| `trusttunnel-h2` | 1482.1 MB/s (1448–1540) | N/A | N/A | 2226.1 MB/s (2186–2304) | N/A | N/A | 2.68 / N/A ms |
| `trusttunnel-h3` | 602.6 MB/s (554–666) | N/A | N/A | 1037.9 MB/s (975–1079) | N/A | N/A | 3.00 / N/A ms |
