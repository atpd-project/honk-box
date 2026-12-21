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
| `ss-aes256` | **2002.5 MB/s (1890–2194)** | 605.4 MB/s (578–637) | +230.8% | **2598.7 MB/s (2215–2861)** | 1057.6 MB/s (1014–1068) | +145.7% | 3.73 / 4.47 ms |
| `ss-chacha20` | **1116.8 MB/s (993–1296)** | 520.1 MB/s (503–535) | +114.7% | **1532.6 MB/s (1402–1699)** | 893.0 MB/s (865–998) | +71.6% | 3.02 / 4.83 ms |
| `ss-2022` | **2141.5 MB/s (1884–2322)** | 1255.8 MB/s (1135–1319) | +70.5% | **2790.3 MB/s (2627–3002)** | 1702.6 MB/s (1595–1776) | +63.9% | 4.23 / 4.96 ms |
| `ss-2022-multi` | **2278.6 MB/s (2232–2302)** | 1152.4 MB/s (1027–1299) | +97.7% | **2950.2 MB/s (2838–3001)** | 1676.5 MB/s (1467–1831) | +76.0% | 3.66 / 3.70 ms |
| `vless-plain` | **4325.4 MB/s (4217–4538)** | 2884.4 MB/s (2824–2982) | +50.0% | **5312.2 MB/s (5174–5480)** | 3687.8 MB/s (3420–4129) | +44.0% | 3.52 / 4.10 ms |
| `vless-tls-vision` | **1796.2 MB/s (1746–2090)** | 714.2 MB/s (709–716) | +151.5% | **2486.9 MB/s (2338–2570)** | 1169.6 MB/s (1091–1178) | +112.6% | 5.82 / 11.67 ms |
| `vless-reality-vision` | **1858.6 MB/s (1809–1930)** | 704.3 MB/s (688–772) | +163.9% | **2499.4 MB/s (2383–2580)** | 1145.3 MB/s (1111–1164) | +118.2% | 5.46 / 28.99 ms |
| `trojan-tls` | **2054.9 MB/s (1998–2137)** | 759.1 MB/s (742–787) | +170.7% | **2768.7 MB/s (2635–2818)** | 1236.8 MB/s (1126–1277) | +123.9% | 6.56 / 11.72 ms |
| `hysteria2` | **568.8 MB/s (490–581)** | 391.1 MB/s (368–404) | +45.5% | **550.9 MB/s (535–566)** | 383.6 MB/s (373–407) | +43.6% | 3.03 / 3.84 ms |
| `snell-v6` | **1762.9 MB/s (1571–1794)** | 495.2 MB/s (454–521) | +256.0% | **2471.3 MB/s (2365–2543)** | 914.8 MB/s (902–959) | +170.2% | 4.79 / 4.88 ms |
| `vmess` | **1142.2 MB/s (1122–1421)** | 625.8 MB/s (616–747) | +82.5% | **2049.4 MB/s (1978–2089)** | 1180.3 MB/s (1104–1190) | +73.6% | 3.24 / 5.00 ms |
| `anytls` | **1411.8 MB/s (1068–1712)** | 879.1 MB/s (769–975) | +60.6% | **2033.4 MB/s (1592–2261)** | 1395.3 MB/s (1187–1482) | +45.7% | 3.97 / 7.62 ms |
| `tuic` | **446.1 MB/s (399–456)** | 427.5 MB/s (406–442) | +4.4% | **478.4 MB/s (473–491)** | 402.3 MB/s (386–416) | +18.9% | 3.30 / 4.20 ms |
| `naive` | **1317.1 MB/s (1201–1438)** | 454.9 MB/s (441–469) | +189.5% | **1370.4 MB/s (1274–1479)** | 569.3 MB/s (538–583) | +140.7% | 3.17 / 6.22 ms |
| `http` | **4547.3 MB/s (4202–4686)** | 4366.6 MB/s (4266–4404) | +4.1% | **5214.9 MB/s (5079–5315)** | 4692.1 MB/s (4502–4764) | +11.1% | 3.26 / 4.22 ms |
| `socks` | **4424.2 MB/s (4265–4764)** | 4347.4 MB/s (3972–4460) | +1.8% | **5242.1 MB/s (5122–5458)** | 4694.4 MB/s (4392–5083) | +11.7% | 3.00 / 4.16 ms |
| `shadowtls` | **2211.4 MB/s (1771–2237)** | 349.3 MB/s (327–377) | +533.1% | **2752.0 MB/s (2608–2802)** | 579.4 MB/s (573–594) | +375.0% | 3.51 / 24.46 ms |
| `shadowtls-ss2022` | **2255.6 MB/s (2198–2269)** | 491.4 MB/s (466–529) | +359.0% | **2855.0 MB/s (2787–2888)** | 819.9 MB/s (777–849) | +248.2% | 3.54 / 22.74 ms |
| `shadowtls-snell-v6` | **1580.4 MB/s (1560–1801)** | 380.5 MB/s (376–397) | +315.4% | **2454.7 MB/s (2088–2464)** | 665.9 MB/s (640–704) | +268.6% | 4.54 / 25.81 ms |
| `shadowtls-vless-plain` | **4521.0 MB/s (4105–4824)** | 579.5 MB/s (568–592) | +680.1% | **5111.4 MB/s (4963–5142)** | 1035.1 MB/s (1007–1067) | +393.8% | 3.04 / 23.05 ms |
| `shadowtls-vmess` | **1312.4 MB/s (1219–1547)** | 360.5 MB/s (347–366) | +264.1% | **2041.5 MB/s (1953–2155)** | 617.4 MB/s (607–629) | +230.7% | 3.50 / 24.48 ms |
| `shadowtls-trojan` | **1858.1 MB/s (1834–1889)** | 430.2 MB/s (426–446) | +331.9% | **2718.3 MB/s (2518–2903)** | 691.0 MB/s (682–699) | +293.4% | 6.01 / 32.92 ms |
| `trusttunnel-h2` | **1119.4 MB/s (1072–1166)** | - | - | **1825.9 MB/s (1750–1906)** | - | - | 3.53 / - ms |
| `trusttunnel-h3` | **478.5 MB/s (412–484)** | - | - | **878.8 MB/s (843–928)** | - | - | 3.20 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2002.5 MB/s (1890–2194) | 1075.3 MB/s (684–1086) | +86.2% | 2598.7 MB/s (2215–2861) | 1907.9 MB/s (1721–1991) | +36.2% |
| `ss-chacha20` | 1116.8 MB/s (993–1296) | 623.6 MB/s (592–735) | +79.1% | 1532.6 MB/s (1402–1699) | 1355.9 MB/s (1318–1384) | +13.0% |
| `ss-2022` | 2141.5 MB/s (1884–2322) | 1293.3 MB/s (1276–1361) | +65.6% | 2790.3 MB/s (2627–3002) | 2374.0 MB/s (2201–2567) | +17.5% |
| `ss-2022-multi` | 2278.6 MB/s (2232–2302) | N/A | N/A | 2950.2 MB/s (2838–3001) | N/A | N/A |
| `vless-plain` | 4325.4 MB/s (4217–4538) | 2979.7 MB/s (2614–3089) | +45.2% | 5312.2 MB/s (5174–5480) | 4028.6 MB/s (3937–4503) | +31.9% |
| `vless-tls-vision` | 1796.2 MB/s (1746–2090) | 1267.4 MB/s (1192–1743) | +41.7% | 2486.9 MB/s (2338–2570) | 2170.8 MB/s (2144–2296) | +14.6% |
| `vless-reality-vision` | 1858.6 MB/s (1809–1930) | 1253.4 MB/s (1149–1274) | +48.3% | 2499.4 MB/s (2383–2580) | 1951.0 MB/s (1904–2053) | +28.1% |
| `trojan-tls` | 2054.9 MB/s (1998–2137) | 1482.3 MB/s (1394–1551) | +38.6% | 2768.7 MB/s (2635–2818) | 2416.5 MB/s (2288–2448) | +14.6% |
| `hysteria2` | 568.8 MB/s (490–581) | N/A | N/A | 550.9 MB/s (535–566) | N/A | N/A |
| `snell-v6` | 1762.9 MB/s (1571–1794) | 1135.2 MB/s (963–1205) | +55.3% | 2471.3 MB/s (2365–2543) | 1960.4 MB/s (1885–2002) | +26.1% |
| `vmess` | 1142.2 MB/s (1122–1421) | N/A | N/A | 2049.4 MB/s (1978–2089) | N/A | N/A |
| `anytls` | 1411.8 MB/s (1068–1712) | N/A | N/A | 2033.4 MB/s (1592–2261) | N/A | N/A |
| `tuic` | 446.1 MB/s (399–456) | N/A | N/A | 478.4 MB/s (473–491) | N/A | N/A |
| `naive` | 1317.1 MB/s (1201–1438) | N/A | N/A | 1370.4 MB/s (1274–1479) | N/A | N/A |
| `http` | 4547.3 MB/s (4202–4686) | N/A | N/A | 5214.9 MB/s (5079–5315) | N/A | N/A |
| `socks` | 4424.2 MB/s (4265–4764) | N/A | N/A | 5242.1 MB/s (5122–5458) | N/A | N/A |
| `shadowtls` | 2211.4 MB/s (1771–2237) | N/A | N/A | 2752.0 MB/s (2608–2802) | N/A | N/A |
| `shadowtls-ss2022` | 2255.6 MB/s (2198–2269) | N/A | N/A | 2855.0 MB/s (2787–2888) | N/A | N/A |
| `shadowtls-snell-v6` | 1580.4 MB/s (1560–1801) | N/A | N/A | 2454.7 MB/s (2088–2464) | N/A | N/A |
| `shadowtls-vless-plain` | 4521.0 MB/s (4105–4824) | N/A | N/A | 5111.4 MB/s (4963–5142) | N/A | N/A |
| `shadowtls-vmess` | 1312.4 MB/s (1219–1547) | N/A | N/A | 2041.5 MB/s (1953–2155) | N/A | N/A |
| `shadowtls-trojan` | 1858.1 MB/s (1834–1889) | N/A | N/A | 2718.3 MB/s (2518–2903) | N/A | N/A |
| `trusttunnel-h2` | 1119.4 MB/s (1072–1166) | N/A | N/A | 1825.9 MB/s (1750–1906) | N/A | N/A |
| `trusttunnel-h3` | 478.5 MB/s (412–484) | N/A | N/A | 878.8 MB/s (843–928) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1119.4 MB/s (1072–1166) | 486.0 MB/s (452–507) | +130.4% | 1825.9 MB/s (1750–1906) | 595.3 MB/s (565–660) | +206.7% | 3.53 / 3.91 ms | 0.562 / 3.156 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2002.5 MB/s (1890–2194) | 1292.6 MB/s (1195–1350) | +54.9% | 2598.7 MB/s (2215–2861) | 2149.5 MB/s (2054–2260) | +20.9% | 3.73 / 2.99 ms |
| `ss-chacha20` | 1116.8 MB/s (993–1296) | 804.5 MB/s (759–821) | +38.8% | 1532.6 MB/s (1402–1699) | 1390.4 MB/s (1313–1456) | +10.2% | 3.02 / 3.95 ms |
| `ss-2022` | 2141.5 MB/s (1884–2322) | 1677.5 MB/s (1470–1691) | +27.7% | 2790.3 MB/s (2627–3002) | 2589.1 MB/s (2566–2654) | +7.8% | 4.23 / 3.41 ms |
| `ss-2022-multi` | 2278.6 MB/s (2232–2302) | 1649.8 MB/s (1403–1655) | +38.1% | 2950.2 MB/s (2838–3001) | 2612.2 MB/s (2506–2768) | +12.9% | 3.66 / 3.01 ms |
| `vless-plain` | 4325.4 MB/s (4217–4538) | 1863.5 MB/s (1808–1889) | +132.1% | 5312.2 MB/s (5174–5480) | 3490.9 MB/s (3172–3540) | +52.2% | 3.52 / 3.24 ms |
| `vless-tls-vision` | 1796.2 MB/s (1746–2090) | 1260.2 MB/s (1172–1267) | +42.5% | 2486.9 MB/s (2338–2570) | 2110.8 MB/s (1987–2159) | +17.8% | 5.82 / 8.03 ms |
| `vless-reality-vision` | 1858.6 MB/s (1809–1930) | N/A | N/A | 2499.4 MB/s (2383–2580) | N/A | N/A | 5.46 / N/A ms |
| `trojan-tls` | 2054.9 MB/s (1998–2137) | 1607.0 MB/s (1523–1668) | +27.9% | 2768.7 MB/s (2635–2818) | 2388.1 MB/s (2217–2467) | +15.9% | 6.56 / 7.02 ms |
| `hysteria2` | 568.8 MB/s (490–581) | 550.2 MB/s (480–577) | +3.4% | 550.9 MB/s (535–566) | 526.7 MB/s (512–536) | +4.6% | 3.03 / 3.37 ms |
| `snell-v6` | 1762.9 MB/s (1571–1794) | 1219.5 MB/s (1189–1429) | +44.6% | 2471.3 MB/s (2365–2543) | 2071.1 MB/s (2011–2135) | +19.3% | 4.79 / 3.50 ms |
| `vmess` | 1142.2 MB/s (1122–1421) | N/A | N/A | 2049.4 MB/s (1978–2089) | N/A | N/A | 3.24 / N/A ms |
| `anytls` | 1411.8 MB/s (1068–1712) | N/A | N/A | 2033.4 MB/s (1592–2261) | N/A | N/A | 3.97 / N/A ms |
| `tuic` | 446.1 MB/s (399–456) | N/A | N/A | 478.4 MB/s (473–491) | N/A | N/A | 3.30 / N/A ms |
| `naive` | 1317.1 MB/s (1201–1438) | N/A | N/A | 1370.4 MB/s (1274–1479) | N/A | N/A | 3.17 / N/A ms |
| `http` | 4547.3 MB/s (4202–4686) | N/A | N/A | 5214.9 MB/s (5079–5315) | N/A | N/A | 3.26 / N/A ms |
| `socks` | 4424.2 MB/s (4265–4764) | N/A | N/A | 5242.1 MB/s (5122–5458) | N/A | N/A | 3.00 / N/A ms |
| `shadowtls` | 2211.4 MB/s (1771–2237) | N/A | N/A | 2752.0 MB/s (2608–2802) | N/A | N/A | 3.51 / N/A ms |
| `shadowtls-ss2022` | 2255.6 MB/s (2198–2269) | N/A | N/A | 2855.0 MB/s (2787–2888) | N/A | N/A | 3.54 / N/A ms |
| `shadowtls-snell-v6` | 1580.4 MB/s (1560–1801) | N/A | N/A | 2454.7 MB/s (2088–2464) | N/A | N/A | 4.54 / N/A ms |
| `shadowtls-vless-plain` | 4521.0 MB/s (4105–4824) | N/A | N/A | 5111.4 MB/s (4963–5142) | N/A | N/A | 3.04 / N/A ms |
| `shadowtls-vmess` | 1312.4 MB/s (1219–1547) | N/A | N/A | 2041.5 MB/s (1953–2155) | N/A | N/A | 3.50 / N/A ms |
| `shadowtls-trojan` | 1858.1 MB/s (1834–1889) | N/A | N/A | 2718.3 MB/s (2518–2903) | N/A | N/A | 6.01 / N/A ms |
| `trusttunnel-h2` | 1119.4 MB/s (1072–1166) | N/A | N/A | 1825.9 MB/s (1750–1906) | N/A | N/A | 3.53 / N/A ms |
| `trusttunnel-h3` | 478.5 MB/s (412–484) | N/A | N/A | 878.8 MB/s (843–928) | N/A | N/A | 3.20 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2002.5 MB/s (1890–2194) | 724.8 MB/s (707–793) | +176.3% | 2598.7 MB/s (2215–2861) | 1419.3 MB/s (1296–1512) | +83.1% | 3.73 / 4.12 ms |
| `ss-chacha20` | 1116.8 MB/s (993–1296) | 630.9 MB/s (608–690) | +77.0% | 1532.6 MB/s (1402–1699) | 1119.6 MB/s (1019–1192) | +36.9% | 3.02 / 4.07 ms |
| `ss-2022` | 2141.5 MB/s (1884–2322) | 1216.1 MB/s (1124–1306) | +76.1% | 2790.3 MB/s (2627–3002) | 2125.1 MB/s (1879–2148) | +31.3% | 4.23 / 3.36 ms |
| `ss-2022-multi` | 2278.6 MB/s (2232–2302) | 1292.4 MB/s (1146–1349) | +76.3% | 2950.2 MB/s (2838–3001) | 2036.2 MB/s (1890–2131) | +44.9% | 3.66 / 3.39 ms |
| `vless-plain` | 4325.4 MB/s (4217–4538) | 4392.2 MB/s (3880–4527) | -1.5% | 5312.2 MB/s (5174–5480) | 4945.3 MB/s (4798–5123) | +7.4% | 3.52 / 3.56 ms |
| `vless-tls-vision` | 1796.2 MB/s (1746–2090) | 793.8 MB/s (722–817) | +126.3% | 2486.9 MB/s (2338–2570) | 1477.0 MB/s (1440–1629) | +68.4% | 5.82 / 10.14 ms |
| `vless-reality-vision` | 1858.6 MB/s (1809–1930) | N/A | N/A | 2499.4 MB/s (2383–2580) | N/A | N/A | 5.46 / N/A ms |
| `trojan-tls` | 2054.9 MB/s (1998–2137) | 778.9 MB/s (755–787) | +163.8% | 2768.7 MB/s (2635–2818) | 1480.6 MB/s (1436–1681) | +87.0% | 6.56 / 9.13 ms |
| `hysteria2` | 568.8 MB/s (490–581) | 419.7 MB/s (401–437) | +35.5% | 550.9 MB/s (535–566) | 367.2 MB/s (360–379) | +50.0% | 3.03 / 3.56 ms |
| `snell-v6` | 1762.9 MB/s (1571–1794) | 665.1 MB/s (592–692) | +165.0% | 2471.3 MB/s (2365–2543) | 1242.7 MB/s (1194–1355) | +98.9% | 4.79 / 4.27 ms |
| `vmess` | 1142.2 MB/s (1122–1421) | 662.1 MB/s (571–673) | +72.5% | 2049.4 MB/s (1978–2089) | 1329.8 MB/s (1293–1375) | +54.1% | 3.24 / 3.67 ms |
| `anytls` | 1411.8 MB/s (1068–1712) | 1228.7 MB/s (1165–1300) | +14.9% | 2033.4 MB/s (1592–2261) | 1747.9 MB/s (1630–1793) | +16.3% | 3.97 / 6.63 ms |
| `tuic` | 446.1 MB/s (399–456) | 327.7 MB/s (323–330) | +36.1% | 478.4 MB/s (473–491) | 349.5 MB/s (344–368) | +36.9% | 3.30 / 3.45 ms |
| `naive` | 1317.1 MB/s (1201–1438) | N/A | N/A | 1370.4 MB/s (1274–1479) | N/A | N/A | 3.17 / N/A ms |
| `http` | 4547.3 MB/s (4202–4686) | 4407.2 MB/s (3962–4517) | +3.2% | 5214.9 MB/s (5079–5315) | 5142.7 MB/s (5054–5251) | +1.4% | 3.26 / 3.29 ms |
| `socks` | 4424.2 MB/s (4265–4764) | 4482.3 MB/s (4292–4602) | -1.3% | 5242.1 MB/s (5122–5458) | 2650.5 MB/s (2208–2836) | +97.8% | 3.00 / 4.95 ms |
| `shadowtls` | 2211.4 MB/s (1771–2237) | 482.6 MB/s (465–504) | +358.2% | 2752.0 MB/s (2608–2802) | 798.5 MB/s (789–839) | +244.6% | 3.51 / 16.84 ms |
| `shadowtls-ss2022` | 2255.6 MB/s (2198–2269) | 624.5 MB/s (615–637) | +261.2% | 2855.0 MB/s (2787–2888) | 929.9 MB/s (893–943) | +207.0% | 3.54 / 21.74 ms |
| `shadowtls-snell-v6` | 1580.4 MB/s (1560–1801) | 467.4 MB/s (465–471) | +238.1% | 2454.7 MB/s (2088–2464) | 757.1 MB/s (736–793) | +224.2% | 4.54 / 26.20 ms |
| `shadowtls-vless-plain` | 4521.0 MB/s (4105–4824) | 556.8 MB/s (550–575) | +712.0% | 5111.4 MB/s (4963–5142) | 902.9 MB/s (876–935) | +466.1% | 3.04 / 25.09 ms |
| `shadowtls-vmess` | 1312.4 MB/s (1219–1547) | 468.4 MB/s (460–485) | +180.2% | 2041.5 MB/s (1953–2155) | 760.2 MB/s (722–816) | +168.6% | 3.50 / 23.84 ms |
| `shadowtls-trojan` | 1858.1 MB/s (1834–1889) | 466.5 MB/s (449–469) | +298.3% | 2718.3 MB/s (2518–2903) | 784.7 MB/s (761–811) | +246.4% | 6.01 / 28.58 ms |
| `trusttunnel-h2` | 1119.4 MB/s (1072–1166) | N/A | N/A | 1825.9 MB/s (1750–1906) | N/A | N/A | 3.53 / N/A ms |
| `trusttunnel-h3` | 478.5 MB/s (412–484) | N/A | N/A | 878.8 MB/s (843–928) | N/A | N/A | 3.20 / N/A ms |
