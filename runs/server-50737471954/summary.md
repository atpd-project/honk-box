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
| `ss-aes256` | **2440.3 MB/s (2180–2454)** | 600.5 MB/s (592–619) | +306.4% | **2744.6 MB/s (2602–2851)** | 1081.8 MB/s (1056–1106) | +153.7% | 3.15 / 4.32 ms |
| `ss-chacha20` | **1083.5 MB/s (1026–1203)** | 537.0 MB/s (515–544) | +101.7% | **1576.8 MB/s (1361–1633)** | 966.1 MB/s (900–1036) | +63.2% | 3.44 / 4.34 ms |
| `ss-2022` | **2429.6 MB/s (2239–2595)** | 1279.6 MB/s (1194–1363) | +89.9% | **2868.5 MB/s (2618–2914)** | 1646.6 MB/s (1556–1663) | +74.2% | 2.98 / 4.67 ms |
| `ss-2022-multi` | **2447.3 MB/s (2308–2625)** | 1273.3 MB/s (1150–1294) | +92.2% | **2759.7 MB/s (2700–2881)** | 1716.1 MB/s (1507–1838) | +60.8% | 3.38 / 4.14 ms |
| `vless-plain` | **4468.7 MB/s (4067–4581)** | 2687.9 MB/s (2582–2801) | +66.3% | **4721.1 MB/s (4314–4828)** | 3336.3 MB/s (3164–3676) | +41.5% | 3.13 / 4.47 ms |
| `vless-tls-vision` | **1937.9 MB/s (1907–1999)** | 771.3 MB/s (721–869) | +151.3% | **2565.8 MB/s (2344–2601)** | 1154.7 MB/s (1119–1237) | +122.2% | 6.51 / 14.50 ms |
| `vless-reality-vision` | **1924.8 MB/s (1724–2030)** | 753.2 MB/s (695–828) | +155.6% | **2100.9 MB/s (1954–2152)** | 1120.0 MB/s (1048–1158) | +87.6% | 11.11 / 25.88 ms |
| `trojan-tls` | **2159.2 MB/s (2076–2274)** | 792.4 MB/s (754–870) | +172.5% | **2800.9 MB/s (2589–2872)** | 1306.4 MB/s (1271–1337) | +114.4% | 6.13 / 12.91 ms |
| `hysteria2` | **599.5 MB/s (507–679)** | 453.4 MB/s (433–484) | +32.2% | **622.6 MB/s (599–627)** | 413.0 MB/s (398–433) | +50.7% | 3.16 / 4.07 ms |
| `snell-v6` | **1914.8 MB/s (1631–1957)** | 486.8 MB/s (457–511) | +293.3% | **2502.7 MB/s (2359–2543)** | 903.0 MB/s (849–1030) | +177.2% | 4.43 / 5.64 ms |
| `vmess` | **1305.7 MB/s (1171–1453)** | 625.7 MB/s (603–681) | +108.7% | **2105.3 MB/s (1913–2242)** | 1088.7 MB/s (1036–1154) | +93.4% | 3.72 / 5.29 ms |
| `anytls` | **1998.8 MB/s (997–2294)** | 847.3 MB/s (825–946) | +135.9% | **2011.9 MB/s (1908–2200)** | 1296.8 MB/s (1200–1380) | +55.1% | 2.92 / 3.63 ms |
| `tuic` | **484.2 MB/s (447–502)** | 434.0 MB/s (410–438) | +11.6% | **494.0 MB/s (486–511)** | 414.0 MB/s (397–436) | +19.3% | 3.66 / 3.37 ms |
| `naive` | **1580.9 MB/s (1322–1618)** | 505.0 MB/s (477–521) | +213.0% | **1442.2 MB/s (1401–1484)** | 583.1 MB/s (561–594) | +147.3% | 3.68 / 6.16 ms |
| `http` | **4351.0 MB/s (3861–4446)** | 4126.5 MB/s (3990–4192) | +5.4% | **4619.1 MB/s (4557–4725)** | 4349.9 MB/s (4288–4616) | +6.2% | 3.61 / 3.50 ms |
| `socks` | **4176.5 MB/s (3699–4469)** | 4065.6 MB/s (3711–4288) | +2.7% | **4872.5 MB/s (4462–4923)** | 4259.4 MB/s (4093–4339) | +14.4% | 2.77 / 4.51 ms |
| `shadowtls` | **2295.4 MB/s (2095–2431)** | 337.5 MB/s (330–363) | +580.1% | **2785.4 MB/s (2603–2893)** | 564.3 MB/s (539–584) | +393.6% | 3.36 / 28.04 ms |
| `shadowtls-ss2022` | **2451.7 MB/s (2265–2605)** | 445.2 MB/s (441–456) | +450.7% | **2761.2 MB/s (2677–2815)** | 757.6 MB/s (705–767) | +264.5% | 2.97 / 28.21 ms |
| `shadowtls-snell-v6` | **1813.4 MB/s (1609–1929)** | 366.7 MB/s (360–386) | +394.6% | **2428.2 MB/s (2403–2489)** | 631.9 MB/s (608–656) | +284.2% | 4.69 / 28.00 ms |
| `shadowtls-vless-plain` | **4279.2 MB/s (3912–4404)** | 538.5 MB/s (523–565) | +694.6% | **4422.5 MB/s (4109–4531)** | 901.3 MB/s (855–1019) | +390.7% | 3.85 / 27.45 ms |
| `shadowtls-vmess` | **1339.5 MB/s (1212–1525)** | 342.3 MB/s (338–367) | +291.3% | **2033.0 MB/s (1969–2124)** | 571.0 MB/s (550–600) | +256.1% | 3.83 / 27.96 ms |
| `shadowtls-trojan` | **2206.7 MB/s (2056–2258)** | 434.7 MB/s (423–469) | +407.7% | **2707.5 MB/s (2617–2883)** | 687.5 MB/s (659–718) | +293.8% | 4.52 / 36.73 ms |
| `trusttunnel-h2` | **1155.8 MB/s (1122–1212)** | - | - | **1791.0 MB/s (1672–1901)** | - | - | 3.08 / - ms |
| `trusttunnel-h3` | **487.0 MB/s (404–520)** | - | - | **840.8 MB/s (720–900)** | - | - | 3.84 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2440.3 MB/s (2180–2454) | 942.3 MB/s (924–1105) | +159.0% | 2744.6 MB/s (2602–2851) | 1917.4 MB/s (1855–2002) | +43.1% |
| `ss-chacha20` | 1083.5 MB/s (1026–1203) | 651.5 MB/s (648–674) | +66.3% | 1576.8 MB/s (1361–1633) | 1412.3 MB/s (1398–1419) | +11.6% |
| `ss-2022` | 2429.6 MB/s (2239–2595) | 1238.2 MB/s (1195–1437) | +96.2% | 2868.5 MB/s (2618–2914) | 2561.5 MB/s (2455–2630) | +12.0% |
| `ss-2022-multi` | 2447.3 MB/s (2308–2625) | N/A | N/A | 2759.7 MB/s (2700–2881) | N/A | N/A |
| `vless-plain` | 4468.7 MB/s (4067–4581) | 2489.1 MB/s (2201–2562) | +79.5% | 4721.1 MB/s (4314–4828) | 3763.2 MB/s (3738–3990) | +25.5% |
| `vless-tls-vision` | 1937.9 MB/s (1907–1999) | 1322.8 MB/s (1280–1385) | +46.5% | 2565.8 MB/s (2344–2601) | 2287.5 MB/s (2197–2406) | +12.2% |
| `vless-reality-vision` | 1924.8 MB/s (1724–2030) | 1183.1 MB/s (1178–1402) | +62.7% | 2100.9 MB/s (1954–2152) | 2022.4 MB/s (1889–2157) | +3.9% |
| `trojan-tls` | 2159.2 MB/s (2076–2274) | 1489.0 MB/s (1407–1597) | +45.0% | 2800.9 MB/s (2589–2872) | 2427.6 MB/s (2389–2577) | +15.4% |
| `hysteria2` | 599.5 MB/s (507–679) | 477.2 MB/s (462–488) | +25.6% | 622.6 MB/s (599–627) | 526.0 MB/s (521–543) | +18.4% |
| `snell-v6` | 1914.8 MB/s (1631–1957) | 982.7 MB/s (917–1081) | +94.8% | 2502.7 MB/s (2359–2543) | 1977.0 MB/s (1896–2071) | +26.6% |
| `vmess` | 1305.7 MB/s (1171–1453) | N/A | N/A | 2105.3 MB/s (1913–2242) | N/A | N/A |
| `anytls` | 1998.8 MB/s (997–2294) | N/A | N/A | 2011.9 MB/s (1908–2200) | N/A | N/A |
| `tuic` | 484.2 MB/s (447–502) | N/A | N/A | 494.0 MB/s (486–511) | N/A | N/A |
| `naive` | 1580.9 MB/s (1322–1618) | N/A | N/A | 1442.2 MB/s (1401–1484) | N/A | N/A |
| `http` | 4351.0 MB/s (3861–4446) | N/A | N/A | 4619.1 MB/s (4557–4725) | N/A | N/A |
| `socks` | 4176.5 MB/s (3699–4469) | N/A | N/A | 4872.5 MB/s (4462–4923) | N/A | N/A |
| `shadowtls` | 2295.4 MB/s (2095–2431) | N/A | N/A | 2785.4 MB/s (2603–2893) | N/A | N/A |
| `shadowtls-ss2022` | 2451.7 MB/s (2265–2605) | N/A | N/A | 2761.2 MB/s (2677–2815) | N/A | N/A |
| `shadowtls-snell-v6` | 1813.4 MB/s (1609–1929) | N/A | N/A | 2428.2 MB/s (2403–2489) | N/A | N/A |
| `shadowtls-vless-plain` | 4279.2 MB/s (3912–4404) | N/A | N/A | 4422.5 MB/s (4109–4531) | N/A | N/A |
| `shadowtls-vmess` | 1339.5 MB/s (1212–1525) | N/A | N/A | 2033.0 MB/s (1969–2124) | N/A | N/A |
| `shadowtls-trojan` | 2206.7 MB/s (2056–2258) | N/A | N/A | 2707.5 MB/s (2617–2883) | N/A | N/A |
| `trusttunnel-h2` | 1155.8 MB/s (1122–1212) | N/A | N/A | 1791.0 MB/s (1672–1901) | N/A | N/A |
| `trusttunnel-h3` | 487.0 MB/s (404–520) | N/A | N/A | 840.8 MB/s (720–900) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1155.8 MB/s (1122–1212) | 468.0 MB/s (443–493) | +147.0% | 1791.0 MB/s (1672–1901) | 607.5 MB/s (591–655) | +194.8% | 3.08 / 4.09 ms | 0.562 / 3.125 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2440.3 MB/s (2180–2454) | 1330.6 MB/s (1290–1363) | +83.4% | 2744.6 MB/s (2602–2851) | 2132.4 MB/s (2048–2266) | +28.7% | 3.15 / 4.78 ms |
| `ss-chacha20` | 1083.5 MB/s (1026–1203) | 882.0 MB/s (837–889) | +22.8% | 1576.8 MB/s (1361–1633) | 1460.6 MB/s (1378–1520) | +8.0% | 3.44 / 4.15 ms |
| `ss-2022` | 2429.6 MB/s (2239–2595) | 2075.2 MB/s (1935–2090) | +17.1% | 2868.5 MB/s (2618–2914) | 2673.6 MB/s (2573–2701) | +7.3% | 2.98 / 3.78 ms |
| `ss-2022-multi` | 2447.3 MB/s (2308–2625) | 1843.2 MB/s (1614–1928) | +32.8% | 2759.7 MB/s (2700–2881) | 2563.8 MB/s (2520–2587) | +7.6% | 3.38 / 4.06 ms |
| `vless-plain` | 4468.7 MB/s (4067–4581) | 1951.8 MB/s (1891–2017) | +129.0% | 4721.1 MB/s (4314–4828) | 3084.6 MB/s (3065–3267) | +53.1% | 3.13 / 3.76 ms |
| `vless-tls-vision` | 1937.9 MB/s (1907–1999) | 1347.2 MB/s (1283–1461) | +43.8% | 2565.8 MB/s (2344–2601) | 2198.1 MB/s (2062–2254) | +16.7% | 6.51 / 6.95 ms |
| `vless-reality-vision` | 1924.8 MB/s (1724–2030) | N/A | N/A | 2100.9 MB/s (1954–2152) | N/A | N/A | 11.11 / N/A ms |
| `trojan-tls` | 2159.2 MB/s (2076–2274) | 1764.4 MB/s (1716–1823) | +22.4% | 2800.9 MB/s (2589–2872) | 2364.0 MB/s (2217–2540) | +18.5% | 6.13 / 5.80 ms |
| `hysteria2` | 599.5 MB/s (507–679) | 553.6 MB/s (513–666) | +8.3% | 622.6 MB/s (599–627) | 571.7 MB/s (562–599) | +8.9% | 3.16 / 2.88 ms |
| `snell-v6` | 1914.8 MB/s (1631–1957) | 1399.3 MB/s (1357–1446) | +36.8% | 2502.7 MB/s (2359–2543) | 2174.5 MB/s (2054–2283) | +15.1% | 4.43 / 3.56 ms |
| `vmess` | 1305.7 MB/s (1171–1453) | N/A | N/A | 2105.3 MB/s (1913–2242) | N/A | N/A | 3.72 / N/A ms |
| `anytls` | 1998.8 MB/s (997–2294) | N/A | N/A | 2011.9 MB/s (1908–2200) | N/A | N/A | 2.92 / N/A ms |
| `tuic` | 484.2 MB/s (447–502) | N/A | N/A | 494.0 MB/s (486–511) | N/A | N/A | 3.66 / N/A ms |
| `naive` | 1580.9 MB/s (1322–1618) | N/A | N/A | 1442.2 MB/s (1401–1484) | N/A | N/A | 3.68 / N/A ms |
| `http` | 4351.0 MB/s (3861–4446) | N/A | N/A | 4619.1 MB/s (4557–4725) | N/A | N/A | 3.61 / N/A ms |
| `socks` | 4176.5 MB/s (3699–4469) | N/A | N/A | 4872.5 MB/s (4462–4923) | N/A | N/A | 2.77 / N/A ms |
| `shadowtls` | 2295.4 MB/s (2095–2431) | N/A | N/A | 2785.4 MB/s (2603–2893) | N/A | N/A | 3.36 / N/A ms |
| `shadowtls-ss2022` | 2451.7 MB/s (2265–2605) | N/A | N/A | 2761.2 MB/s (2677–2815) | N/A | N/A | 2.97 / N/A ms |
| `shadowtls-snell-v6` | 1813.4 MB/s (1609–1929) | N/A | N/A | 2428.2 MB/s (2403–2489) | N/A | N/A | 4.69 / N/A ms |
| `shadowtls-vless-plain` | 4279.2 MB/s (3912–4404) | N/A | N/A | 4422.5 MB/s (4109–4531) | N/A | N/A | 3.85 / N/A ms |
| `shadowtls-vmess` | 1339.5 MB/s (1212–1525) | N/A | N/A | 2033.0 MB/s (1969–2124) | N/A | N/A | 3.83 / N/A ms |
| `shadowtls-trojan` | 2206.7 MB/s (2056–2258) | N/A | N/A | 2707.5 MB/s (2617–2883) | N/A | N/A | 4.52 / N/A ms |
| `trusttunnel-h2` | 1155.8 MB/s (1122–1212) | N/A | N/A | 1791.0 MB/s (1672–1901) | N/A | N/A | 3.08 / N/A ms |
| `trusttunnel-h3` | 487.0 MB/s (404–520) | N/A | N/A | 840.8 MB/s (720–900) | N/A | N/A | 3.84 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2440.3 MB/s (2180–2454) | 716.5 MB/s (669–735) | +240.6% | 2744.6 MB/s (2602–2851) | 1371.7 MB/s (1238–1498) | +100.1% | 3.15 / 3.72 ms |
| `ss-chacha20` | 1083.5 MB/s (1026–1203) | 591.0 MB/s (567–612) | +83.3% | 1576.8 MB/s (1361–1633) | 1145.2 MB/s (992–1170) | +37.7% | 3.44 / 3.67 ms |
| `ss-2022` | 2429.6 MB/s (2239–2595) | 1477.7 MB/s (1374–1508) | +64.4% | 2868.5 MB/s (2618–2914) | 2011.7 MB/s (1701–2189) | +42.6% | 2.98 / 4.36 ms |
| `ss-2022-multi` | 2447.3 MB/s (2308–2625) | 1254.9 MB/s (1219–1300) | +95.0% | 2759.7 MB/s (2700–2881) | 1916.8 MB/s (1763–2107) | +44.0% | 3.38 / 4.05 ms |
| `vless-plain` | 4468.7 MB/s (4067–4581) | 1928.6 MB/s (1889–2743) | +131.7% | 4721.1 MB/s (4314–4828) | 4260.4 MB/s (4159–4597) | +10.8% | 3.13 / 3.46 ms |
| `vless-tls-vision` | 1937.9 MB/s (1907–1999) | 783.5 MB/s (739–820) | +147.3% | 2565.8 MB/s (2344–2601) | 1445.3 MB/s (1329–1509) | +77.5% | 6.51 / 10.62 ms |
| `vless-reality-vision` | 1924.8 MB/s (1724–2030) | N/A | N/A | 2100.9 MB/s (1954–2152) | N/A | N/A | 11.11 / N/A ms |
| `trojan-tls` | 2159.2 MB/s (2076–2274) | 763.2 MB/s (756–790) | +182.9% | 2800.9 MB/s (2589–2872) | 1494.1 MB/s (1385–1592) | +87.5% | 6.13 / 9.50 ms |
| `hysteria2` | 599.5 MB/s (507–679) | 427.5 MB/s (391–454) | +40.2% | 622.6 MB/s (599–627) | 394.5 MB/s (387–408) | +57.8% | 3.16 / 3.40 ms |
| `snell-v6` | 1914.8 MB/s (1631–1957) | 636.4 MB/s (566–676) | +200.9% | 2502.7 MB/s (2359–2543) | 1295.7 MB/s (1196–1368) | +93.2% | 4.43 / 6.35 ms |
| `vmess` | 1305.7 MB/s (1171–1453) | 691.1 MB/s (621–726) | +88.9% | 2105.3 MB/s (1913–2242) | 1300.7 MB/s (1268–1352) | +61.9% | 3.72 / 5.11 ms |
| `anytls` | 1998.8 MB/s (997–2294) | 1394.2 MB/s (1357–1446) | +43.4% | 2011.9 MB/s (1908–2200) | 1777.7 MB/s (1720–1924) | +13.2% | 2.92 / 3.68 ms |
| `tuic` | 484.2 MB/s (447–502) | 347.6 MB/s (345–351) | +39.3% | 494.0 MB/s (486–511) | 346.9 MB/s (340–358) | +42.4% | 3.66 / 3.65 ms |
| `naive` | 1580.9 MB/s (1322–1618) | N/A | N/A | 1442.2 MB/s (1401–1484) | N/A | N/A | 3.68 / N/A ms |
| `http` | 4351.0 MB/s (3861–4446) | 2242.8 MB/s (1906–2363) | +94.0% | 4619.1 MB/s (4557–4725) | 3694.4 MB/s (3551–3916) | +25.0% | 3.61 / 4.96 ms |
| `socks` | 4176.5 MB/s (3699–4469) | 3957.1 MB/s (3837–4287) | +5.5% | 4872.5 MB/s (4462–4923) | 4413.6 MB/s (4213–4479) | +10.4% | 2.77 / 4.21 ms |
| `shadowtls` | 2295.4 MB/s (2095–2431) | 476.0 MB/s (449–483) | +382.2% | 2785.4 MB/s (2603–2893) | 760.3 MB/s (727–805) | +266.4% | 3.36 / 22.35 ms |
| `shadowtls-ss2022` | 2451.7 MB/s (2265–2605) | 590.5 MB/s (580–608) | +315.2% | 2761.2 MB/s (2677–2815) | 898.5 MB/s (854–909) | +207.3% | 2.97 / 28.29 ms |
| `shadowtls-snell-v6` | 1813.4 MB/s (1609–1929) | 440.1 MB/s (428–448) | +312.1% | 2428.2 MB/s (2403–2489) | 717.4 MB/s (698–725) | +238.5% | 4.69 / 21.88 ms |
| `shadowtls-vless-plain` | 4279.2 MB/s (3912–4404) | 521.7 MB/s (515–528) | +720.3% | 4422.5 MB/s (4109–4531) | 856.3 MB/s (825–888) | +416.5% | 3.85 / 26.73 ms |
| `shadowtls-vmess` | 1339.5 MB/s (1212–1525) | 438.3 MB/s (428–451) | +205.6% | 2033.0 MB/s (1969–2124) | 712.9 MB/s (680–749) | +185.2% | 3.83 / 27.06 ms |
| `shadowtls-trojan` | 2206.7 MB/s (2056–2258) | 456.4 MB/s (437–465) | +383.5% | 2707.5 MB/s (2617–2883) | 736.7 MB/s (706–758) | +267.5% | 4.52 / 28.62 ms |
| `trusttunnel-h2` | 1155.8 MB/s (1122–1212) | N/A | N/A | 1791.0 MB/s (1672–1901) | N/A | N/A | 3.08 / N/A ms |
| `trusttunnel-h3` | 487.0 MB/s (404–520) | N/A | N/A | 840.8 MB/s (720–900) | N/A | N/A | 3.84 / N/A ms |
