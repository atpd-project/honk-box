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
| `ss-aes256` | **1982.1 MB/s (1934–2232)** | 879.4 MB/s (868–945) | +125.4% | **2569.6 MB/s (2285–2836)** | 1713.7 MB/s (1504–1854) | +49.9% | 3.90 / 3.65 ms |
| `ss-chacha20` | **1192.2 MB/s (896–1251)** | 684.5 MB/s (626–699) | +74.2% | **1413.0 MB/s (1285–1461)** | 1181.7 MB/s (1130–1210) | +19.6% | 3.33 / 3.74 ms |
| `ss-2022` | **2228.2 MB/s (2057–2362)** | 1479.3 MB/s (1382–1764) | +50.6% | **2855.2 MB/s (2472–2982)** | 2032.3 MB/s (1946–2215) | +40.5% | 3.12 / 3.90 ms |
| `ss-2022-multi` | **2192.3 MB/s (2066–2221)** | 1573.1 MB/s (1399–1630) | +39.4% | **2631.4 MB/s (2594–2867)** | 1989.4 MB/s (1895–2224) | +32.3% | 3.80 / 3.66 ms |
| `vless-plain` | **3888.8 MB/s (3613–4349)** | 2523.9 MB/s (2300–2710) | +54.1% | **5250.1 MB/s (5035–5504)** | 3585.7 MB/s (3303–3796) | +46.4% | 3.19 / 3.57 ms |
| `vless-tls-vision` | **2071.3 MB/s (1904–2138)** | 962.8 MB/s (915–995) | +115.1% | **2736.4 MB/s (2680–2904)** | 1492.0 MB/s (1282–1602) | +83.4% | 6.49 / 13.64 ms |
| `vless-reality-vision` | **1925.6 MB/s (1807–1976)** | 882.9 MB/s (879–896) | +118.1% | **2484.5 MB/s (2373–2533)** | 1389.6 MB/s (1324–1508) | +78.8% | 5.70 / 26.30 ms |
| `trojan-tls` | **2212.7 MB/s (1840–2409)** | 976.5 MB/s (909–1028) | +126.6% | **2715.3 MB/s (2527–2856)** | 1651.1 MB/s (1601–1772) | +64.5% | 6.33 / 12.44 ms |
| `hysteria2` | **653.7 MB/s (526–693)** | 498.4 MB/s (481–513) | +31.2% | **607.2 MB/s (578–616)** | 446.9 MB/s (433–484) | +35.9% | 3.77 / 3.13 ms |
| `snell-v6` | **2042.4 MB/s (1866–2087)** | 711.9 MB/s (693–778) | +186.9% | **2488.4 MB/s (2410–2513)** | 1292.9 MB/s (1250–1341) | +92.5% | 3.17 / 4.96 ms |
| `vmess` | **1350.8 MB/s (1227–1551)** | 884.7 MB/s (860–938) | +52.7% | **2112.5 MB/s (1990–2202)** | 1595.0 MB/s (1512–1662) | +32.4% | 3.24 / 6.26 ms |
| `anytls` | **1028.5 MB/s (820–1294)** | 1103.7 MB/s (1014–1135) | -6.8% | **1885.8 MB/s (1596–1926)** | 1771.4 MB/s (1629–1892) | +6.5% | 2.67 / 4.16 ms |
| `tuic` | **508.1 MB/s (496–560)** | 487.9 MB/s (467–502) | +4.1% | **564.6 MB/s (556–593)** | 463.2 MB/s (435–487) | +21.9% | 3.06 / 3.52 ms |
| `naive` | **1406.4 MB/s (1243–1584)** | 644.8 MB/s (641–677) | +118.1% | **1552.8 MB/s (1437–1566)** | 827.5 MB/s (801–902) | +87.6% | 3.46 / 6.65 ms |
| `http` | **3821.7 MB/s (3395–4253)** | 3625.7 MB/s (3555–4127) | +5.4% | **5116.3 MB/s (4743–5353)** | 4909.5 MB/s (4895–5029) | +4.2% | 3.03 / 3.31 ms |
| `socks` | **3848.2 MB/s (3556–4064)** | 3607.6 MB/s (3242–3689) | +6.7% | **5097.1 MB/s (4778–5439)** | 4572.0 MB/s (4412–5081) | +11.5% | 3.61 / 3.67 ms |
| `shadowtls` | **740.9 MB/s (730–773)** | 452.3 MB/s (441–476) | +63.8% | **1026.1 MB/s (1012–1066)** | 739.3 MB/s (721–797) | +38.8% | 19.20 / 23.96 ms |
| `shadowtls-ss2022` | **735.6 MB/s (734–848)** | 557.1 MB/s (528–589) | +32.0% | **1033.5 MB/s (990–1072)** | 879.0 MB/s (853–920) | +17.6% | 20.42 / 25.61 ms |
| `shadowtls-snell-v6` | **757.5 MB/s (736–841)** | 453.3 MB/s (445–478) | +67.1% | **998.8 MB/s (972–1021)** | 796.0 MB/s (741–832) | +25.5% | 21.50 / 23.28 ms |
| `shadowtls-vless-plain` | **706.4 MB/s (688–741)** | 652.5 MB/s (624–674) | +8.3% | **1096.5 MB/s (1060–1122)** | 1018.8 MB/s (956–1057) | +7.6% | 19.91 / 25.85 ms |
| `shadowtls-vmess` | **741.2 MB/s (712–773)** | 464.1 MB/s (436–487) | +59.7% | **983.7 MB/s (969–1028)** | 779.7 MB/s (744–795) | +26.2% | 21.01 / 26.72 ms |
| `shadowtls-trojan` | **759.1 MB/s (712–777)** | 485.8 MB/s (459–555) | +56.2% | **1020.0 MB/s (1006–1041)** | 785.8 MB/s (751–820) | +29.8% | 24.13 / 29.54 ms |
| `trusttunnel-h2` | **1401.5 MB/s (1293–1530)** | - | - | **1926.2 MB/s (1730–1981)** | - | - | 3.14 / - ms |
| `trusttunnel-h3` | **550.6 MB/s (489–587)** | - | - | **981.0 MB/s (889–997)** | - | - | 2.97 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1982.1 MB/s (1934–2232) | 1252.9 MB/s (1131–1291) | +58.2% | 2569.6 MB/s (2285–2836) | 2264.2 MB/s (2201–2404) | +13.5% |
| `ss-chacha20` | 1192.2 MB/s (896–1251) | 827.1 MB/s (728–892) | +44.1% | 1413.0 MB/s (1285–1461) | 1338.5 MB/s (1311–1398) | +5.6% |
| `ss-2022` | 2228.2 MB/s (2057–2362) | 1613.4 MB/s (1516–1689) | +38.1% | 2855.2 MB/s (2472–2982) | 2540.4 MB/s (2347–2703) | +12.4% |
| `ss-2022-multi` | 2192.3 MB/s (2066–2221) | N/A | N/A | 2631.4 MB/s (2594–2867) | N/A | N/A |
| `vless-plain` | 3888.8 MB/s (3613–4349) | 2991.5 MB/s (2966–3151) | +30.0% | 5250.1 MB/s (5035–5504) | 4590.0 MB/s (4346–4793) | +14.4% |
| `vless-tls-vision` | 2071.3 MB/s (1904–2138) | 1552.9 MB/s (1461–1646) | +33.4% | 2736.4 MB/s (2680–2904) | 2346.9 MB/s (2130–2374) | +16.6% |
| `vless-reality-vision` | 1925.6 MB/s (1807–1976) | 1299.4 MB/s (1230–1392) | +48.2% | 2484.5 MB/s (2373–2533) | 1933.4 MB/s (1858–1991) | +28.5% |
| `trojan-tls` | 2212.7 MB/s (1840–2409) | 1676.1 MB/s (1605–1816) | +32.0% | 2715.3 MB/s (2527–2856) | 2421.1 MB/s (2369–2471) | +12.2% |
| `hysteria2` | 653.7 MB/s (526–693) | 466.2 MB/s (429–482) | +40.2% | 607.2 MB/s (578–616) | 546.6 MB/s (540–585) | +11.1% |
| `snell-v6` | 2042.4 MB/s (1866–2087) | 1109.5 MB/s (1063–1141) | +84.1% | 2488.4 MB/s (2410–2513) | 1965.7 MB/s (1844–2076) | +26.6% |
| `vmess` | 1350.8 MB/s (1227–1551) | N/A | N/A | 2112.5 MB/s (1990–2202) | N/A | N/A |
| `anytls` | 1028.5 MB/s (820–1294) | N/A | N/A | 1885.8 MB/s (1596–1926) | N/A | N/A |
| `tuic` | 508.1 MB/s (496–560) | N/A | N/A | 564.6 MB/s (556–593) | N/A | N/A |
| `naive` | 1406.4 MB/s (1243–1584) | N/A | N/A | 1552.8 MB/s (1437–1566) | N/A | N/A |
| `http` | 3821.7 MB/s (3395–4253) | N/A | N/A | 5116.3 MB/s (4743–5353) | N/A | N/A |
| `socks` | 3848.2 MB/s (3556–4064) | N/A | N/A | 5097.1 MB/s (4778–5439) | N/A | N/A |
| `shadowtls` | 740.9 MB/s (730–773) | N/A | N/A | 1026.1 MB/s (1012–1066) | N/A | N/A |
| `shadowtls-ss2022` | 735.6 MB/s (734–848) | N/A | N/A | 1033.5 MB/s (990–1072) | N/A | N/A |
| `shadowtls-snell-v6` | 757.5 MB/s (736–841) | N/A | N/A | 998.8 MB/s (972–1021) | N/A | N/A |
| `shadowtls-vless-plain` | 706.4 MB/s (688–741) | N/A | N/A | 1096.5 MB/s (1060–1122) | N/A | N/A |
| `shadowtls-vmess` | 741.2 MB/s (712–773) | N/A | N/A | 983.7 MB/s (969–1028) | N/A | N/A |
| `shadowtls-trojan` | 759.1 MB/s (712–777) | N/A | N/A | 1020.0 MB/s (1006–1041) | N/A | N/A |
| `trusttunnel-h2` | 1401.5 MB/s (1293–1530) | N/A | N/A | 1926.2 MB/s (1730–1981) | N/A | N/A |
| `trusttunnel-h3` | 550.6 MB/s (489–587) | N/A | N/A | 981.0 MB/s (889–997) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1401.5 MB/s (1293–1530) | 597.3 MB/s (526–619) | +134.7% | 1926.2 MB/s (1730–1981) | 695.1 MB/s (675–717) | +177.1% | 3.14 / 3.45 ms | 0.656 / 2.625 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1982.1 MB/s (1934–2232) | 1409.4 MB/s (1363–2063) | +40.6% | 2569.6 MB/s (2285–2836) | 2451.4 MB/s (2242–2511) | +4.8% | 3.90 / 3.43 ms |
| `ss-chacha20` | 1192.2 MB/s (896–1251) | 983.9 MB/s (971–1117) | +21.2% | 1413.0 MB/s (1285–1461) | 1293.2 MB/s (1234–1384) | +9.3% | 3.33 / 3.44 ms |
| `ss-2022` | 2228.2 MB/s (2057–2362) | 1927.2 MB/s (1864–2100) | +15.6% | 2855.2 MB/s (2472–2982) | 2202.4 MB/s (2019–2249) | +29.6% | 3.12 / 4.92 ms |
| `ss-2022-multi` | 2192.3 MB/s (2066–2221) | 2065.5 MB/s (1722–2304) | +6.1% | 2631.4 MB/s (2594–2867) | 2523.9 MB/s (2384–2620) | +4.3% | 3.80 / 3.43 ms |
| `vless-plain` | 3888.8 MB/s (3613–4349) | 1808.4 MB/s (1703–1834) | +115.0% | 5250.1 MB/s (5035–5504) | 3303.7 MB/s (2902–3392) | +58.9% | 3.19 / 3.13 ms |
| `vless-tls-vision` | 2071.3 MB/s (1904–2138) | 1454.6 MB/s (1342–1757) | +42.4% | 2736.4 MB/s (2680–2904) | 2123.5 MB/s (2076–2190) | +28.9% | 6.49 / 7.13 ms |
| `vless-reality-vision` | 1925.6 MB/s (1807–1976) | N/A | N/A | 2484.5 MB/s (2373–2533) | N/A | N/A | 5.70 / N/A ms |
| `trojan-tls` | 2212.7 MB/s (1840–2409) | 1757.2 MB/s (1638–1870) | +25.9% | 2715.3 MB/s (2527–2856) | 2309.6 MB/s (2068–2362) | +17.6% | 6.33 / 4.07 ms |
| `hysteria2` | 653.7 MB/s (526–693) | 566.9 MB/s (516–633) | +15.3% | 607.2 MB/s (578–616) | 576.8 MB/s (561–578) | +5.3% | 3.77 / 3.36 ms |
| `snell-v6` | 2042.4 MB/s (1866–2087) | 1261.1 MB/s (1201–1282) | +62.0% | 2488.4 MB/s (2410–2513) | 2047.8 MB/s (1948–2116) | +21.5% | 3.17 / 3.61 ms |
| `vmess` | 1350.8 MB/s (1227–1551) | N/A | N/A | 2112.5 MB/s (1990–2202) | N/A | N/A | 3.24 / N/A ms |
| `anytls` | 1028.5 MB/s (820–1294) | N/A | N/A | 1885.8 MB/s (1596–1926) | N/A | N/A | 2.67 / N/A ms |
| `tuic` | 508.1 MB/s (496–560) | N/A | N/A | 564.6 MB/s (556–593) | N/A | N/A | 3.06 / N/A ms |
| `naive` | 1406.4 MB/s (1243–1584) | N/A | N/A | 1552.8 MB/s (1437–1566) | N/A | N/A | 3.46 / N/A ms |
| `http` | 3821.7 MB/s (3395–4253) | N/A | N/A | 5116.3 MB/s (4743–5353) | N/A | N/A | 3.03 / N/A ms |
| `socks` | 3848.2 MB/s (3556–4064) | N/A | N/A | 5097.1 MB/s (4778–5439) | N/A | N/A | 3.61 / N/A ms |
| `shadowtls` | 740.9 MB/s (730–773) | N/A | N/A | 1026.1 MB/s (1012–1066) | N/A | N/A | 19.20 / N/A ms |
| `shadowtls-ss2022` | 735.6 MB/s (734–848) | N/A | N/A | 1033.5 MB/s (990–1072) | N/A | N/A | 20.42 / N/A ms |
| `shadowtls-snell-v6` | 757.5 MB/s (736–841) | N/A | N/A | 998.8 MB/s (972–1021) | N/A | N/A | 21.50 / N/A ms |
| `shadowtls-vless-plain` | 706.4 MB/s (688–741) | N/A | N/A | 1096.5 MB/s (1060–1122) | N/A | N/A | 19.91 / N/A ms |
| `shadowtls-vmess` | 741.2 MB/s (712–773) | N/A | N/A | 983.7 MB/s (969–1028) | N/A | N/A | 21.01 / N/A ms |
| `shadowtls-trojan` | 759.1 MB/s (712–777) | N/A | N/A | 1020.0 MB/s (1006–1041) | N/A | N/A | 24.13 / N/A ms |
| `trusttunnel-h2` | 1401.5 MB/s (1293–1530) | N/A | N/A | 1926.2 MB/s (1730–1981) | N/A | N/A | 3.14 / N/A ms |
| `trusttunnel-h3` | 550.6 MB/s (489–587) | N/A | N/A | 981.0 MB/s (889–997) | N/A | N/A | 2.97 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1982.1 MB/s (1934–2232) | 862.7 MB/s (832–994) | +129.8% | 2569.6 MB/s (2285–2836) | 1800.8 MB/s (1644–1879) | +42.7% | 3.90 / 3.37 ms |
| `ss-chacha20` | 1192.2 MB/s (896–1251) | 695.6 MB/s (673–722) | +71.4% | 1413.0 MB/s (1285–1461) | 1153.8 MB/s (1053–1203) | +22.5% | 3.33 / 3.41 ms |
| `ss-2022` | 2228.2 MB/s (2057–2362) | 1630.4 MB/s (1435–1678) | +36.7% | 2855.2 MB/s (2472–2982) | 2236.4 MB/s (2037–2378) | +27.7% | 3.12 / 5.17 ms |
| `ss-2022-multi` | 2192.3 MB/s (2066–2221) | 1457.0 MB/s (1376–1631) | +50.5% | 2631.4 MB/s (2594–2867) | 2249.2 MB/s (2187–2452) | +17.0% | 3.80 / 3.49 ms |
| `vless-plain` | 3888.8 MB/s (3613–4349) | 3845.1 MB/s (3559–4011) | +1.1% | 5250.1 MB/s (5035–5504) | 4736.8 MB/s (4474–5006) | +10.8% | 3.19 / 3.58 ms |
| `vless-tls-vision` | 2071.3 MB/s (1904–2138) | 950.2 MB/s (894–963) | +118.0% | 2736.4 MB/s (2680–2904) | 1647.7 MB/s (1525–1748) | +66.1% | 6.49 / 5.71 ms |
| `vless-reality-vision` | 1925.6 MB/s (1807–1976) | 985.3 MB/s (861–1017) | +95.4% | 2484.5 MB/s (2373–2533) | 1689.7 MB/s (1589–1812) | +47.0% | 5.70 / 13.34 ms |
| `trojan-tls` | 2212.7 MB/s (1840–2409) | 976.3 MB/s (920–1058) | +126.6% | 2715.3 MB/s (2527–2856) | 1714.8 MB/s (1680–1842) | +58.4% | 6.33 / 10.29 ms |
| `hysteria2` | 653.7 MB/s (526–693) | 468.6 MB/s (444–480) | +39.5% | 607.2 MB/s (578–616) | 426.8 MB/s (414–438) | +42.3% | 3.77 / 3.32 ms |
| `snell-v6` | 2042.4 MB/s (1866–2087) | 855.6 MB/s (802–949) | +138.7% | 2488.4 MB/s (2410–2513) | 1514.9 MB/s (1451–1724) | +64.3% | 3.17 / 4.88 ms |
| `vmess` | 1350.8 MB/s (1227–1551) | 869.3 MB/s (823–966) | +55.4% | 2112.5 MB/s (1990–2202) | 1660.7 MB/s (1566–1789) | +27.2% | 3.24 / 4.32 ms |
| `anytls` | 1028.5 MB/s (820–1294) | 1300.1 MB/s (1208–1333) | -20.9% | 1885.8 MB/s (1596–1926) | 1750.7 MB/s (1545–1838) | +7.7% | 2.67 / 5.17 ms |
| `tuic` | 508.1 MB/s (496–560) | 364.9 MB/s (360–376) | +39.2% | 564.6 MB/s (556–593) | 405.7 MB/s (395–414) | +39.2% | 3.06 / 3.13 ms |
| `naive` | 1406.4 MB/s (1243–1584) | 781.1 MB/s (679–874) | +80.0% | 1552.8 MB/s (1437–1566) | 914.8 MB/s (880–951) | +69.7% | 3.46 / 4.50 ms |
| `http` | 3821.7 MB/s (3395–4253) | 3972.4 MB/s (3560–4139) | -3.8% | 5116.3 MB/s (4743–5353) | 5026.5 MB/s (4786–5192) | +1.8% | 3.03 / 3.55 ms |
| `socks` | 3848.2 MB/s (3556–4064) | 1599.6 MB/s (1533–1723) | +140.6% | 5097.1 MB/s (4778–5439) | 3884.3 MB/s (3368–4781) | +31.2% | 3.61 / 3.86 ms |
| `shadowtls` | 740.9 MB/s (730–773) | 505.2 MB/s (501–534) | +46.7% | 1026.1 MB/s (1012–1066) | 841.6 MB/s (784–863) | +21.9% | 19.20 / 23.44 ms |
| `shadowtls-ss2022` | 735.6 MB/s (734–848) | 631.6 MB/s (610–703) | +16.5% | 1033.5 MB/s (990–1072) | 907.6 MB/s (885–915) | +13.9% | 20.42 / 22.21 ms |
| `shadowtls-snell-v6` | 757.5 MB/s (736–841) | 508.8 MB/s (497–515) | +48.9% | 998.8 MB/s (972–1021) | 784.4 MB/s (755–815) | +27.3% | 21.50 / 23.21 ms |
| `shadowtls-vless-plain` | 706.4 MB/s (688–741) | 600.6 MB/s (585–608) | +17.6% | 1096.5 MB/s (1060–1122) | 957.3 MB/s (922–967) | +14.5% | 19.91 / 22.27 ms |
| `shadowtls-vmess` | 741.2 MB/s (712–773) | 523.1 MB/s (497–532) | +41.7% | 983.7 MB/s (969–1028) | 811.6 MB/s (810–833) | +21.2% | 21.01 / 22.30 ms |
| `shadowtls-trojan` | 759.1 MB/s (712–777) | 519.8 MB/s (498–535) | +46.0% | 1020.0 MB/s (1006–1041) | 811.1 MB/s (789–848) | +25.8% | 24.13 / 28.70 ms |
| `trusttunnel-h2` | 1401.5 MB/s (1293–1530) | N/A | N/A | 1926.2 MB/s (1730–1981) | N/A | N/A | 3.14 / N/A ms |
| `trusttunnel-h3` | 550.6 MB/s (489–587) | N/A | N/A | 981.0 MB/s (889–997) | N/A | N/A | 2.97 / N/A ms |
