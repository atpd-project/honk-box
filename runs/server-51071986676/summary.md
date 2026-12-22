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
| `ss-aes256` | **2459.9 MB/s (2280–2477)** | 1228.7 MB/s (1123–1298) | +100.2% | **2884.6 MB/s (2510–3062)** | 1765.6 MB/s (1716–1846) | +63.4% | 2.26 / 3.27 ms |
| `ss-chacha20` | **1309.2 MB/s (1281–1316)** | 774.7 MB/s (733–917) | +69.0% | **1594.6 MB/s (1379–1655)** | 1221.8 MB/s (1168–1268) | +30.5% | 2.43 / 2.69 ms |
| `ss-2022` | **1840.6 MB/s (1668–2178)** | 1603.7 MB/s (1524–1886) | +14.8% | **2687.6 MB/s (2519–2719)** | 2228.1 MB/s (2138–2248) | +20.6% | 2.58 / 3.22 ms |
| `ss-2022-multi` | **2087.9 MB/s (1668–2190)** | 1756.7 MB/s (1607–1971) | +18.9% | **2550.0 MB/s (2389–2710)** | 2263.2 MB/s (2172–2424) | +12.7% | 2.22 / 2.96 ms |
| `vless-plain` | **4457.4 MB/s (4178–5777)** | 3116.3 MB/s (2721–3389) | +43.0% | **6112.7 MB/s (5578–6287)** | 3953.4 MB/s (3078–4250) | +54.6% | 2.54 / 3.12 ms |
| `vless-tls-vision` | **2401.1 MB/s (1932–2500)** | 1271.2 MB/s (1241–1392) | +88.9% | **2653.6 MB/s (2567–2783)** | 1749.6 MB/s (1639–1775) | +51.7% | 4.14 / 6.89 ms |
| `vless-reality-vision` | **2128.5 MB/s (2069–2364)** | 1156.2 MB/s (1092–1203) | +84.1% | **2745.6 MB/s (2675–2805)** | 1582.7 MB/s (1517–1770) | +73.5% | 7.78 / 22.41 ms |
| `trojan-tls` | **2283.6 MB/s (2020–2591)** | 1295.7 MB/s (1276–1347) | +76.2% | **2993.3 MB/s (2722–3073)** | 1892.8 MB/s (1812–1916) | +58.1% | 4.52 / 10.04 ms |
| `hysteria2` | **881.9 MB/s (691–897)** | 530.7 MB/s (517–581) | +66.2% | **811.6 MB/s (801–846)** | 500.6 MB/s (452–512) | +62.1% | 2.50 / 3.36 ms |
| `snell-v6` | **2194.5 MB/s (2047–2291)** | 1024.5 MB/s (991–1050) | +114.2% | **2623.9 MB/s (2567–2659)** | 1495.7 MB/s (1475–1591) | +75.4% | 3.02 / 3.19 ms |
| `vmess` | **1753.0 MB/s (1627–1949)** | 1215.9 MB/s (1111–1239) | +44.2% | **2328.6 MB/s (2268–2512)** | 1694.2 MB/s (1670–1829) | +37.4% | 2.32 / 3.77 ms |
| `anytls` | **1519.3 MB/s (964–1828)** | 1319.0 MB/s (1290–1645) | +15.2% | **2049.0 MB/s (1728–2284)** | 2084.6 MB/s (2020–2164) | -1.7% | 3.16 / 3.72 ms |
| `tuic` | **684.0 MB/s (650–699)** | 537.6 MB/s (523–562) | +27.2% | **659.4 MB/s (653–676)** | 483.1 MB/s (470–513) | +36.5% | 2.27 / 3.35 ms |
| `naive` | **1645.2 MB/s (1477–1695)** | 832.0 MB/s (817–868) | +97.7% | **1648.3 MB/s (1474–1749)** | 902.6 MB/s (873–1012) | +82.6% | 2.94 / 4.80 ms |
| `http` | **4909.1 MB/s (4612–5525)** | 4656.3 MB/s (4483–4908) | +5.4% | **5931.0 MB/s (5883–6112)** | 5660.6 MB/s (5432–5871) | +4.8% | 2.38 / 3.14 ms |
| `socks` | **4882.1 MB/s (4710–5605)** | 4811.6 MB/s (3752–4928) | +1.5% | **5807.6 MB/s (5256–6394)** | 5470.6 MB/s (5424–5868) | +6.2% | 2.79 / 3.04 ms |
| `shadowtls` | **890.2 MB/s (861–935)** | 549.3 MB/s (524–605) | +62.1% | **1088.9 MB/s (1038–1114)** | 791.8 MB/s (740–825) | +37.5% | 17.28 / 15.57 ms |
| `shadowtls-ss2022` | **724.0 MB/s (709–756)** | 630.1 MB/s (572–682) | +14.9% | **1014.1 MB/s (995–1020)** | 982.3 MB/s (937–1017) | +3.2% | 15.75 / 16.94 ms |
| `shadowtls-snell-v6` | **849.2 MB/s (792–882)** | 587.3 MB/s (575–624) | +44.6% | **1032.2 MB/s (1015–1056)** | 857.1 MB/s (790–876) | +20.4% | 20.20 / 25.39 ms |
| `shadowtls-vless-plain` | **847.5 MB/s (782–881)** | 760.3 MB/s (670–855) | +11.5% | **1220.3 MB/s (1061–1251)** | 1144.5 MB/s (1051–1164) | +6.6% | 18.77 / 20.18 ms |
| `shadowtls-vmess` | **803.9 MB/s (764–832)** | 530.1 MB/s (488–606) | +51.6% | **1039.1 MB/s (1010–1076)** | 826.1 MB/s (773–848) | +25.8% | 18.05 / 19.11 ms |
| `shadowtls-trojan` | **835.1 MB/s (777–866)** | 690.9 MB/s (663–705) | +20.9% | **1072.6 MB/s (1066–1093)** | 899.2 MB/s (863–919) | +19.3% | 20.37 / 27.30 ms |
| `trusttunnel-h2` | **1579.8 MB/s (1522–1644)** | - | - | **2176.1 MB/s (2134–2241)** | - | - | 2.45 / - ms |
| `trusttunnel-h3` | **739.6 MB/s (706–755)** | - | - | **1122.4 MB/s (1091–1165)** | - | - | 2.50 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2459.9 MB/s (2280–2477) | 1363.0 MB/s (1262–1549) | +80.5% | 2884.6 MB/s (2510–3062) | 2437.6 MB/s (2314–2550) | +18.3% |
| `ss-chacha20` | 1309.2 MB/s (1281–1316) | 820.5 MB/s (815–1029) | +59.6% | 1594.6 MB/s (1379–1655) | 1472.5 MB/s (1443–1503) | +8.3% |
| `ss-2022` | 1840.6 MB/s (1668–2178) | 1761.2 MB/s (1708–1893) | +4.5% | 2687.6 MB/s (2519–2719) | 2586.8 MB/s (2369–2660) | +3.9% |
| `ss-2022-multi` | 2087.9 MB/s (1668–2190) | N/A | N/A | 2550.0 MB/s (2389–2710) | N/A | N/A |
| `vless-plain` | 4457.4 MB/s (4178–5777) | 3776.1 MB/s (3538–4486) | +18.0% | 6112.7 MB/s (5578–6287) | 5017.1 MB/s (4958–5545) | +21.8% |
| `vless-tls-vision` | 2401.1 MB/s (1932–2500) | 1703.3 MB/s (1499–1756) | +41.0% | 2653.6 MB/s (2567–2783) | 2433.3 MB/s (2307–2525) | +9.1% |
| `vless-reality-vision` | 2128.5 MB/s (2069–2364) | 1505.8 MB/s (1291–1611) | +41.4% | 2745.6 MB/s (2675–2805) | 2155.1 MB/s (2002–2289) | +27.4% |
| `trojan-tls` | 2283.6 MB/s (2020–2591) | 1741.5 MB/s (1716–1810) | +31.1% | 2993.3 MB/s (2722–3073) | 2531.9 MB/s (2482–2626) | +18.2% |
| `hysteria2` | 881.9 MB/s (691–897) | 629.0 MB/s (613–634) | +40.2% | 811.6 MB/s (801–846) | 674.3 MB/s (655–685) | +20.4% |
| `snell-v6` | 2194.5 MB/s (2047–2291) | 1205.6 MB/s (1177–1217) | +82.0% | 2623.9 MB/s (2567–2659) | 2016.9 MB/s (1974–2185) | +30.1% |
| `vmess` | 1753.0 MB/s (1627–1949) | N/A | N/A | 2328.6 MB/s (2268–2512) | N/A | N/A |
| `anytls` | 1519.3 MB/s (964–1828) | N/A | N/A | 2049.0 MB/s (1728–2284) | N/A | N/A |
| `tuic` | 684.0 MB/s (650–699) | N/A | N/A | 659.4 MB/s (653–676) | N/A | N/A |
| `naive` | 1645.2 MB/s (1477–1695) | N/A | N/A | 1648.3 MB/s (1474–1749) | N/A | N/A |
| `http` | 4909.1 MB/s (4612–5525) | N/A | N/A | 5931.0 MB/s (5883–6112) | N/A | N/A |
| `socks` | 4882.1 MB/s (4710–5605) | N/A | N/A | 5807.6 MB/s (5256–6394) | N/A | N/A |
| `shadowtls` | 890.2 MB/s (861–935) | N/A | N/A | 1088.9 MB/s (1038–1114) | N/A | N/A |
| `shadowtls-ss2022` | 724.0 MB/s (709–756) | N/A | N/A | 1014.1 MB/s (995–1020) | N/A | N/A |
| `shadowtls-snell-v6` | 849.2 MB/s (792–882) | N/A | N/A | 1032.2 MB/s (1015–1056) | N/A | N/A |
| `shadowtls-vless-plain` | 847.5 MB/s (782–881) | N/A | N/A | 1220.3 MB/s (1061–1251) | N/A | N/A |
| `shadowtls-vmess` | 803.9 MB/s (764–832) | N/A | N/A | 1039.1 MB/s (1010–1076) | N/A | N/A |
| `shadowtls-trojan` | 835.1 MB/s (777–866) | N/A | N/A | 1072.6 MB/s (1066–1093) | N/A | N/A |
| `trusttunnel-h2` | 1579.8 MB/s (1522–1644) | N/A | N/A | 2176.1 MB/s (2134–2241) | N/A | N/A |
| `trusttunnel-h3` | 739.6 MB/s (706–755) | N/A | N/A | 1122.4 MB/s (1091–1165) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1579.8 MB/s (1522–1644) | 799.6 MB/s (759–916) | +97.6% | 2176.1 MB/s (2134–2241) | 936.9 MB/s (895–955) | +132.3% | 2.45 / 2.84 ms | 0.594 / 2.031 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2459.9 MB/s (2280–2477) | 1673.8 MB/s (1600–1735) | +47.0% | 2884.6 MB/s (2510–3062) | 2648.5 MB/s (2544–2746) | +8.9% | 2.26 / 2.31 ms |
| `ss-chacha20` | 1309.2 MB/s (1281–1316) | 859.3 MB/s (843–1054) | +52.4% | 1594.6 MB/s (1379–1655) | 1407.7 MB/s (1336–1488) | +13.3% | 2.43 / 2.37 ms |
| `ss-2022` | 1840.6 MB/s (1668–2178) | 2006.1 MB/s (1980–2066) | -8.2% | 2687.6 MB/s (2519–2719) | 2925.3 MB/s (2678–2953) | -8.1% | 2.58 / 2.31 ms |
| `ss-2022-multi` | 2087.9 MB/s (1668–2190) | 2131.1 MB/s (1769–2140) | -2.0% | 2550.0 MB/s (2389–2710) | 2894.9 MB/s (2513–2933) | -11.9% | 2.22 / 2.55 ms |
| `vless-plain` | 4457.4 MB/s (4178–5777) | 2949.2 MB/s (2167–3173) | +51.1% | 6112.7 MB/s (5578–6287) | 4067.9 MB/s (3559–4109) | +50.3% | 2.54 / 2.56 ms |
| `vless-tls-vision` | 2401.1 MB/s (1932–2500) | 1674.5 MB/s (1491–1839) | +43.4% | 2653.6 MB/s (2567–2783) | 2440.3 MB/s (2420–2604) | +8.7% | 4.14 / 5.45 ms |
| `vless-reality-vision` | 2128.5 MB/s (2069–2364) | N/A | N/A | 2745.6 MB/s (2675–2805) | N/A | N/A | 7.78 / N/A ms |
| `trojan-tls` | 2283.6 MB/s (2020–2591) | 2050.1 MB/s (1926–2116) | +11.4% | 2993.3 MB/s (2722–3073) | 2546.4 MB/s (2362–2621) | +17.6% | 4.52 / 3.47 ms |
| `hysteria2` | 881.9 MB/s (691–897) | 826.6 MB/s (700–874) | +6.7% | 811.6 MB/s (801–846) | 768.6 MB/s (752–803) | +5.6% | 2.50 / 2.64 ms |
| `snell-v6` | 2194.5 MB/s (2047–2291) | 2005.6 MB/s (1752–2191) | +9.4% | 2623.9 MB/s (2567–2659) | 2245.6 MB/s (2207–2375) | +16.8% | 3.02 / 2.34 ms |
| `vmess` | 1753.0 MB/s (1627–1949) | N/A | N/A | 2328.6 MB/s (2268–2512) | N/A | N/A | 2.32 / N/A ms |
| `anytls` | 1519.3 MB/s (964–1828) | N/A | N/A | 2049.0 MB/s (1728–2284) | N/A | N/A | 3.16 / N/A ms |
| `tuic` | 684.0 MB/s (650–699) | N/A | N/A | 659.4 MB/s (653–676) | N/A | N/A | 2.27 / N/A ms |
| `naive` | 1645.2 MB/s (1477–1695) | N/A | N/A | 1648.3 MB/s (1474–1749) | N/A | N/A | 2.94 / N/A ms |
| `http` | 4909.1 MB/s (4612–5525) | N/A | N/A | 5931.0 MB/s (5883–6112) | N/A | N/A | 2.38 / N/A ms |
| `socks` | 4882.1 MB/s (4710–5605) | N/A | N/A | 5807.6 MB/s (5256–6394) | N/A | N/A | 2.79 / N/A ms |
| `shadowtls` | 890.2 MB/s (861–935) | N/A | N/A | 1088.9 MB/s (1038–1114) | N/A | N/A | 17.28 / N/A ms |
| `shadowtls-ss2022` | 724.0 MB/s (709–756) | N/A | N/A | 1014.1 MB/s (995–1020) | N/A | N/A | 15.75 / N/A ms |
| `shadowtls-snell-v6` | 849.2 MB/s (792–882) | N/A | N/A | 1032.2 MB/s (1015–1056) | N/A | N/A | 20.20 / N/A ms |
| `shadowtls-vless-plain` | 847.5 MB/s (782–881) | N/A | N/A | 1220.3 MB/s (1061–1251) | N/A | N/A | 18.77 / N/A ms |
| `shadowtls-vmess` | 803.9 MB/s (764–832) | N/A | N/A | 1039.1 MB/s (1010–1076) | N/A | N/A | 18.05 / N/A ms |
| `shadowtls-trojan` | 835.1 MB/s (777–866) | N/A | N/A | 1072.6 MB/s (1066–1093) | N/A | N/A | 20.37 / N/A ms |
| `trusttunnel-h2` | 1579.8 MB/s (1522–1644) | N/A | N/A | 2176.1 MB/s (2134–2241) | N/A | N/A | 2.45 / N/A ms |
| `trusttunnel-h3` | 739.6 MB/s (706–755) | N/A | N/A | 1122.4 MB/s (1091–1165) | N/A | N/A | 2.50 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2459.9 MB/s (2280–2477) | 1157.6 MB/s (1132–1209) | +112.5% | 2884.6 MB/s (2510–3062) | 1988.0 MB/s (1710–2150) | +45.1% | 2.26 / 2.90 ms |
| `ss-chacha20` | 1309.2 MB/s (1281–1316) | 961.2 MB/s (752–1022) | +36.2% | 1594.6 MB/s (1379–1655) | 1362.3 MB/s (1281–1403) | +17.1% | 2.43 / 2.78 ms |
| `ss-2022` | 1840.6 MB/s (1668–2178) | 1611.2 MB/s (1584–2010) | +14.2% | 2687.6 MB/s (2519–2719) | 2492.4 MB/s (2365–2568) | +7.8% | 2.58 / 2.46 ms |
| `ss-2022-multi` | 2087.9 MB/s (1668–2190) | 1604.1 MB/s (1511–1828) | +30.2% | 2550.0 MB/s (2389–2710) | 2604.3 MB/s (2406–2711) | -2.1% | 2.22 / 2.96 ms |
| `vless-plain` | 4457.4 MB/s (4178–5777) | 4236.8 MB/s (3778–4396) | +5.2% | 6112.7 MB/s (5578–6287) | 5363.5 MB/s (5259–5601) | +14.0% | 2.54 / 2.34 ms |
| `vless-tls-vision` | 2401.1 MB/s (1932–2500) | 1326.5 MB/s (1235–1351) | +81.0% | 2653.6 MB/s (2567–2783) | 1935.6 MB/s (1879–2084) | +37.1% | 4.14 / 9.52 ms |
| `vless-reality-vision` | 2128.5 MB/s (2069–2364) | 1273.5 MB/s (1170–1320) | +67.1% | 2745.6 MB/s (2675–2805) | 1903.4 MB/s (1744–2004) | +44.2% | 7.78 / 12.53 ms |
| `trojan-tls` | 2283.6 MB/s (2020–2591) | 1337.5 MB/s (1262–1350) | +70.7% | 2993.3 MB/s (2722–3073) | 1953.2 MB/s (1804–2088) | +53.3% | 4.52 / 8.91 ms |
| `hysteria2` | 881.9 MB/s (691–897) | 570.1 MB/s (535–592) | +54.7% | 811.6 MB/s (801–846) | 519.0 MB/s (511–524) | +56.4% | 2.50 / 2.78 ms |
| `snell-v6` | 2194.5 MB/s (2047–2291) | 1107.4 MB/s (1080–1213) | +98.2% | 2623.9 MB/s (2567–2659) | 1917.6 MB/s (1659–1935) | +36.8% | 3.02 / 3.13 ms |
| `vmess` | 1753.0 MB/s (1627–1949) | 1134.4 MB/s (1090–1152) | +54.5% | 2328.6 MB/s (2268–2512) | 1878.9 MB/s (1853–2011) | +23.9% | 2.32 / 3.58 ms |
| `anytls` | 1519.3 MB/s (964–1828) | 1659.9 MB/s (1493–1692) | -8.5% | 2049.0 MB/s (1728–2284) | 1868.2 MB/s (1833–1960) | +9.7% | 3.16 / 4.61 ms |
| `tuic` | 684.0 MB/s (650–699) | 483.3 MB/s (457–493) | +41.5% | 659.4 MB/s (653–676) | 461.9 MB/s (458–469) | +42.7% | 2.27 / 2.82 ms |
| `naive` | 1645.2 MB/s (1477–1695) | 1032.6 MB/s (939–1072) | +59.3% | 1648.3 MB/s (1474–1749) | 989.5 MB/s (933–1052) | +66.6% | 2.94 / 4.20 ms |
| `http` | 4909.1 MB/s (4612–5525) | 4555.1 MB/s (4545–4900) | +7.8% | 5931.0 MB/s (5883–6112) | 5377.0 MB/s (5209–5624) | +10.3% | 2.38 / 2.31 ms |
| `socks` | 4882.1 MB/s (4710–5605) | 1683.4 MB/s (1623–2087) | +190.0% | 5807.6 MB/s (5256–6394) | 3790.6 MB/s (3519–3872) | +53.2% | 2.79 / 3.11 ms |
| `shadowtls` | 890.2 MB/s (861–935) | 630.2 MB/s (618–677) | +41.3% | 1088.9 MB/s (1038–1114) | 891.7 MB/s (873–926) | +22.1% | 17.28 / 20.27 ms |
| `shadowtls-ss2022` | 724.0 MB/s (709–756) | 795.2 MB/s (771–803) | -9.0% | 1014.1 MB/s (995–1020) | 1000.8 MB/s (975–1025) | +1.3% | 15.75 / 19.69 ms |
| `shadowtls-snell-v6` | 849.2 MB/s (792–882) | 628.5 MB/s (611–672) | +35.1% | 1032.2 MB/s (1015–1056) | 870.5 MB/s (829–876) | +18.6% | 20.20 / 23.21 ms |
| `shadowtls-vless-plain` | 847.5 MB/s (782–881) | 758.4 MB/s (726–797) | +11.8% | 1220.3 MB/s (1061–1251) | 1071.0 MB/s (1044–1086) | +13.9% | 18.77 / 18.33 ms |
| `shadowtls-vmess` | 803.9 MB/s (764–832) | 647.8 MB/s (642–695) | +24.1% | 1039.1 MB/s (1010–1076) | 896.6 MB/s (863–913) | +15.9% | 18.05 / 20.80 ms |
| `shadowtls-trojan` | 835.1 MB/s (777–866) | 668.0 MB/s (623–696) | +25.0% | 1072.6 MB/s (1066–1093) | 902.9 MB/s (865–930) | +18.8% | 20.37 / 26.63 ms |
| `trusttunnel-h2` | 1579.8 MB/s (1522–1644) | N/A | N/A | 2176.1 MB/s (2134–2241) | N/A | N/A | 2.45 / N/A ms |
| `trusttunnel-h3` | 739.6 MB/s (706–755) | N/A | N/A | 1122.4 MB/s (1091–1165) | N/A | N/A | 2.50 / N/A ms |
