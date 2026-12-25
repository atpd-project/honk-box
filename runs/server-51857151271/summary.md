## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2204.2 MB/s (1974–2321)** | 845.1 MB/s (802–863) | +160.8% | **2766.9 MB/s (2293–2820)** | 1524.5 MB/s (1459–1567) | +81.5% | 2.64 / 5.68 ms |
| `ss-chacha20` | **1247.9 MB/s (1150–1342)** | 753.0 MB/s (704–772) | +65.7% | **1409.4 MB/s (1375–1692)** | 1250.4 MB/s (1127–1366) | +12.7% | 2.86 / 3.33 ms |
| `ss-2022` | **2355.0 MB/s (2174–2546)** | 1581.4 MB/s (1465–1595) | +48.9% | **2983.4 MB/s (2620–3249)** | 2149.8 MB/s (2022–2325) | +38.8% | 2.69 / 3.83 ms |
| `ss-2022-multi` | **2309.4 MB/s (2095–2451)** | 1700.8 MB/s (1675–1753) | +35.8% | **3006.3 MB/s (2774–3014)** | 2247.1 MB/s (2147–2389) | +33.8% | 2.65 / 3.91 ms |
| `vless-plain` | **4279.8 MB/s (4011–4398)** | 2611.0 MB/s (2542–3003) | +63.9% | **5272.7 MB/s (4577–5312)** | 3748.8 MB/s (3567–4121) | +40.7% | 4.22 / 3.86 ms |
| `vless-tls-vision` | **2054.5 MB/s (2023–2101)** | 1087.8 MB/s (1014–1171) | +88.9% | **2569.1 MB/s (2479–2694)** | 1644.6 MB/s (1387–1698) | +56.2% | 6.21 / 9.56 ms |
| `vless-reality-vision` | **2287.9 MB/s (1759–2377)** | 911.6 MB/s (900–1047) | +151.0% | **2444.3 MB/s (2277–2495)** | 1537.9 MB/s (1399–1602) | +58.9% | 7.51 / 16.32 ms |
| `trojan-tls` | **2262.0 MB/s (1934–2391)** | 1018.8 MB/s (1002–1112) | +122.0% | **2695.6 MB/s (2639–2706)** | 1708.6 MB/s (1652–1785) | +57.8% | 6.21 / 13.21 ms |
| `hysteria2` | **635.4 MB/s (541–697)** | 508.9 MB/s (489–553) | +24.8% | **647.0 MB/s (633–675)** | 456.4 MB/s (448–477) | +41.8% | 2.79 / 3.78 ms |
| `snell-v6` | **1964.9 MB/s (1858–2031)** | 768.7 MB/s (750–848) | +155.6% | **2515.5 MB/s (2382–2579)** | 1414.3 MB/s (1242–1489) | +77.9% | 3.07 / 4.11 ms |
| `vmess` | **1470.3 MB/s (1408–1538)** | 924.3 MB/s (880–978) | +59.1% | **2225.4 MB/s (2086–2253)** | 1626.8 MB/s (1566–1719) | +36.8% | 3.20 / 5.86 ms |
| `anytls` | **1422.7 MB/s (950–1471)** | 997.9 MB/s (955–1029) | +42.6% | **1900.2 MB/s (1591–2006)** | 1790.6 MB/s (1663–2000) | +6.1% | 2.90 / 6.32 ms |
| `tuic` | **561.8 MB/s (507–595)** | 529.2 MB/s (499–545) | +6.2% | **595.5 MB/s (565–597)** | 468.2 MB/s (404–485) | +27.2% | 3.11 / 3.15 ms |
| `naive` | **1475.1 MB/s (1109–1587)** | 730.9 MB/s (683–738) | +101.8% | **1504.5 MB/s (1416–1641)** | 867.9 MB/s (843–983) | +73.4% | 3.21 / 5.58 ms |
| `http` | **3385.7 MB/s (3031–3903)** | 4007.6 MB/s (3445–4330) | -15.5% | **4280.8 MB/s (4130–4523)** | 5135.2 MB/s (4708–5266) | -16.6% | 3.48 / 3.12 ms |
| `socks` | **4055.8 MB/s (3676–4177)** | 3728.2 MB/s (3490–3863) | +8.8% | **4899.7 MB/s (4740–5445)** | 4868.2 MB/s (4724–5017) | +0.6% | 2.93 / 3.65 ms |
| `shadowtls` | **819.8 MB/s (800–928)** | 503.8 MB/s (463–520) | +62.7% | **1056.9 MB/s (1037–1088)** | 797.6 MB/s (690–813) | +32.5% | 18.70 / 20.50 ms |
| `shadowtls-ss2022` | **839.7 MB/s (806–865)** | 554.1 MB/s (336–617) | +51.5% | **1118.1 MB/s (1059–1128)** | 947.9 MB/s (830–987) | +18.0% | 19.27 / 25.22 ms |
| `shadowtls-snell-v6` | **822.8 MB/s (820–850)** | 440.6 MB/s (418–453) | +86.7% | **1093.3 MB/s (1003–1131)** | 755.4 MB/s (745–787) | +44.7% | 20.38 / 22.11 ms |
| `shadowtls-vless-plain` | **756.4 MB/s (752–803)** | 672.8 MB/s (653–700) | +12.4% | **1143.6 MB/s (1134–1193)** | 1073.4 MB/s (1037–1176) | +6.5% | 17.13 / 21.34 ms |
| `shadowtls-vmess` | **793.8 MB/s (753–848)** | 495.0 MB/s (467–541) | +60.4% | **1057.2 MB/s (1035–1081)** | 791.1 MB/s (759–860) | +33.6% | 18.71 / 23.40 ms |
| `shadowtls-trojan` | **828.6 MB/s (779–880)** | 569.4 MB/s (529–580) | +45.5% | **1118.4 MB/s (1092–1145)** | 844.5 MB/s (812–925) | +32.4% | 20.52 / 31.45 ms |
| `trusttunnel-h2` | **1577.5 MB/s (1477–1605)** | - | - | **2114.7 MB/s (2067–2153)** | - | - | 2.78 / - ms |
| `trusttunnel-h3` | **666.9 MB/s (547–740)** | - | - | **1044.6 MB/s (994–1110)** | - | - | 3.32 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2204.2 MB/s (1974–2321) | 1334.8 MB/s (1115–1468) | +65.1% | 2766.9 MB/s (2293–2820) | 2350.3 MB/s (2264–2527) | +17.7% |
| `ss-chacha20` | 1247.9 MB/s (1150–1342) | 810.8 MB/s (763–947) | +53.9% | 1409.4 MB/s (1375–1692) | 1453.8 MB/s (1413–1518) | -3.1% |
| `ss-2022` | 2355.0 MB/s (2174–2546) | 1515.5 MB/s (1220–1633) | +55.4% | 2983.4 MB/s (2620–3249) | 2571.9 MB/s (2283–2644) | +16.0% |
| `ss-2022-multi` | 2309.4 MB/s (2095–2451) | N/A | N/A | 3006.3 MB/s (2774–3014) | N/A | N/A |
| `vless-plain` | 4279.8 MB/s (4011–4398) | 3543.9 MB/s (3132–4258) | +20.8% | 5272.7 MB/s (4577–5312) | 4881.1 MB/s (4586–4996) | +8.0% |
| `vless-tls-vision` | 2054.5 MB/s (2023–2101) | 1551.0 MB/s (1412–1615) | +32.5% | 2569.1 MB/s (2479–2694) | 2481.9 MB/s (2351–2713) | +3.5% |
| `vless-reality-vision` | 2287.9 MB/s (1759–2377) | 1294.6 MB/s (1183–1333) | +76.7% | 2444.3 MB/s (2277–2495) | 1914.8 MB/s (1707–1994) | +27.7% |
| `trojan-tls` | 2262.0 MB/s (1934–2391) | 1377.5 MB/s (1290–1582) | +64.2% | 2695.6 MB/s (2639–2706) | 2382.2 MB/s (2196–2448) | +13.2% |
| `hysteria2` | 635.4 MB/s (541–697) | 475.8 MB/s (450–485) | +33.5% | 647.0 MB/s (633–675) | 552.4 MB/s (548–563) | +17.1% |
| `snell-v6` | 1964.9 MB/s (1858–2031) | 1192.9 MB/s (1180–1243) | +64.7% | 2515.5 MB/s (2382–2579) | 2052.2 MB/s (1889–2112) | +22.6% |
| `vmess` | 1470.3 MB/s (1408–1538) | N/A | N/A | 2225.4 MB/s (2086–2253) | N/A | N/A |
| `anytls` | 1422.7 MB/s (950–1471) | N/A | N/A | 1900.2 MB/s (1591–2006) | N/A | N/A |
| `tuic` | 561.8 MB/s (507–595) | N/A | N/A | 595.5 MB/s (565–597) | N/A | N/A |
| `naive` | 1475.1 MB/s (1109–1587) | N/A | N/A | 1504.5 MB/s (1416–1641) | N/A | N/A |
| `http` | 3385.7 MB/s (3031–3903) | N/A | N/A | 4280.8 MB/s (4130–4523) | N/A | N/A |
| `socks` | 4055.8 MB/s (3676–4177) | N/A | N/A | 4899.7 MB/s (4740–5445) | N/A | N/A |
| `shadowtls` | 819.8 MB/s (800–928) | N/A | N/A | 1056.9 MB/s (1037–1088) | N/A | N/A |
| `shadowtls-ss2022` | 839.7 MB/s (806–865) | N/A | N/A | 1118.1 MB/s (1059–1128) | N/A | N/A |
| `shadowtls-snell-v6` | 822.8 MB/s (820–850) | N/A | N/A | 1093.3 MB/s (1003–1131) | N/A | N/A |
| `shadowtls-vless-plain` | 756.4 MB/s (752–803) | N/A | N/A | 1143.6 MB/s (1134–1193) | N/A | N/A |
| `shadowtls-vmess` | 793.8 MB/s (753–848) | N/A | N/A | 1057.2 MB/s (1035–1081) | N/A | N/A |
| `shadowtls-trojan` | 828.6 MB/s (779–880) | N/A | N/A | 1118.4 MB/s (1092–1145) | N/A | N/A |
| `trusttunnel-h2` | 1577.5 MB/s (1477–1605) | N/A | N/A | 2114.7 MB/s (2067–2153) | N/A | N/A |
| `trusttunnel-h3` | 666.9 MB/s (547–740) | N/A | N/A | 1044.6 MB/s (994–1110) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1577.5 MB/s (1477–1605) | 623.0 MB/s (608–701) | +153.2% | 2114.7 MB/s (2067–2153) | 792.7 MB/s (772–893) | +166.8% | 2.78 / 3.32 ms | 0.562 / 2.188 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2204.2 MB/s (1974–2321) | 1671.1 MB/s (1400–1954) | +31.9% | 2766.9 MB/s (2293–2820) | 2492.6 MB/s (2287–2630) | +11.0% | 2.64 / 3.65 ms |
| `ss-chacha20` | 1247.9 MB/s (1150–1342) | 1196.6 MB/s (956–1219) | +4.3% | 1409.4 MB/s (1375–1692) | 1468.1 MB/s (1386–1622) | -4.0% | 2.86 / 3.12 ms |
| `ss-2022` | 2355.0 MB/s (2174–2546) | 2017.6 MB/s (1887–2167) | +16.7% | 2983.4 MB/s (2620–3249) | 2820.5 MB/s (2465–2955) | +5.8% | 2.69 / 3.26 ms |
| `ss-2022-multi` | 2309.4 MB/s (2095–2451) | 2188.7 MB/s (2183–2271) | +5.5% | 3006.3 MB/s (2774–3014) | 2745.6 MB/s (2729–3042) | +9.5% | 2.65 / 3.06 ms |
| `vless-plain` | 4279.8 MB/s (4011–4398) | 2487.9 MB/s (2383–2620) | +72.0% | 5272.7 MB/s (4577–5312) | 3762.0 MB/s (3604–4165) | +40.2% | 4.22 / 2.98 ms |
| `vless-tls-vision` | 2054.5 MB/s (2023–2101) | 1781.5 MB/s (1540–1891) | +15.3% | 2569.1 MB/s (2479–2694) | 2360.0 MB/s (2236–2457) | +8.9% | 6.21 / 4.60 ms |
| `vless-reality-vision` | 2287.9 MB/s (1759–2377) | N/A | N/A | 2444.3 MB/s (2277–2495) | N/A | N/A | 7.51 / N/A ms |
| `trojan-tls` | 2262.0 MB/s (1934–2391) | 1897.9 MB/s (1790–2063) | +19.2% | 2695.6 MB/s (2639–2706) | 2505.6 MB/s (2482–2625) | +7.6% | 6.21 / 4.65 ms |
| `hysteria2` | 635.4 MB/s (541–697) | 693.5 MB/s (590–727) | -8.4% | 647.0 MB/s (633–675) | 599.8 MB/s (582–645) | +7.9% | 2.79 / 3.37 ms |
| `snell-v6` | 1964.9 MB/s (1858–2031) | 1910.7 MB/s (1623–2044) | +2.8% | 2515.5 MB/s (2382–2579) | 2297.3 MB/s (2259–2466) | +9.5% | 3.07 / 2.85 ms |
| `vmess` | 1470.3 MB/s (1408–1538) | N/A | N/A | 2225.4 MB/s (2086–2253) | N/A | N/A | 3.20 / N/A ms |
| `anytls` | 1422.7 MB/s (950–1471) | N/A | N/A | 1900.2 MB/s (1591–2006) | N/A | N/A | 2.90 / N/A ms |
| `tuic` | 561.8 MB/s (507–595) | N/A | N/A | 595.5 MB/s (565–597) | N/A | N/A | 3.11 / N/A ms |
| `naive` | 1475.1 MB/s (1109–1587) | N/A | N/A | 1504.5 MB/s (1416–1641) | N/A | N/A | 3.21 / N/A ms |
| `http` | 3385.7 MB/s (3031–3903) | N/A | N/A | 4280.8 MB/s (4130–4523) | N/A | N/A | 3.48 / N/A ms |
| `socks` | 4055.8 MB/s (3676–4177) | N/A | N/A | 4899.7 MB/s (4740–5445) | N/A | N/A | 2.93 / N/A ms |
| `shadowtls` | 819.8 MB/s (800–928) | N/A | N/A | 1056.9 MB/s (1037–1088) | N/A | N/A | 18.70 / N/A ms |
| `shadowtls-ss2022` | 839.7 MB/s (806–865) | N/A | N/A | 1118.1 MB/s (1059–1128) | N/A | N/A | 19.27 / N/A ms |
| `shadowtls-snell-v6` | 822.8 MB/s (820–850) | N/A | N/A | 1093.3 MB/s (1003–1131) | N/A | N/A | 20.38 / N/A ms |
| `shadowtls-vless-plain` | 756.4 MB/s (752–803) | N/A | N/A | 1143.6 MB/s (1134–1193) | N/A | N/A | 17.13 / N/A ms |
| `shadowtls-vmess` | 793.8 MB/s (753–848) | N/A | N/A | 1057.2 MB/s (1035–1081) | N/A | N/A | 18.71 / N/A ms |
| `shadowtls-trojan` | 828.6 MB/s (779–880) | N/A | N/A | 1118.4 MB/s (1092–1145) | N/A | N/A | 20.52 / N/A ms |
| `trusttunnel-h2` | 1577.5 MB/s (1477–1605) | N/A | N/A | 2114.7 MB/s (2067–2153) | N/A | N/A | 2.78 / N/A ms |
| `trusttunnel-h3` | 666.9 MB/s (547–740) | N/A | N/A | 1044.6 MB/s (994–1110) | N/A | N/A | 3.32 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2204.2 MB/s (1974–2321) | 955.9 MB/s (923–1065) | +130.6% | 2766.9 MB/s (2293–2820) | 1971.0 MB/s (1912–2097) | +40.4% | 2.64 / 3.04 ms |
| `ss-chacha20` | 1247.9 MB/s (1150–1342) | 821.9 MB/s (755–832) | +51.8% | 1409.4 MB/s (1375–1692) | 1292.7 MB/s (1291–1384) | +9.0% | 2.86 / 4.21 ms |
| `ss-2022` | 2355.0 MB/s (2174–2546) | 1778.2 MB/s (1401–2033) | +32.4% | 2983.4 MB/s (2620–3249) | 2639.2 MB/s (2548–2698) | +13.0% | 2.69 / 3.28 ms |
| `ss-2022-multi` | 2309.4 MB/s (2095–2451) | 1604.2 MB/s (1423–1842) | +44.0% | 3006.3 MB/s (2774–3014) | 2438.4 MB/s (2242–2498) | +23.3% | 2.65 / 3.34 ms |
| `vless-plain` | 4279.8 MB/s (4011–4398) | 3768.0 MB/s (3301–4042) | +13.6% | 5272.7 MB/s (4577–5312) | 5136.8 MB/s (4886–5378) | +2.6% | 4.22 / 3.46 ms |
| `vless-tls-vision` | 2054.5 MB/s (2023–2101) | 1043.0 MB/s (1029–1063) | +97.0% | 2569.1 MB/s (2479–2694) | 1675.1 MB/s (1607–2022) | +53.4% | 6.21 / 9.75 ms |
| `vless-reality-vision` | 2287.9 MB/s (1759–2377) | 920.3 MB/s (858–962) | +148.6% | 2444.3 MB/s (2277–2495) | 1674.8 MB/s (1365–1835) | +45.9% | 7.51 / 11.67 ms |
| `trojan-tls` | 2262.0 MB/s (1934–2391) | 990.4 MB/s (978–1063) | +128.4% | 2695.6 MB/s (2639–2706) | 1711.5 MB/s (1617–1809) | +57.5% | 6.21 / 7.11 ms |
| `hysteria2` | 635.4 MB/s (541–697) | 529.7 MB/s (455–532) | +20.0% | 647.0 MB/s (633–675) | 473.0 MB/s (461–488) | +36.8% | 2.79 / 3.11 ms |
| `snell-v6` | 1964.9 MB/s (1858–2031) | 795.6 MB/s (761–886) | +147.0% | 2515.5 MB/s (2382–2579) | 1805.9 MB/s (1551–1904) | +39.3% | 3.07 / 4.32 ms |
| `vmess` | 1470.3 MB/s (1408–1538) | 964.8 MB/s (843–1014) | +52.4% | 2225.4 MB/s (2086–2253) | 2010.0 MB/s (1930–2083) | +10.7% | 3.20 / 3.79 ms |
| `anytls` | 1422.7 MB/s (950–1471) | 1527.7 MB/s (1310–1645) | -6.9% | 1900.2 MB/s (1591–2006) | 1959.3 MB/s (1930–1995) | -3.0% | 2.90 / 5.94 ms |
| `tuic` | 561.8 MB/s (507–595) | 433.6 MB/s (419–443) | +29.6% | 595.5 MB/s (565–597) | 418.8 MB/s (399–443) | +42.2% | 3.11 / 3.15 ms |
| `naive` | 1475.1 MB/s (1109–1587) | 853.2 MB/s (739–914) | +72.9% | 1504.5 MB/s (1416–1641) | 1017.1 MB/s (972–1064) | +47.9% | 3.21 / 5.83 ms |
| `http` | 3385.7 MB/s (3031–3903) | 3963.9 MB/s (3803–4734) | -14.6% | 4280.8 MB/s (4130–4523) | 4248.8 MB/s (4006–5493) | +0.8% | 3.48 / 3.06 ms |
| `socks` | 4055.8 MB/s (3676–4177) | 4065.2 MB/s (3566–4284) | -0.2% | 4899.7 MB/s (4740–5445) | 4206.4 MB/s (3411–4374) | +16.5% | 2.93 / 3.24 ms |
| `shadowtls` | 819.8 MB/s (800–928) | 624.7 MB/s (600–638) | +31.2% | 1056.9 MB/s (1037–1088) | 921.8 MB/s (874–952) | +14.7% | 18.70 / 19.30 ms |
| `shadowtls-ss2022` | 839.7 MB/s (806–865) | 741.6 MB/s (687–827) | +13.2% | 1118.1 MB/s (1059–1128) | 1022.9 MB/s (971–1084) | +9.3% | 19.27 / 20.01 ms |
| `shadowtls-snell-v6` | 822.8 MB/s (820–850) | 578.4 MB/s (551–587) | +42.3% | 1093.3 MB/s (1003–1131) | 842.2 MB/s (839–894) | +29.8% | 20.38 / 19.71 ms |
| `shadowtls-vless-plain` | 756.4 MB/s (752–803) | 676.1 MB/s (638–693) | +11.9% | 1143.6 MB/s (1134–1193) | 1061.1 MB/s (1036–1092) | +7.8% | 17.13 / 20.89 ms |
| `shadowtls-vmess` | 793.8 MB/s (753–848) | 582.2 MB/s (573–606) | +36.3% | 1057.2 MB/s (1035–1081) | 914.1 MB/s (842–946) | +15.7% | 18.71 / 19.73 ms |
| `shadowtls-trojan` | 828.6 MB/s (779–880) | 590.5 MB/s (580–597) | +40.3% | 1118.4 MB/s (1092–1145) | 909.9 MB/s (884–924) | +22.9% | 20.52 / 26.22 ms |
| `trusttunnel-h2` | 1577.5 MB/s (1477–1605) | N/A | N/A | 2114.7 MB/s (2067–2153) | N/A | N/A | 2.78 / N/A ms |
| `trusttunnel-h3` | 666.9 MB/s (547–740) | N/A | N/A | 1044.6 MB/s (994–1110) | N/A | N/A | 3.32 / N/A ms |
