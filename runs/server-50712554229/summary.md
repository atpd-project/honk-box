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
| `ss-aes256` | **1922.5 MB/s (1909–2119)** | 585.7 MB/s (551–606) | +228.2% | **2549.0 MB/s (2266–2573)** | 1072.7 MB/s (1037–1082) | +137.6% | 3.50 / 4.06 ms |
| `ss-chacha20` | **1165.1 MB/s (959–1237)** | 531.2 MB/s (508–567) | +119.3% | **1456.3 MB/s (1379–1599)** | 921.0 MB/s (880–937) | +58.1% | 2.93 / 5.48 ms |
| `ss-2022` | **2075.1 MB/s (1831–2190)** | 1146.5 MB/s (1061–1293) | +81.0% | **2537.7 MB/s (2359–2717)** | 1688.4 MB/s (1585–1780) | +50.3% | 4.12 / 6.07 ms |
| `ss-2022-multi` | **2127.3 MB/s (1792–2253)** | 1092.1 MB/s (1034–1219) | +94.8% | **2585.9 MB/s (2497–2825)** | 1664.7 MB/s (1566–1705) | +55.3% | 3.45 / 4.52 ms |
| `vless-plain` | **3959.7 MB/s (3373–4318)** | 2522.3 MB/s (2334–2573) | +57.0% | **4902.2 MB/s (4626–4987)** | 3248.3 MB/s (3162–3388) | +50.9% | 3.88 / 4.13 ms |
| `vless-tls-vision` | **1732.4 MB/s (1634–2029)** | 689.1 MB/s (665–751) | +151.4% | **2279.8 MB/s (2109–2353)** | 1141.9 MB/s (1024–1158) | +99.7% | 6.29 / 16.64 ms |
| `vless-reality-vision` | **1055.2 MB/s (971–1205)** | 646.1 MB/s (635–727) | +63.3% | **2047.8 MB/s (1925–2158)** | 1076.0 MB/s (1031–1105) | +90.3% | 5.72 / 30.53 ms |
| `trojan-tls` | **1971.0 MB/s (1942–2001)** | 730.3 MB/s (714–768) | +169.9% | **2476.7 MB/s (2342–2601)** | 1154.7 MB/s (1077–1251) | +114.5% | 7.65 / 12.92 ms |
| `hysteria2` | **518.9 MB/s (477–533)** | 390.5 MB/s (385–412) | +32.9% | **524.0 MB/s (517–540)** | 369.2 MB/s (353–374) | +41.9% | 3.10 / 3.80 ms |
| `snell-v6` | **1535.0 MB/s (1513–1558)** | 472.5 MB/s (455–491) | +224.9% | **2244.3 MB/s (2225–2380)** | 917.0 MB/s (823–943) | +144.7% | 4.77 / 7.65 ms |
| `vmess` | **1225.2 MB/s (1188–1332)** | 601.7 MB/s (554–610) | +103.6% | **1834.6 MB/s (1811–1942)** | 1024.1 MB/s (982–1094) | +79.1% | 3.17 / 5.60 ms |
| `anytls` | **1303.5 MB/s (958–1897)** | 909.2 MB/s (868–996) | +43.4% | **2056.3 MB/s (1708–2127)** | 1294.2 MB/s (1196–1339) | +58.9% | 2.93 / 6.07 ms |
| `tuic` | **418.3 MB/s (373–453)** | 380.1 MB/s (366–406) | +10.0% | **461.3 MB/s (454–475)** | 365.6 MB/s (351–389) | +26.2% | 3.16 / 4.13 ms |
| `naive` | **1282.4 MB/s (1039–1397)** | 466.7 MB/s (438–478) | +174.8% | **1329.9 MB/s (1290–1420)** | 561.3 MB/s (552–567) | +136.9% | 2.96 / 6.56 ms |
| `http` | **3845.6 MB/s (3578–4055)** | 3851.3 MB/s (3786–4111) | -0.1% | **3529.4 MB/s (3151–4538)** | 4523.8 MB/s (4357–4599) | -22.0% | 3.01 / 5.03 ms |
| `socks` | **4051.1 MB/s (3912–4096)** | 4096.5 MB/s (4039–4251) | -1.1% | **4737.1 MB/s (4728–4800)** | 4421.1 MB/s (4081–4630) | +7.1% | 4.85 / 5.40 ms |
| `shadowtls` | **1885.4 MB/s (1713–2077)** | 321.6 MB/s (309–350) | +486.3% | **2309.4 MB/s (2076–2641)** | 535.4 MB/s (505–552) | +331.3% | 3.65 / 40.05 ms |
| `shadowtls-ss2022` | **2077.1 MB/s (1832–2202)** | 461.7 MB/s (396–499) | +349.9% | **2756.3 MB/s (2619–2800)** | 755.9 MB/s (710–769) | +264.7% | 3.35 / 39.09 ms |
| `shadowtls-snell-v6` | **1516.6 MB/s (1485–1704)** | 359.5 MB/s (313–386) | +321.9% | **2251.4 MB/s (2028–2393)** | 627.1 MB/s (618–654) | +259.0% | 3.46 / 43.02 ms |
| `shadowtls-vless-plain` | **4002.4 MB/s (3442–4257)** | 548.0 MB/s (430–563) | +630.4% | **3672.7 MB/s (2942–4859)** | 952.5 MB/s (890–1022) | +285.6% | 3.50 / 46.74 ms |
| `shadowtls-vmess` | **1183.7 MB/s (1140–1428)** | 357.2 MB/s (323–363) | +231.4% | **1963.8 MB/s (1883–2063)** | 578.7 MB/s (562–588) | +239.3% | 3.58 / 42.46 ms |
| `shadowtls-trojan` | **1813.4 MB/s (1720–1847)** | 411.7 MB/s (361–441) | +340.4% | **2627.1 MB/s (2509–2666)** | 668.8 MB/s (614–686) | +292.8% | 7.15 / 48.42 ms |
| `trusttunnel-h2` | **1071.5 MB/s (1037–1099)** | - | - | **1703.9 MB/s (1635–1749)** | - | - | 3.32 / - ms |
| `trusttunnel-h3` | **444.5 MB/s (413–455)** | - | - | **817.3 MB/s (758–832)** | - | - | 4.04 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1922.5 MB/s (1909–2119) | 947.2 MB/s (753–1035) | +103.0% | 2549.0 MB/s (2266–2573) | 1867.5 MB/s (1732–1886) | +36.5% |
| `ss-chacha20` | 1165.1 MB/s (959–1237) | 778.9 MB/s (607–783) | +49.6% | 1456.3 MB/s (1379–1599) | 1327.3 MB/s (1267–1401) | +9.7% |
| `ss-2022` | 2075.1 MB/s (1831–2190) | 1264.9 MB/s (1191–1372) | +64.0% | 2537.7 MB/s (2359–2717) | 2326.3 MB/s (2236–2404) | +9.1% |
| `ss-2022-multi` | 2127.3 MB/s (1792–2253) | N/A | N/A | 2585.9 MB/s (2497–2825) | N/A | N/A |
| `vless-plain` | 3959.7 MB/s (3373–4318) | 2711.2 MB/s (2688–2891) | +46.0% | 4902.2 MB/s (4626–4987) | 4035.8 MB/s (3929–4171) | +21.5% |
| `vless-tls-vision` | 1732.4 MB/s (1634–2029) | 1300.9 MB/s (1247–1516) | +33.2% | 2279.8 MB/s (2109–2353) | 2024.0 MB/s (1996–2160) | +12.6% |
| `vless-reality-vision` | 1055.2 MB/s (971–1205) | N/A | N/A | 2047.8 MB/s (1925–2158) | N/A | N/A |
| `trojan-tls` | 1971.0 MB/s (1942–2001) | 1303.6 MB/s (1266–1546) | +51.2% | 2476.7 MB/s (2342–2601) | 2219.4 MB/s (2185–2335) | +11.6% |
| `hysteria2` | 518.9 MB/s (477–533) | 410.5 MB/s (401–424) | +26.4% | 524.0 MB/s (517–540) | 466.7 MB/s (458–479) | +12.3% |
| `snell-v6` | 1535.0 MB/s (1513–1558) | 987.6 MB/s (964–1035) | +55.4% | 2244.3 MB/s (2225–2380) | 1871.5 MB/s (1783–1907) | +19.9% |
| `vmess` | 1225.2 MB/s (1188–1332) | N/A | N/A | 1834.6 MB/s (1811–1942) | N/A | N/A |
| `anytls` | 1303.5 MB/s (958–1897) | N/A | N/A | 2056.3 MB/s (1708–2127) | N/A | N/A |
| `tuic` | 418.3 MB/s (373–453) | N/A | N/A | 461.3 MB/s (454–475) | N/A | N/A |
| `naive` | 1282.4 MB/s (1039–1397) | N/A | N/A | 1329.9 MB/s (1290–1420) | N/A | N/A |
| `http` | 3845.6 MB/s (3578–4055) | N/A | N/A | 3529.4 MB/s (3151–4538) | N/A | N/A |
| `socks` | 4051.1 MB/s (3912–4096) | N/A | N/A | 4737.1 MB/s (4728–4800) | N/A | N/A |
| `shadowtls` | 1885.4 MB/s (1713–2077) | N/A | N/A | 2309.4 MB/s (2076–2641) | N/A | N/A |
| `shadowtls-ss2022` | 2077.1 MB/s (1832–2202) | N/A | N/A | 2756.3 MB/s (2619–2800) | N/A | N/A |
| `shadowtls-snell-v6` | 1516.6 MB/s (1485–1704) | N/A | N/A | 2251.4 MB/s (2028–2393) | N/A | N/A |
| `shadowtls-vless-plain` | 4002.4 MB/s (3442–4257) | N/A | N/A | 3672.7 MB/s (2942–4859) | N/A | N/A |
| `shadowtls-vmess` | 1183.7 MB/s (1140–1428) | N/A | N/A | 1963.8 MB/s (1883–2063) | N/A | N/A |
| `shadowtls-trojan` | 1813.4 MB/s (1720–1847) | N/A | N/A | 2627.1 MB/s (2509–2666) | N/A | N/A |
| `trusttunnel-h2` | 1071.5 MB/s (1037–1099) | N/A | N/A | 1703.9 MB/s (1635–1749) | N/A | N/A |
| `trusttunnel-h3` | 444.5 MB/s (413–455) | N/A | N/A | 817.3 MB/s (758–832) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1071.5 MB/s (1037–1099) | 468.3 MB/s (447–477) | +128.8% | 1703.9 MB/s (1635–1749) | 572.5 MB/s (559–577) | +197.6% | 3.32 / 4.41 ms | 0.625 / 3.312 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1922.5 MB/s (1909–2119) | 1212.3 MB/s (1160–1255) | +58.6% | 2549.0 MB/s (2266–2573) | 1933.2 MB/s (1923–2145) | +31.9% | 3.50 / 3.71 ms |
| `ss-chacha20` | 1165.1 MB/s (959–1237) | 901.7 MB/s (895–934) | +29.2% | 1456.3 MB/s (1379–1599) | 1351.5 MB/s (1248–1366) | +7.8% | 2.93 / 3.46 ms |
| `ss-2022` | 2075.1 MB/s (1831–2190) | 1837.8 MB/s (1606–1869) | +12.9% | 2537.7 MB/s (2359–2717) | 2479.7 MB/s (2227–2531) | +2.3% | 4.12 / 3.57 ms |
| `ss-2022-multi` | 2127.3 MB/s (1792–2253) | 1533.9 MB/s (1423–1574) | +38.7% | 2585.9 MB/s (2497–2825) | 2395.3 MB/s (2193–2498) | +8.0% | 3.45 / 3.31 ms |
| `vless-plain` | 3959.7 MB/s (3373–4318) | 1919.3 MB/s (1906–1938) | +106.3% | 4902.2 MB/s (4626–4987) | 3183.3 MB/s (3158–3388) | +54.0% | 3.88 / 3.64 ms |
| `vless-tls-vision` | 1732.4 MB/s (1634–2029) | 1220.5 MB/s (1118–1274) | +41.9% | 2279.8 MB/s (2109–2353) | 1950.5 MB/s (1896–2031) | +16.9% | 6.29 / 5.13 ms |
| `vless-reality-vision` | 1055.2 MB/s (971–1205) | N/A | N/A | 2047.8 MB/s (1925–2158) | N/A | N/A | 5.72 / N/A ms |
| `trojan-tls` | 1971.0 MB/s (1942–2001) | 1565.8 MB/s (1546–1625) | +25.9% | 2476.7 MB/s (2342–2601) | 2192.5 MB/s (2135–2281) | +13.0% | 7.65 / 7.55 ms |
| `hysteria2` | 518.9 MB/s (477–533) | 487.0 MB/s (449–519) | +6.6% | 524.0 MB/s (517–540) | 513.0 MB/s (504–521) | +2.1% | 3.10 / 3.76 ms |
| `snell-v6` | 1535.0 MB/s (1513–1558) | 1300.7 MB/s (1248–1372) | +18.0% | 2244.3 MB/s (2225–2380) | 1978.8 MB/s (1902–2050) | +13.4% | 4.77 / 3.37 ms |
| `vmess` | 1225.2 MB/s (1188–1332) | N/A | N/A | 1834.6 MB/s (1811–1942) | N/A | N/A | 3.17 / N/A ms |
| `anytls` | 1303.5 MB/s (958–1897) | N/A | N/A | 2056.3 MB/s (1708–2127) | N/A | N/A | 2.93 / N/A ms |
| `tuic` | 418.3 MB/s (373–453) | N/A | N/A | 461.3 MB/s (454–475) | N/A | N/A | 3.16 / N/A ms |
| `naive` | 1282.4 MB/s (1039–1397) | N/A | N/A | 1329.9 MB/s (1290–1420) | N/A | N/A | 2.96 / N/A ms |
| `http` | 3845.6 MB/s (3578–4055) | N/A | N/A | 3529.4 MB/s (3151–4538) | N/A | N/A | 3.01 / N/A ms |
| `socks` | 4051.1 MB/s (3912–4096) | N/A | N/A | 4737.1 MB/s (4728–4800) | N/A | N/A | 4.85 / N/A ms |
| `shadowtls` | 1885.4 MB/s (1713–2077) | N/A | N/A | 2309.4 MB/s (2076–2641) | N/A | N/A | 3.65 / N/A ms |
| `shadowtls-ss2022` | 2077.1 MB/s (1832–2202) | N/A | N/A | 2756.3 MB/s (2619–2800) | N/A | N/A | 3.35 / N/A ms |
| `shadowtls-snell-v6` | 1516.6 MB/s (1485–1704) | N/A | N/A | 2251.4 MB/s (2028–2393) | N/A | N/A | 3.46 / N/A ms |
| `shadowtls-vless-plain` | 4002.4 MB/s (3442–4257) | N/A | N/A | 3672.7 MB/s (2942–4859) | N/A | N/A | 3.50 / N/A ms |
| `shadowtls-vmess` | 1183.7 MB/s (1140–1428) | N/A | N/A | 1963.8 MB/s (1883–2063) | N/A | N/A | 3.58 / N/A ms |
| `shadowtls-trojan` | 1813.4 MB/s (1720–1847) | N/A | N/A | 2627.1 MB/s (2509–2666) | N/A | N/A | 7.15 / N/A ms |
| `trusttunnel-h2` | 1071.5 MB/s (1037–1099) | N/A | N/A | 1703.9 MB/s (1635–1749) | N/A | N/A | 3.32 / N/A ms |
| `trusttunnel-h3` | 444.5 MB/s (413–455) | N/A | N/A | 817.3 MB/s (758–832) | N/A | N/A | 4.04 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1922.5 MB/s (1909–2119) | 658.6 MB/s (618–741) | +191.9% | 2549.0 MB/s (2266–2573) | 1442.8 MB/s (1385–1456) | +76.7% | 3.50 / 5.36 ms |
| `ss-chacha20` | 1165.1 MB/s (959–1237) | 595.1 MB/s (578–671) | +95.8% | 1456.3 MB/s (1379–1599) | 1100.5 MB/s (1036–1178) | +32.3% | 2.93 / 3.38 ms |
| `ss-2022` | 2075.1 MB/s (1831–2190) | 1150.2 MB/s (1093–1329) | +80.4% | 2537.7 MB/s (2359–2717) | 1807.0 MB/s (1677–2020) | +40.4% | 4.12 / 3.08 ms |
| `ss-2022-multi` | 2127.3 MB/s (1792–2253) | 1179.6 MB/s (1116–1235) | +80.3% | 2585.9 MB/s (2497–2825) | 1966.9 MB/s (1783–2092) | +31.5% | 3.45 / 3.65 ms |
| `vless-plain` | 3959.7 MB/s (3373–4318) | 4024.4 MB/s (3867–4193) | -1.6% | 4902.2 MB/s (4626–4987) | 4731.3 MB/s (4421–4994) | +3.6% | 3.88 / 3.73 ms |
| `vless-tls-vision` | 1732.4 MB/s (1634–2029) | 741.4 MB/s (731–780) | +133.7% | 2279.8 MB/s (2109–2353) | 1386.6 MB/s (1271–1408) | +64.4% | 6.29 / 7.60 ms |
| `vless-reality-vision` | 1055.2 MB/s (971–1205) | N/A | N/A | 2047.8 MB/s (1925–2158) | N/A | N/A | 5.72 / N/A ms |
| `trojan-tls` | 1971.0 MB/s (1942–2001) | 738.8 MB/s (729–770) | +166.8% | 2476.7 MB/s (2342–2601) | 1386.0 MB/s (1279–1421) | +78.7% | 7.65 / 10.85 ms |
| `hysteria2` | 518.9 MB/s (477–533) | 388.0 MB/s (384–397) | +33.7% | 524.0 MB/s (517–540) | 350.2 MB/s (344–367) | +49.6% | 3.10 / 3.80 ms |
| `snell-v6` | 1535.0 MB/s (1513–1558) | 640.3 MB/s (596–670) | +139.7% | 2244.3 MB/s (2225–2380) | 1215.7 MB/s (1136–1247) | +84.6% | 4.77 / 5.05 ms |
| `vmess` | 1225.2 MB/s (1188–1332) | 665.0 MB/s (631–692) | +84.2% | 1834.6 MB/s (1811–1942) | 1206.1 MB/s (1144–1339) | +52.1% | 3.17 / 5.62 ms |
| `anytls` | 1303.5 MB/s (958–1897) | 1203.6 MB/s (1159–1255) | +8.3% | 2056.3 MB/s (1708–2127) | 1634.5 MB/s (1492–1749) | +25.8% | 2.93 / 7.37 ms |
| `tuic` | 418.3 MB/s (373–453) | 306.8 MB/s (301–325) | +36.3% | 461.3 MB/s (454–475) | 320.0 MB/s (304–332) | +44.2% | 3.16 / 3.58 ms |
| `naive` | 1282.4 MB/s (1039–1397) | N/A | N/A | 1329.9 MB/s (1290–1420) | N/A | N/A | 2.96 / N/A ms |
| `http` | 3845.6 MB/s (3578–4055) | 3867.2 MB/s (3738–4003) | -0.6% | 3529.4 MB/s (3151–4538) | 4564.7 MB/s (2907–4785) | -22.7% | 3.01 / 4.49 ms |
| `socks` | 4051.1 MB/s (3912–4096) | 4025.1 MB/s (3880–4224) | +0.6% | 4737.1 MB/s (4728–4800) | 2206.5 MB/s (1410–2440) | +114.7% | 4.85 / 4.17 ms |
| `shadowtls` | 1885.4 MB/s (1713–2077) | 461.0 MB/s (445–477) | +309.0% | 2309.4 MB/s (2076–2641) | 753.3 MB/s (738–765) | +206.6% | 3.65 / 35.22 ms |
| `shadowtls-ss2022` | 2077.1 MB/s (1832–2202) | 583.4 MB/s (505–622) | +256.0% | 2756.3 MB/s (2619–2800) | 860.2 MB/s (816–874) | +220.4% | 3.35 / 39.81 ms |
| `shadowtls-snell-v6` | 1516.6 MB/s (1485–1704) | 443.2 MB/s (424–456) | +242.2% | 2251.4 MB/s (2028–2393) | 695.9 MB/s (585–722) | +223.5% | 3.46 / 40.50 ms |
| `shadowtls-vless-plain` | 4002.4 MB/s (3442–4257) | 530.1 MB/s (481–552) | +655.0% | 3672.7 MB/s (2942–4859) | 828.5 MB/s (775–830) | +343.3% | 3.50 / 39.97 ms |
| `shadowtls-vmess` | 1183.7 MB/s (1140–1428) | 464.3 MB/s (443–486) | +155.0% | 1963.8 MB/s (1883–2063) | 717.1 MB/s (699–726) | +173.8% | 3.58 / 33.62 ms |
| `shadowtls-trojan` | 1813.4 MB/s (1720–1847) | 459.3 MB/s (377–470) | +294.9% | 2627.1 MB/s (2509–2666) | 760.0 MB/s (750–781) | +245.7% | 7.15 / 38.42 ms |
| `trusttunnel-h2` | 1071.5 MB/s (1037–1099) | N/A | N/A | 1703.9 MB/s (1635–1749) | N/A | N/A | 3.32 / N/A ms |
| `trusttunnel-h3` | 444.5 MB/s (413–455) | N/A | N/A | 817.3 MB/s (758–832) | N/A | N/A | 4.04 / N/A ms |
