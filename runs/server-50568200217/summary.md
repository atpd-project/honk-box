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
| `ss-aes256` | **2667.8 MB/s (2355–2805)** | 702.2 MB/s (613–754) | +279.9% | **2796.7 MB/s (2738–3194)** | 1234.1 MB/s (1197–1327) | +126.6% | 3.10 / 3.83 ms |
| `ss-chacha20` | **1231.9 MB/s (1176–1350)** | 625.6 MB/s (586–641) | +96.9% | **1666.9 MB/s (1602–1832)** | 1174.8 MB/s (1128–1207) | +41.9% | 2.67 / 4.91 ms |
| `ss-2022` | **2606.8 MB/s (2558–2821)** | 1417.3 MB/s (1324–1456) | +83.9% | **3101.8 MB/s (2990–3321)** | 1989.2 MB/s (1810–2100) | +55.9% | 2.70 / 4.62 ms |
| `ss-2022-multi` | **2675.2 MB/s (2416–2760)** | 1432.8 MB/s (1318–1449) | +86.7% | **3170.0 MB/s (3058–3232)** | 1927.0 MB/s (1869–1945) | +64.5% | 2.64 / 3.16 ms |
| `vless-plain` | **4557.4 MB/s (4437–4725)** | 3054.8 MB/s (2915–3110) | +49.2% | **4785.1 MB/s (4714–5180)** | 3790.8 MB/s (3472–4225) | +26.2% | 2.44 / 3.32 ms |
| `vless-tls-vision` | **2230.8 MB/s (2163–2404)** | 845.7 MB/s (814–957) | +163.8% | **2823.8 MB/s (2774–2898)** | 1310.6 MB/s (1260–1396) | +115.5% | 5.99 / 13.65 ms |
| `vless-reality-vision` | **1262.4 MB/s (1246–1474)** | 830.8 MB/s (820–937) | +52.0% | **2507.5 MB/s (2235–2561)** | 1251.7 MB/s (1134–1304) | +100.3% | 6.19 / 20.63 ms |
| `trojan-tls` | **2468.7 MB/s (2430–2528)** | 848.8 MB/s (822–897) | +190.8% | **3139.1 MB/s (2965–3204)** | 1402.6 MB/s (1320–1440) | +123.8% | 5.79 / 15.46 ms |
| `hysteria2` | **677.2 MB/s (587–740)** | 480.6 MB/s (461–518) | +40.9% | **661.5 MB/s (628–674)** | 446.3 MB/s (437–460) | +48.2% | 2.62 / 3.43 ms |
| `snell-v6` | **1824.0 MB/s (1720–1860)** | 510.8 MB/s (505–555) | +257.1% | **2729.8 MB/s (2586–2872)** | 1052.3 MB/s (1010–1123) | +159.4% | 2.51 / 3.61 ms |
| `vmess` | **1550.3 MB/s (1418–1742)** | 668.7 MB/s (640–689) | +131.8% | **2291.9 MB/s (2213–2416)** | 1166.4 MB/s (1094–1291) | +96.5% | 2.93 / 2.99 ms |
| `anytls` | **1828.7 MB/s (1311–2046)** | 971.1 MB/s (871–1035) | +88.3% | **2477.7 MB/s (1963–2658)** | 1620.7 MB/s (1446–1671) | +52.9% | 1.99 / 6.47 ms |
| `tuic` | **555.8 MB/s (498–592)** | 495.2 MB/s (470–539) | +12.3% | **552.8 MB/s (542–574)** | 466.2 MB/s (441–474) | +18.6% | 2.77 / 3.09 ms |
| `naive` | **1736.7 MB/s (1539–1753)** | 547.8 MB/s (542–566) | +217.1% | **1645.9 MB/s (1591–1846)** | 679.5 MB/s (667–692) | +142.2% | 3.10 / 5.45 ms |
| `http` | **4866.2 MB/s (4210–4970)** | 4584.9 MB/s (4378–4677) | +6.1% | **5016.6 MB/s (5007–5484)** | 4913.5 MB/s (4813–5042) | +2.1% | 2.90 / 3.01 ms |
| `socks` | **4875.7 MB/s (4698–4977)** | 4471.8 MB/s (3991–4669) | +9.0% | **5216.4 MB/s (4828–5377)** | 4562.9 MB/s (4418–4790) | +14.3% | 3.48 / 4.32 ms |
| `shadowtls` | **2555.3 MB/s (2317–2683)** | 407.6 MB/s (374–409) | +527.0% | **3115.2 MB/s (2915–3268)** | 637.1 MB/s (615–672) | +389.0% | 2.75 / 39.78 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2667.8 MB/s (2355–2805) | 1251.4 MB/s (1023–1259) | +113.2% | 2796.7 MB/s (2738–3194) | 2155.4 MB/s (1933–2393) | +29.8% |
| `ss-chacha20` | 1231.9 MB/s (1176–1350) | 754.9 MB/s (735–763) | +63.2% | 1666.9 MB/s (1602–1832) | 1568.2 MB/s (1523–1615) | +6.3% |
| `ss-2022` | 2606.8 MB/s (2558–2821) | 1401.3 MB/s (1364–1624) | +86.0% | 3101.8 MB/s (2990–3321) | 2653.0 MB/s (2627–2805) | +16.9% |
| `ss-2022-multi` | 2675.2 MB/s (2416–2760) | N/A | N/A | 3170.0 MB/s (3058–3232) | N/A | N/A |
| `vless-plain` | 4557.4 MB/s (4437–4725) | 2591.4 MB/s (2432–3104) | +75.9% | 4785.1 MB/s (4714–5180) | 4333.8 MB/s (4149–4507) | +10.4% |
| `vless-tls-vision` | 2230.8 MB/s (2163–2404) | 1617.1 MB/s (1575–1821) | +37.9% | 2823.8 MB/s (2774–2898) | 2410.3 MB/s (2270–2432) | +17.2% |
| `vless-reality-vision` | 1262.4 MB/s (1246–1474) | N/A | N/A | 2507.5 MB/s (2235–2561) | N/A | N/A |
| `trojan-tls` | 2468.7 MB/s (2430–2528) | 1620.6 MB/s (1522–2006) | +52.3% | 3139.1 MB/s (2965–3204) | 2728.2 MB/s (2697–2844) | +15.1% |
| `hysteria2` | 677.2 MB/s (587–740) | 543.4 MB/s (506–567) | +24.6% | 661.5 MB/s (628–674) | 568.4 MB/s (560–592) | +16.4% |
| `snell-v6` | 1824.0 MB/s (1720–1860) | 1115.2 MB/s (1069–1132) | +63.6% | 2729.8 MB/s (2586–2872) | 2096.3 MB/s (1858–2195) | +30.2% |
| `vmess` | 1550.3 MB/s (1418–1742) | N/A | N/A | 2291.9 MB/s (2213–2416) | N/A | N/A |
| `anytls` | 1828.7 MB/s (1311–2046) | N/A | N/A | 2477.7 MB/s (1963–2658) | N/A | N/A |
| `tuic` | 555.8 MB/s (498–592) | N/A | N/A | 552.8 MB/s (542–574) | N/A | N/A |
| `naive` | 1736.7 MB/s (1539–1753) | N/A | N/A | 1645.9 MB/s (1591–1846) | N/A | N/A |
| `http` | 4866.2 MB/s (4210–4970) | N/A | N/A | 5016.6 MB/s (5007–5484) | N/A | N/A |
| `socks` | 4875.7 MB/s (4698–4977) | N/A | N/A | 5216.4 MB/s (4828–5377) | N/A | N/A |
| `shadowtls` | 2555.3 MB/s (2317–2683) | N/A | N/A | 3115.2 MB/s (2915–3268) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2667.8 MB/s (2355–2805) | 1516.1 MB/s (1448–1567) | +76.0% | 2796.7 MB/s (2738–3194) | 2474.0 MB/s (2359–2541) | +13.0% | 3.10 / 2.97 ms |
| `ss-chacha20` | 1231.9 MB/s (1176–1350) | 1007.2 MB/s (944–1052) | +22.3% | 1666.9 MB/s (1602–1832) | 1550.4 MB/s (1546–1636) | +7.5% | 2.67 / 3.04 ms |
| `ss-2022` | 2606.8 MB/s (2558–2821) | 2202.8 MB/s (1896–2243) | +18.3% | 3101.8 MB/s (2990–3321) | 3006.2 MB/s (2919–3078) | +3.2% | 2.70 / 3.19 ms |
| `ss-2022-multi` | 2675.2 MB/s (2416–2760) | 2089.7 MB/s (1815–2107) | +28.0% | 3170.0 MB/s (3058–3232) | 2858.3 MB/s (2681–3001) | +10.9% | 2.64 / 2.58 ms |
| `vless-plain` | 4557.4 MB/s (4437–4725) | 2141.6 MB/s (2049–2306) | +112.8% | 4785.1 MB/s (4714–5180) | 3647.3 MB/s (3574–3697) | +31.2% | 2.44 / 3.04 ms |
| `vless-tls-vision` | 2230.8 MB/s (2163–2404) | 1576.0 MB/s (1502–1643) | +41.5% | 2823.8 MB/s (2774–2898) | 2369.9 MB/s (2292–2435) | +19.2% | 5.99 / 5.64 ms |
| `vless-reality-vision` | 1262.4 MB/s (1246–1474) | N/A | N/A | 2507.5 MB/s (2235–2561) | N/A | N/A | 6.19 / N/A ms |
| `trojan-tls` | 2468.7 MB/s (2430–2528) | 2029.7 MB/s (1893–2051) | +21.6% | 3139.1 MB/s (2965–3204) | 2851.6 MB/s (2594–2864) | +10.1% | 5.79 / 7.80 ms |
| `hysteria2` | 677.2 MB/s (587–740) | 663.0 MB/s (609–731) | +2.1% | 661.5 MB/s (628–674) | 656.7 MB/s (643–658) | +0.7% | 2.62 / 3.01 ms |
| `snell-v6` | 1824.0 MB/s (1720–1860) | 1617.5 MB/s (1570–1711) | +12.8% | 2729.8 MB/s (2586–2872) | 2346.3 MB/s (2281–2414) | +16.3% | 2.51 / 3.33 ms |
| `vmess` | 1550.3 MB/s (1418–1742) | N/A | N/A | 2291.9 MB/s (2213–2416) | N/A | N/A | 2.93 / N/A ms |
| `anytls` | 1828.7 MB/s (1311–2046) | N/A | N/A | 2477.7 MB/s (1963–2658) | N/A | N/A | 1.99 / N/A ms |
| `tuic` | 555.8 MB/s (498–592) | N/A | N/A | 552.8 MB/s (542–574) | N/A | N/A | 2.77 / N/A ms |
| `naive` | 1736.7 MB/s (1539–1753) | N/A | N/A | 1645.9 MB/s (1591–1846) | N/A | N/A | 3.10 / N/A ms |
| `http` | 4866.2 MB/s (4210–4970) | N/A | N/A | 5016.6 MB/s (5007–5484) | N/A | N/A | 2.90 / N/A ms |
| `socks` | 4875.7 MB/s (4698–4977) | N/A | N/A | 5216.4 MB/s (4828–5377) | N/A | N/A | 3.48 / N/A ms |
| `shadowtls` | 2555.3 MB/s (2317–2683) | N/A | N/A | 3115.2 MB/s (2915–3268) | N/A | N/A | 2.75 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2667.8 MB/s (2355–2805) | 792.1 MB/s (721–860) | +236.8% | 2796.7 MB/s (2738–3194) | 1646.4 MB/s (1452–1683) | +69.9% | 3.10 / 2.86 ms |
| `ss-chacha20` | 1231.9 MB/s (1176–1350) | 661.9 MB/s (646–680) | +86.1% | 1666.9 MB/s (1602–1832) | 1318.8 MB/s (1204–1332) | +26.4% | 2.67 / 2.54 ms |
| `ss-2022` | 2606.8 MB/s (2558–2821) | 1441.1 MB/s (1362–1463) | +80.9% | 3101.8 MB/s (2990–3321) | 2438.2 MB/s (2333–2501) | +27.2% | 2.70 / 3.39 ms |
| `ss-2022-multi` | 2675.2 MB/s (2416–2760) | 1468.4 MB/s (1459–1558) | +82.2% | 3170.0 MB/s (3058–3232) | 2416.1 MB/s (2263–2469) | +31.2% | 2.64 / 2.73 ms |
| `vless-plain` | 4557.4 MB/s (4437–4725) | 4400.0 MB/s (3971–4795) | +3.6% | 4785.1 MB/s (4714–5180) | 4965.7 MB/s (4522–5146) | -3.6% | 2.44 / 3.72 ms |
| `vless-tls-vision` | 2230.8 MB/s (2163–2404) | 899.8 MB/s (831–988) | +147.9% | 2823.8 MB/s (2774–2898) | 1650.1 MB/s (1501–1784) | +71.1% | 5.99 / 5.85 ms |
| `vless-reality-vision` | 1262.4 MB/s (1246–1474) | N/A | N/A | 2507.5 MB/s (2235–2561) | N/A | N/A | 6.19 / N/A ms |
| `trojan-tls` | 2468.7 MB/s (2430–2528) | 944.0 MB/s (908–966) | +161.5% | 3139.1 MB/s (2965–3204) | 1746.3 MB/s (1651–1838) | +79.8% | 5.79 / 10.61 ms |
| `hysteria2` | 677.2 MB/s (587–740) | 503.5 MB/s (490–515) | +34.5% | 661.5 MB/s (628–674) | 459.6 MB/s (442–465) | +43.9% | 2.62 / 3.00 ms |
| `snell-v6` | 1824.0 MB/s (1720–1860) | 670.6 MB/s (638–789) | +172.0% | 2729.8 MB/s (2586–2872) | 1438.0 MB/s (1418–1581) | +89.8% | 2.51 / 3.78 ms |
| `vmess` | 1550.3 MB/s (1418–1742) | 802.8 MB/s (687–843) | +93.1% | 2291.9 MB/s (2213–2416) | 1439.6 MB/s (1409–1625) | +59.2% | 2.93 / 3.81 ms |
| `anytls` | 1828.7 MB/s (1311–2046) | 1564.1 MB/s (1275–1636) | +16.9% | 2477.7 MB/s (1963–2658) | 2052.1 MB/s (1959–2063) | +20.7% | 1.99 / 4.71 ms |
| `tuic` | 555.8 MB/s (498–592) | 411.8 MB/s (390–441) | +35.0% | 552.8 MB/s (542–574) | 399.2 MB/s (392–418) | +38.5% | 2.77 / 3.06 ms |
| `naive` | 1736.7 MB/s (1539–1753) | N/A | N/A | 1645.9 MB/s (1591–1846) | N/A | N/A | 3.10 / N/A ms |
| `http` | 4866.2 MB/s (4210–4970) | 4755.4 MB/s (3571–4837) | +2.3% | 5016.6 MB/s (5007–5484) | 5160.2 MB/s (5099–5588) | -2.8% | 2.90 / 2.71 ms |
| `socks` | 4875.7 MB/s (4698–4977) | 884.2 MB/s (836–960) | +451.4% | 5216.4 MB/s (4828–5377) | 2444.5 MB/s (1566–2611) | +113.4% | 3.48 / 2.88 ms |
| `shadowtls` | 2555.3 MB/s (2317–2683) | 540.0 MB/s (532–557) | +373.2% | 3115.2 MB/s (2915–3268) | 903.8 MB/s (862–909) | +244.7% | 2.75 / 29.36 ms |
