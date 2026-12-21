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
| `ss-aes256` | **1998.0 MB/s (1960–2258)** | 583.6 MB/s (557–607) | +242.4% | **2654.6 MB/s (2356–2787)** | 1053.4 MB/s (966–1163) | +152.0% | 3.51 / 4.47 ms |
| `ss-chacha20` | **1227.9 MB/s (943–1266)** | 544.8 MB/s (512–564) | +125.4% | **1478.4 MB/s (1344–1642)** | 885.9 MB/s (845–926) | +66.9% | 3.34 / 5.38 ms |
| `ss-2022` | **2284.7 MB/s (1881–2352)** | 1235.8 MB/s (1192–1307) | +84.9% | **2761.2 MB/s (2571–2993)** | 1707.4 MB/s (1672–1783) | +61.7% | 3.21 / 5.12 ms |
| `ss-2022-multi` | **2232.5 MB/s (1808–2333)** | 1271.4 MB/s (1107–1357) | +75.6% | **2675.9 MB/s (2625–2860)** | 1702.8 MB/s (1583–1756) | +57.1% | 3.49 / 4.24 ms |
| `vless-plain` | **4564.6 MB/s (4136–4586)** | 2847.9 MB/s (2719–2865) | +60.3% | **5182.7 MB/s (4860–5280)** | 3527.0 MB/s (3405–3819) | +46.9% | 3.47 / 4.48 ms |
| `vless-tls-vision` | **1770.7 MB/s (1706–1915)** | 714.6 MB/s (689–800) | +147.8% | **2438.2 MB/s (2407–2522)** | 1109.7 MB/s (1074–1203) | +119.7% | 10.71 / 12.91 ms |
| `vless-reality-vision` | **953.9 MB/s (918–1067)** | 685.6 MB/s (671–735) | +39.1% | **2235.7 MB/s (2064–2300)** | 1067.0 MB/s (948–1153) | +109.5% | 6.87 / 25.52 ms |
| `trojan-tls` | **1979.1 MB/s (1952–2054)** | 754.9 MB/s (698–793) | +162.2% | **2706.3 MB/s (2383–2781)** | 1223.4 MB/s (1115–1283) | +121.2% | 7.67 / 14.30 ms |
| `hysteria2` | **529.6 MB/s (462–575)** | 400.7 MB/s (394–418) | +32.2% | **538.3 MB/s (525–562)** | 363.3 MB/s (351–420) | +48.2% | 3.64 / 4.23 ms |
| `snell-v6` | **1601.1 MB/s (1592–1644)** | 480.4 MB/s (474–530) | +233.3% | **2470.5 MB/s (2299–2501)** | 966.5 MB/s (845–980) | +155.6% | 4.65 / 4.74 ms |
| `vmess` | **1114.8 MB/s (1037–1577)** | 612.9 MB/s (593–658) | +81.9% | **2018.3 MB/s (1856–2079)** | 1095.4 MB/s (1046–1147) | +84.2% | 3.21 / 5.52 ms |
| `anytls` | **1688.7 MB/s (1007–2064)** | 794.6 MB/s (780–897) | +112.5% | **1998.0 MB/s (1868–2225)** | 1387.0 MB/s (1332–1423) | +44.1% | 3.47 / 6.25 ms |
| `tuic` | **454.3 MB/s (419–500)** | 416.3 MB/s (406–418) | +9.1% | **487.6 MB/s (484–496)** | 388.6 MB/s (380–401) | +25.5% | 2.68 / 4.79 ms |
| `naive` | **1248.5 MB/s (1173–1315)** | 457.7 MB/s (426–470) | +172.8% | **1468.8 MB/s (1433–1566)** | 567.4 MB/s (546–579) | +158.8% | 3.14 / 8.37 ms |
| `http` | **4433.4 MB/s (4050–4676)** | 4268.9 MB/s (4188–4402) | +3.9% | **5157.6 MB/s (5115–5275)** | 4908.7 MB/s (4660–5091) | +5.1% | 3.25 / 4.12 ms |
| `socks` | **3083.2 MB/s (3067–3256)** | 4213.3 MB/s (4116–4343) | -26.8% | **4622.5 MB/s (4317–4948)** | 4803.2 MB/s (4749–5048) | -3.8% | 4.40 / 4.83 ms |
| `shadowtls` | **2203.5 MB/s (1999–2220)** | 359.8 MB/s (308–372) | +512.5% | **2779.6 MB/s (2476–2878)** | 572.2 MB/s (554–591) | +385.8% | 2.70 / 22.05 ms |
| `shadowtls-ss2022` | **2265.2 MB/s (2212–2307)** | 476.3 MB/s (440–487) | +375.6% | **2719.6 MB/s (2691–2958)** | 792.3 MB/s (693–842) | +243.2% | 3.24 / 27.88 ms |
| `shadowtls-snell-v6` | **1599.6 MB/s (1559–1630)** | 381.7 MB/s (380–397) | +319.1% | **2499.2 MB/s (2228–2572)** | 687.1 MB/s (643–693) | +263.7% | 3.90 / 24.52 ms |
| `shadowtls-vless-plain` | **4408.6 MB/s (4312–4572)** | 556.4 MB/s (458–574) | +692.3% | **4713.4 MB/s (4160–5153)** | 977.7 MB/s (945–1078) | +382.1% | 3.15 / 22.28 ms |
| `shadowtls-vmess` | **1180.0 MB/s (1121–1422)** | 362.4 MB/s (341–364) | +225.6% | **2099.1 MB/s (2046–2177)** | 609.4 MB/s (561–614) | +244.5% | 3.22 / 22.19 ms |
| `shadowtls-trojan` | **1848.5 MB/s (1834–1920)** | 437.0 MB/s (415–473) | +323.0% | **2732.6 MB/s (2602–2862)** | 699.7 MB/s (688–716) | +290.6% | 7.45 / 35.62 ms |
| `trusttunnel-h2` | **1088.5 MB/s (1057–1121)** | - | - | **1800.4 MB/s (1690–1824)** | - | - | 3.13 / - ms |
| `trusttunnel-h3` | **461.0 MB/s (406–470)** | - | - | **814.9 MB/s (779–904)** | - | - | 3.91 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1998.0 MB/s (1960–2258) | 994.5 MB/s (764–1075) | +100.9% | 2654.6 MB/s (2356–2787) | 1900.7 MB/s (1856–1983) | +39.7% |
| `ss-chacha20` | 1227.9 MB/s (943–1266) | 659.5 MB/s (612–797) | +86.2% | 1478.4 MB/s (1344–1642) | 1383.0 MB/s (1376–1419) | +6.9% |
| `ss-2022` | 2284.7 MB/s (1881–2352) | 1414.3 MB/s (1229–1444) | +61.5% | 2761.2 MB/s (2571–2993) | 2442.3 MB/s (2322–2509) | +13.1% |
| `ss-2022-multi` | 2232.5 MB/s (1808–2333) | N/A | N/A | 2675.9 MB/s (2625–2860) | N/A | N/A |
| `vless-plain` | 4564.6 MB/s (4136–4586) | 2942.3 MB/s (2725–3051) | +55.1% | 5182.7 MB/s (4860–5280) | 4139.6 MB/s (3962–4405) | +25.2% |
| `vless-tls-vision` | 1770.7 MB/s (1706–1915) | 1280.7 MB/s (1192–1718) | +38.3% | 2438.2 MB/s (2407–2522) | 2123.8 MB/s (2086–2210) | +14.8% |
| `vless-reality-vision` | 953.9 MB/s (918–1067) | 1154.2 MB/s (1052–1244) | -17.4% | 2235.7 MB/s (2064–2300) | 1941.2 MB/s (1857–2053) | +15.2% |
| `trojan-tls` | 1979.1 MB/s (1952–2054) | 1330.6 MB/s (1268–1497) | +48.7% | 2706.3 MB/s (2383–2781) | 2324.7 MB/s (2244–2408) | +16.4% |
| `hysteria2` | 529.6 MB/s (462–575) | 420.9 MB/s (402–427) | +25.8% | 538.3 MB/s (525–562) | 505.1 MB/s (491–514) | +6.6% |
| `snell-v6` | 1601.1 MB/s (1592–1644) | 1204.7 MB/s (1036–1249) | +32.9% | 2470.5 MB/s (2299–2501) | 2001.4 MB/s (1915–2096) | +23.4% |
| `vmess` | 1114.8 MB/s (1037–1577) | N/A | N/A | 2018.3 MB/s (1856–2079) | N/A | N/A |
| `anytls` | 1688.7 MB/s (1007–2064) | N/A | N/A | 1998.0 MB/s (1868–2225) | N/A | N/A |
| `tuic` | 454.3 MB/s (419–500) | N/A | N/A | 487.6 MB/s (484–496) | N/A | N/A |
| `naive` | 1248.5 MB/s (1173–1315) | N/A | N/A | 1468.8 MB/s (1433–1566) | N/A | N/A |
| `http` | 4433.4 MB/s (4050–4676) | N/A | N/A | 5157.6 MB/s (5115–5275) | N/A | N/A |
| `socks` | 3083.2 MB/s (3067–3256) | N/A | N/A | 4622.5 MB/s (4317–4948) | N/A | N/A |
| `shadowtls` | 2203.5 MB/s (1999–2220) | N/A | N/A | 2779.6 MB/s (2476–2878) | N/A | N/A |
| `shadowtls-ss2022` | 2265.2 MB/s (2212–2307) | N/A | N/A | 2719.6 MB/s (2691–2958) | N/A | N/A |
| `shadowtls-snell-v6` | 1599.6 MB/s (1559–1630) | N/A | N/A | 2499.2 MB/s (2228–2572) | N/A | N/A |
| `shadowtls-vless-plain` | 4408.6 MB/s (4312–4572) | N/A | N/A | 4713.4 MB/s (4160–5153) | N/A | N/A |
| `shadowtls-vmess` | 1180.0 MB/s (1121–1422) | N/A | N/A | 2099.1 MB/s (2046–2177) | N/A | N/A |
| `shadowtls-trojan` | 1848.5 MB/s (1834–1920) | N/A | N/A | 2732.6 MB/s (2602–2862) | N/A | N/A |
| `trusttunnel-h2` | 1088.5 MB/s (1057–1121) | N/A | N/A | 1800.4 MB/s (1690–1824) | N/A | N/A |
| `trusttunnel-h3` | 461.0 MB/s (406–470) | N/A | N/A | 814.9 MB/s (779–904) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1088.5 MB/s (1057–1121) | 496.2 MB/s (464–502) | +119.4% | 1800.4 MB/s (1690–1824) | 601.7 MB/s (575–637) | +199.2% | 3.13 / 3.69 ms | 0.625 / 3.156 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1998.0 MB/s (1960–2258) | 1216.0 MB/s (1123–1268) | +64.3% | 2654.6 MB/s (2356–2787) | 2211.3 MB/s (2101–2257) | +20.0% | 3.51 / 4.47 ms |
| `ss-chacha20` | 1227.9 MB/s (943–1266) | 976.4 MB/s (844–982) | +25.8% | 1478.4 MB/s (1344–1642) | 1375.0 MB/s (1333–1379) | +7.5% | 3.34 / 4.06 ms |
| `ss-2022` | 2284.7 MB/s (1881–2352) | 1669.2 MB/s (1662–1698) | +36.9% | 2761.2 MB/s (2571–2993) | 2597.7 MB/s (2530–2643) | +6.3% | 3.21 / 3.70 ms |
| `ss-2022-multi` | 2232.5 MB/s (1808–2333) | 1956.5 MB/s (1597–1985) | +14.1% | 2675.9 MB/s (2625–2860) | 2579.2 MB/s (2507–2696) | +3.7% | 3.49 / 3.52 ms |
| `vless-plain` | 4564.6 MB/s (4136–4586) | 1821.9 MB/s (1134–1871) | +150.5% | 5182.7 MB/s (4860–5280) | 3147.7 MB/s (1784–3530) | +64.7% | 3.47 / 3.68 ms |
| `vless-tls-vision` | 1770.7 MB/s (1706–1915) | 1260.5 MB/s (1183–1329) | +40.5% | 2438.2 MB/s (2407–2522) | 2036.9 MB/s (1964–2116) | +19.7% | 10.71 / 8.77 ms |
| `vless-reality-vision` | 953.9 MB/s (918–1067) | N/A | N/A | 2235.7 MB/s (2064–2300) | N/A | N/A | 6.87 / N/A ms |
| `trojan-tls` | 1979.1 MB/s (1952–2054) | 1600.7 MB/s (1575–1697) | +23.6% | 2706.3 MB/s (2383–2781) | 2344.5 MB/s (2081–2417) | +15.4% | 7.67 / 5.64 ms |
| `hysteria2` | 529.6 MB/s (462–575) | 552.7 MB/s (493–581) | -4.2% | 538.3 MB/s (525–562) | 529.6 MB/s (516–551) | +1.6% | 3.64 / 3.57 ms |
| `snell-v6` | 1601.1 MB/s (1592–1644) | 1387.5 MB/s (1192–1486) | +15.4% | 2470.5 MB/s (2299–2501) | 2024.6 MB/s (1876–2101) | +22.0% | 4.65 / 4.29 ms |
| `vmess` | 1114.8 MB/s (1037–1577) | N/A | N/A | 2018.3 MB/s (1856–2079) | N/A | N/A | 3.21 / N/A ms |
| `anytls` | 1688.7 MB/s (1007–2064) | N/A | N/A | 1998.0 MB/s (1868–2225) | N/A | N/A | 3.47 / N/A ms |
| `tuic` | 454.3 MB/s (419–500) | N/A | N/A | 487.6 MB/s (484–496) | N/A | N/A | 2.68 / N/A ms |
| `naive` | 1248.5 MB/s (1173–1315) | N/A | N/A | 1468.8 MB/s (1433–1566) | N/A | N/A | 3.14 / N/A ms |
| `http` | 4433.4 MB/s (4050–4676) | N/A | N/A | 5157.6 MB/s (5115–5275) | N/A | N/A | 3.25 / N/A ms |
| `socks` | 3083.2 MB/s (3067–3256) | N/A | N/A | 4622.5 MB/s (4317–4948) | N/A | N/A | 4.40 / N/A ms |
| `shadowtls` | 2203.5 MB/s (1999–2220) | N/A | N/A | 2779.6 MB/s (2476–2878) | N/A | N/A | 2.70 / N/A ms |
| `shadowtls-ss2022` | 2265.2 MB/s (2212–2307) | N/A | N/A | 2719.6 MB/s (2691–2958) | N/A | N/A | 3.24 / N/A ms |
| `shadowtls-snell-v6` | 1599.6 MB/s (1559–1630) | N/A | N/A | 2499.2 MB/s (2228–2572) | N/A | N/A | 3.90 / N/A ms |
| `shadowtls-vless-plain` | 4408.6 MB/s (4312–4572) | N/A | N/A | 4713.4 MB/s (4160–5153) | N/A | N/A | 3.15 / N/A ms |
| `shadowtls-vmess` | 1180.0 MB/s (1121–1422) | N/A | N/A | 2099.1 MB/s (2046–2177) | N/A | N/A | 3.22 / N/A ms |
| `shadowtls-trojan` | 1848.5 MB/s (1834–1920) | N/A | N/A | 2732.6 MB/s (2602–2862) | N/A | N/A | 7.45 / N/A ms |
| `trusttunnel-h2` | 1088.5 MB/s (1057–1121) | N/A | N/A | 1800.4 MB/s (1690–1824) | N/A | N/A | 3.13 / N/A ms |
| `trusttunnel-h3` | 461.0 MB/s (406–470) | N/A | N/A | 814.9 MB/s (779–904) | N/A | N/A | 3.91 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1998.0 MB/s (1960–2258) | 702.6 MB/s (643–751) | +184.4% | 2654.6 MB/s (2356–2787) | 1354.7 MB/s (1211–1433) | +96.0% | 3.51 / 4.10 ms |
| `ss-chacha20` | 1227.9 MB/s (943–1266) | 588.5 MB/s (577–650) | +108.7% | 1478.4 MB/s (1344–1642) | 1110.6 MB/s (1015–1229) | +33.1% | 3.34 / 3.16 ms |
| `ss-2022` | 2284.7 MB/s (1881–2352) | 1249.0 MB/s (1165–1342) | +82.9% | 2761.2 MB/s (2571–2993) | 2093.5 MB/s (1842–2207) | +31.9% | 3.21 / 3.89 ms |
| `ss-2022-multi` | 2232.5 MB/s (1808–2333) | 1278.1 MB/s (1177–1290) | +74.7% | 2675.9 MB/s (2625–2860) | 2058.2 MB/s (1936–2154) | +30.0% | 3.49 / 3.15 ms |
| `vless-plain` | 4564.6 MB/s (4136–4586) | 4256.5 MB/s (4087–4355) | +7.2% | 5182.7 MB/s (4860–5280) | 4571.3 MB/s (4242–4694) | +13.4% | 3.47 / 4.63 ms |
| `vless-tls-vision` | 1770.7 MB/s (1706–1915) | 726.2 MB/s (688–754) | +143.8% | 2438.2 MB/s (2407–2522) | 1362.1 MB/s (1314–1518) | +79.0% | 10.71 / 10.73 ms |
| `vless-reality-vision` | 953.9 MB/s (918–1067) | N/A | N/A | 2235.7 MB/s (2064–2300) | N/A | N/A | 6.87 / N/A ms |
| `trojan-tls` | 1979.1 MB/s (1952–2054) | 772.8 MB/s (742–778) | +156.1% | 2706.3 MB/s (2383–2781) | 1444.5 MB/s (1398–1522) | +87.4% | 7.67 / 7.74 ms |
| `hysteria2` | 529.6 MB/s (462–575) | 404.6 MB/s (395–421) | +30.9% | 538.3 MB/s (525–562) | 376.3 MB/s (370–381) | +43.0% | 3.64 / 3.08 ms |
| `snell-v6` | 1601.1 MB/s (1592–1644) | 644.6 MB/s (590–685) | +148.4% | 2470.5 MB/s (2299–2501) | 1299.5 MB/s (1262–1368) | +90.1% | 4.65 / 4.35 ms |
| `vmess` | 1114.8 MB/s (1037–1577) | 645.1 MB/s (559–722) | +72.8% | 2018.3 MB/s (1856–2079) | 1279.2 MB/s (1140–1313) | +57.8% | 3.21 / 4.03 ms |
| `anytls` | 1688.7 MB/s (1007–2064) | 1244.2 MB/s (1103–1323) | +35.7% | 1998.0 MB/s (1868–2225) | 1747.2 MB/s (1701–1784) | +14.4% | 3.47 / 6.36 ms |
| `tuic` | 454.3 MB/s (419–500) | 326.8 MB/s (326–327) | +39.0% | 487.6 MB/s (484–496) | 349.9 MB/s (341–357) | +39.4% | 2.68 / 3.66 ms |
| `naive` | 1248.5 MB/s (1173–1315) | N/A | N/A | 1468.8 MB/s (1433–1566) | N/A | N/A | 3.14 / N/A ms |
| `http` | 4433.4 MB/s (4050–4676) | 813.9 MB/s (795–998) | +444.7% | 5157.6 MB/s (5115–5275) | 2534.9 MB/s (2442–4348) | +103.5% | 3.25 / 3.43 ms |
| `socks` | 3083.2 MB/s (3067–3256) | 804.5 MB/s (778–931) | +283.2% | 4622.5 MB/s (4317–4948) | 2604.2 MB/s (2469–2652) | +77.5% | 4.40 / 3.91 ms |
| `shadowtls` | 2203.5 MB/s (1999–2220) | 489.7 MB/s (459–499) | +349.9% | 2779.6 MB/s (2476–2878) | 799.2 MB/s (771–849) | +247.8% | 2.70 / 21.89 ms |
| `shadowtls-ss2022` | 2265.2 MB/s (2212–2307) | 613.7 MB/s (600–653) | +269.1% | 2719.6 MB/s (2691–2958) | 920.3 MB/s (896–937) | +195.5% | 3.24 / 22.32 ms |
| `shadowtls-snell-v6` | 1599.6 MB/s (1559–1630) | 458.3 MB/s (451–471) | +249.1% | 2499.2 MB/s (2228–2572) | 739.3 MB/s (714–784) | +238.0% | 3.90 / 22.46 ms |
| `shadowtls-vless-plain` | 4408.6 MB/s (4312–4572) | 548.4 MB/s (535–553) | +704.0% | 4713.4 MB/s (4160–5153) | 956.0 MB/s (916–964) | +393.0% | 3.15 / 24.82 ms |
| `shadowtls-vmess` | 1180.0 MB/s (1121–1422) | 470.9 MB/s (454–480) | +150.6% | 2099.1 MB/s (2046–2177) | 775.3 MB/s (741–795) | +170.8% | 3.22 / 22.33 ms |
| `shadowtls-trojan` | 1848.5 MB/s (1834–1920) | 466.9 MB/s (441–477) | +295.9% | 2732.6 MB/s (2602–2862) | 791.0 MB/s (768–801) | +245.4% | 7.45 / 33.39 ms |
| `trusttunnel-h2` | 1088.5 MB/s (1057–1121) | N/A | N/A | 1800.4 MB/s (1690–1824) | N/A | N/A | 3.13 / N/A ms |
| `trusttunnel-h3` | 461.0 MB/s (406–470) | N/A | N/A | 814.9 MB/s (779–904) | N/A | N/A | 3.91 / N/A ms |
