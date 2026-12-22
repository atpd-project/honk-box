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
| `ss-aes256` | **2526.8 MB/s (2258–2615)** | 1296.4 MB/s (1220–1404) | +94.9% | **3034.5 MB/s (2839–3212)** | 1783.3 MB/s (1743–1796) | +70.2% | 2.35 / 3.45 ms |
| `ss-chacha20` | **1278.4 MB/s (1118–1370)** | 953.4 MB/s (885–984) | +34.1% | **1550.0 MB/s (1394–1569)** | 1296.4 MB/s (1278–1338) | +19.6% | 2.34 / 3.87 ms |
| `ss-2022` | **1711.9 MB/s (1633–2196)** | 1711.7 MB/s (1544–1935) | +0.0% | **2737.0 MB/s (2471–2844)** | 2471.1 MB/s (2443–2490) | +10.8% | 2.46 / 3.23 ms |
| `ss-2022-multi` | **1867.4 MB/s (1835–1958)** | 1828.5 MB/s (1561–1981) | +2.1% | **2749.3 MB/s (2484–2942)** | 2419.7 MB/s (2347–2442) | +13.6% | 2.11 / 3.48 ms |
| `vless-plain` | **5255.0 MB/s (4220–5757)** | 3643.8 MB/s (3190–3779) | +44.2% | **6411.8 MB/s (5931–6581)** | 4207.6 MB/s (3924–4691) | +52.4% | 2.15 / 3.23 ms |
| `vless-tls-vision` | **2321.7 MB/s (2240–2540)** | 1255.5 MB/s (1147–1403) | +84.9% | **2798.5 MB/s (2674–2923)** | 1888.1 MB/s (1772–2022) | +48.2% | 3.62 / 10.97 ms |
| `vless-reality-vision` | **2317.9 MB/s (2003–2438)** | 1202.1 MB/s (1101–1356) | +92.8% | **2947.3 MB/s (2605–2991)** | 1694.8 MB/s (1646–1767) | +73.9% | 3.99 / 25.94 ms |
| `trojan-tls` | **2398.9 MB/s (2170–2697)** | 1400.1 MB/s (1203–1556) | +71.3% | **3181.0 MB/s (3013–3235)** | 1936.2 MB/s (1871–2000) | +64.3% | 7.89 / 13.03 ms |
| `hysteria2` | **855.4 MB/s (667–942)** | 534.8 MB/s (510–565) | +59.9% | **894.9 MB/s (876–916)** | 470.6 MB/s (457–508) | +90.2% | 2.66 / 3.44 ms |
| `snell-v6` | **2278.2 MB/s (1948–2335)** | 1025.8 MB/s (950–1105) | +122.1% | **2845.3 MB/s (2600–2865)** | 1544.6 MB/s (1506–1562) | +84.2% | 2.56 / 4.27 ms |
| `vmess` | **1926.8 MB/s (1696–2178)** | 1153.2 MB/s (1069–1350) | +67.1% | **2568.9 MB/s (2327–2647)** | 1847.6 MB/s (1779–1895) | +39.0% | 2.38 / 3.45 ms |
| `anytls` | **1980.8 MB/s (1129–2432)** | 1228.0 MB/s (1182–1299) | +61.3% | **2220.9 MB/s (1783–2301)** | 2018.3 MB/s (1981–2158) | +10.0% | 2.38 / 4.57 ms |
| `tuic` | **684.2 MB/s (629–729)** | 553.8 MB/s (520–570) | +23.5% | **698.0 MB/s (683–718)** | 498.6 MB/s (484–514) | +40.0% | 2.58 / 2.67 ms |
| `naive` | **1686.4 MB/s (1380–1774)** | 882.6 MB/s (864–889) | +91.1% | **1703.6 MB/s (1625–1858)** | 1011.1 MB/s (915–1076) | +68.5% | 2.56 / 5.56 ms |
| `http` | **4686.0 MB/s (4419–5172)** | 4588.5 MB/s (4192–4623) | +2.1% | **5970.2 MB/s (5244–6352)** | 5677.5 MB/s (5204–6246) | +5.2% | 2.44 / 4.18 ms |
| `socks` | **5318.6 MB/s (4422–5693)** | 4499.7 MB/s (4300–4821) | +18.2% | **6092.7 MB/s (5661–6407)** | 5549.5 MB/s (5275–6310) | +9.8% | 2.40 / 2.79 ms |
| `shadowtls` | **893.4 MB/s (834–910)** | 527.4 MB/s (493–599) | +69.4% | **1154.1 MB/s (1142–1160)** | 830.1 MB/s (802–852) | +39.0% | 18.06 / 23.79 ms |
| `shadowtls-ss2022` | **764.9 MB/s (708–772)** | 722.3 MB/s (583–732) | +5.9% | **1018.9 MB/s (1006–1024)** | 999.2 MB/s (925–1004) | +2.0% | 18.13 / 24.50 ms |
| `shadowtls-snell-v6` | **867.8 MB/s (839–909)** | 602.4 MB/s (558–638) | +44.1% | **1088.3 MB/s (1080–1094)** | 858.1 MB/s (797–894) | +26.8% | 18.90 / 21.12 ms |
| `shadowtls-vless-plain` | **863.8 MB/s (771–962)** | 837.7 MB/s (812–899) | +3.1% | **1223.0 MB/s (1168–1269)** | 1141.6 MB/s (1104–1219) | +7.1% | 17.93 / 15.41 ms |
| `shadowtls-vmess` | **801.9 MB/s (766–867)** | 511.7 MB/s (493–573) | +56.7% | **1080.4 MB/s (1046–1118)** | 844.5 MB/s (795–886) | +27.9% | 17.94 / 22.58 ms |
| `shadowtls-trojan` | **818.6 MB/s (812–895)** | 689.9 MB/s (619–723) | +18.7% | **1130.4 MB/s (1083–1150)** | 871.8 MB/s (855–914) | +29.7% | 21.74 / 32.86 ms |
| `trusttunnel-h2` | **1612.8 MB/s (1503–1659)** | - | - | **2353.0 MB/s (1841–2478)** | - | - | 2.27 / - ms |
| `trusttunnel-h3` | **741.8 MB/s (654–757)** | - | - | **1131.5 MB/s (1115–1173)** | - | - | 2.71 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2526.8 MB/s (2258–2615) | 1425.3 MB/s (1266–1617) | +77.3% | 3034.5 MB/s (2839–3212) | 2559.5 MB/s (2360–2599) | +18.6% |
| `ss-chacha20` | 1278.4 MB/s (1118–1370) | 929.8 MB/s (910–1019) | +37.5% | 1550.0 MB/s (1394–1569) | 1429.6 MB/s (1371–1554) | +8.4% |
| `ss-2022` | 1711.9 MB/s (1633–2196) | 1915.4 MB/s (1773–2090) | -10.6% | 2737.0 MB/s (2471–2844) | 2704.8 MB/s (2497–2818) | +1.2% |
| `ss-2022-multi` | 1867.4 MB/s (1835–1958) | N/A | N/A | 2749.3 MB/s (2484–2942) | N/A | N/A |
| `vless-plain` | 5255.0 MB/s (4220–5757) | 3812.0 MB/s (3619–3854) | +37.9% | 6411.8 MB/s (5931–6581) | 5435.6 MB/s (5121–5615) | +18.0% |
| `vless-tls-vision` | 2321.7 MB/s (2240–2540) | 1810.2 MB/s (1675–2119) | +28.3% | 2798.5 MB/s (2674–2923) | 2617.3 MB/s (2457–2708) | +6.9% |
| `vless-reality-vision` | 2317.9 MB/s (2003–2438) | 1389.4 MB/s (1333–1461) | +66.8% | 2947.3 MB/s (2605–2991) | 2176.1 MB/s (2123–2275) | +35.4% |
| `trojan-tls` | 2398.9 MB/s (2170–2697) | 1953.3 MB/s (1682–2186) | +22.8% | 3181.0 MB/s (3013–3235) | 2782.5 MB/s (2600–2890) | +14.3% |
| `hysteria2` | 855.4 MB/s (667–942) | 617.7 MB/s (591–620) | +38.5% | 894.9 MB/s (876–916) | 677.9 MB/s (656–691) | +32.0% |
| `snell-v6` | 2278.2 MB/s (1948–2335) | 1277.8 MB/s (1203–1343) | +78.3% | 2845.3 MB/s (2600–2865) | 2181.0 MB/s (2075–2326) | +30.5% |
| `vmess` | 1926.8 MB/s (1696–2178) | N/A | N/A | 2568.9 MB/s (2327–2647) | N/A | N/A |
| `anytls` | 1980.8 MB/s (1129–2432) | N/A | N/A | 2220.9 MB/s (1783–2301) | N/A | N/A |
| `tuic` | 684.2 MB/s (629–729) | N/A | N/A | 698.0 MB/s (683–718) | N/A | N/A |
| `naive` | 1686.4 MB/s (1380–1774) | N/A | N/A | 1703.6 MB/s (1625–1858) | N/A | N/A |
| `http` | 4686.0 MB/s (4419–5172) | N/A | N/A | 5970.2 MB/s (5244–6352) | N/A | N/A |
| `socks` | 5318.6 MB/s (4422–5693) | N/A | N/A | 6092.7 MB/s (5661–6407) | N/A | N/A |
| `shadowtls` | 893.4 MB/s (834–910) | N/A | N/A | 1154.1 MB/s (1142–1160) | N/A | N/A |
| `shadowtls-ss2022` | 764.9 MB/s (708–772) | N/A | N/A | 1018.9 MB/s (1006–1024) | N/A | N/A |
| `shadowtls-snell-v6` | 867.8 MB/s (839–909) | N/A | N/A | 1088.3 MB/s (1080–1094) | N/A | N/A |
| `shadowtls-vless-plain` | 863.8 MB/s (771–962) | N/A | N/A | 1223.0 MB/s (1168–1269) | N/A | N/A |
| `shadowtls-vmess` | 801.9 MB/s (766–867) | N/A | N/A | 1080.4 MB/s (1046–1118) | N/A | N/A |
| `shadowtls-trojan` | 818.6 MB/s (812–895) | N/A | N/A | 1130.4 MB/s (1083–1150) | N/A | N/A |
| `trusttunnel-h2` | 1612.8 MB/s (1503–1659) | N/A | N/A | 2353.0 MB/s (1841–2478) | N/A | N/A |
| `trusttunnel-h3` | 741.8 MB/s (654–757) | N/A | N/A | 1131.5 MB/s (1115–1173) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1612.8 MB/s (1503–1659) | 810.4 MB/s (750–876) | +99.0% | 2353.0 MB/s (1841–2478) | 979.4 MB/s (917–1036) | +140.3% | 2.27 / 2.51 ms | 0.500 / 1.969 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2526.8 MB/s (2258–2615) | 1812.6 MB/s (1604–2476) | +39.4% | 3034.5 MB/s (2839–3212) | 2784.6 MB/s (2534–2853) | +9.0% | 2.35 / 3.03 ms |
| `ss-chacha20` | 1278.4 MB/s (1118–1370) | 1249.2 MB/s (1132–1252) | +2.3% | 1550.0 MB/s (1394–1569) | 1484.0 MB/s (1325–1523) | +4.4% | 2.34 / 2.42 ms |
| `ss-2022` | 1711.9 MB/s (1633–2196) | 2086.5 MB/s (1839–2170) | -18.0% | 2737.0 MB/s (2471–2844) | 3108.4 MB/s (2965–3252) | -11.9% | 2.46 / 2.31 ms |
| `ss-2022-multi` | 1867.4 MB/s (1835–1958) | 2136.4 MB/s (2039–2361) | -12.6% | 2749.3 MB/s (2484–2942) | 3099.6 MB/s (2722–3155) | -11.3% | 2.11 / 2.64 ms |
| `vless-plain` | 5255.0 MB/s (4220–5757) | 3103.0 MB/s (2616–3238) | +69.4% | 6411.8 MB/s (5931–6581) | 4133.9 MB/s (3662–4356) | +55.1% | 2.15 / 2.29 ms |
| `vless-tls-vision` | 2321.7 MB/s (2240–2540) | 1793.9 MB/s (1625–2077) | +29.4% | 2798.5 MB/s (2674–2923) | 2593.0 MB/s (2497–2682) | +7.9% | 3.62 / 5.48 ms |
| `vless-reality-vision` | 2317.9 MB/s (2003–2438) | N/A | N/A | 2947.3 MB/s (2605–2991) | N/A | N/A | 3.99 / N/A ms |
| `trojan-tls` | 2398.9 MB/s (2170–2697) | 2273.3 MB/s (2016–2340) | +5.5% | 3181.0 MB/s (3013–3235) | 2667.4 MB/s (2605–2882) | +19.3% | 7.89 / 3.94 ms |
| `hysteria2` | 855.4 MB/s (667–942) | 772.4 MB/s (720–833) | +10.7% | 894.9 MB/s (876–916) | 800.4 MB/s (782–807) | +11.8% | 2.66 / 2.55 ms |
| `snell-v6` | 2278.2 MB/s (1948–2335) | 2023.2 MB/s (1492–2130) | +12.6% | 2845.3 MB/s (2600–2865) | 2253.8 MB/s (2161–2379) | +26.2% | 2.56 / 2.94 ms |
| `vmess` | 1926.8 MB/s (1696–2178) | N/A | N/A | 2568.9 MB/s (2327–2647) | N/A | N/A | 2.38 / N/A ms |
| `anytls` | 1980.8 MB/s (1129–2432) | N/A | N/A | 2220.9 MB/s (1783–2301) | N/A | N/A | 2.38 / N/A ms |
| `tuic` | 684.2 MB/s (629–729) | N/A | N/A | 698.0 MB/s (683–718) | N/A | N/A | 2.58 / N/A ms |
| `naive` | 1686.4 MB/s (1380–1774) | N/A | N/A | 1703.6 MB/s (1625–1858) | N/A | N/A | 2.56 / N/A ms |
| `http` | 4686.0 MB/s (4419–5172) | N/A | N/A | 5970.2 MB/s (5244–6352) | N/A | N/A | 2.44 / N/A ms |
| `socks` | 5318.6 MB/s (4422–5693) | N/A | N/A | 6092.7 MB/s (5661–6407) | N/A | N/A | 2.40 / N/A ms |
| `shadowtls` | 893.4 MB/s (834–910) | N/A | N/A | 1154.1 MB/s (1142–1160) | N/A | N/A | 18.06 / N/A ms |
| `shadowtls-ss2022` | 764.9 MB/s (708–772) | N/A | N/A | 1018.9 MB/s (1006–1024) | N/A | N/A | 18.13 / N/A ms |
| `shadowtls-snell-v6` | 867.8 MB/s (839–909) | N/A | N/A | 1088.3 MB/s (1080–1094) | N/A | N/A | 18.90 / N/A ms |
| `shadowtls-vless-plain` | 863.8 MB/s (771–962) | N/A | N/A | 1223.0 MB/s (1168–1269) | N/A | N/A | 17.93 / N/A ms |
| `shadowtls-vmess` | 801.9 MB/s (766–867) | N/A | N/A | 1080.4 MB/s (1046–1118) | N/A | N/A | 17.94 / N/A ms |
| `shadowtls-trojan` | 818.6 MB/s (812–895) | N/A | N/A | 1130.4 MB/s (1083–1150) | N/A | N/A | 21.74 / N/A ms |
| `trusttunnel-h2` | 1612.8 MB/s (1503–1659) | N/A | N/A | 2353.0 MB/s (1841–2478) | N/A | N/A | 2.27 / N/A ms |
| `trusttunnel-h3` | 741.8 MB/s (654–757) | N/A | N/A | 1131.5 MB/s (1115–1173) | N/A | N/A | 2.71 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2526.8 MB/s (2258–2615) | 1278.1 MB/s (1241–1372) | +97.7% | 3034.5 MB/s (2839–3212) | 2155.6 MB/s (2038–2258) | +40.8% | 2.35 / 2.72 ms |
| `ss-chacha20` | 1278.4 MB/s (1118–1370) | 1021.1 MB/s (983–1060) | +25.2% | 1550.0 MB/s (1394–1569) | 1359.3 MB/s (1224–1433) | +14.0% | 2.34 / 2.59 ms |
| `ss-2022` | 1711.9 MB/s (1633–2196) | 1846.6 MB/s (1635–2303) | -7.3% | 2737.0 MB/s (2471–2844) | 2658.3 MB/s (2502–2889) | +3.0% | 2.46 / 2.59 ms |
| `ss-2022-multi` | 1867.4 MB/s (1835–1958) | 1765.1 MB/s (1571–2094) | +5.8% | 2749.3 MB/s (2484–2942) | 2649.8 MB/s (2491–2806) | +3.8% | 2.11 / 2.80 ms |
| `vless-plain` | 5255.0 MB/s (4220–5757) | 4693.1 MB/s (3759–5195) | +12.0% | 6411.8 MB/s (5931–6581) | 5621.2 MB/s (5519–5763) | +14.1% | 2.15 / 2.79 ms |
| `vless-tls-vision` | 2321.7 MB/s (2240–2540) | 1329.3 MB/s (1279–1470) | +74.7% | 2798.5 MB/s (2674–2923) | 2091.6 MB/s (2058–2219) | +33.8% | 3.62 / 5.61 ms |
| `vless-reality-vision` | 2317.9 MB/s (2003–2438) | 1313.3 MB/s (1220–1325) | +76.5% | 2947.3 MB/s (2605–2991) | 1941.5 MB/s (1909–2078) | +51.8% | 3.99 / 5.38 ms |
| `trojan-tls` | 2398.9 MB/s (2170–2697) | 1375.5 MB/s (1289–1436) | +74.4% | 3181.0 MB/s (3013–3235) | 2058.2 MB/s (2007–2282) | +54.6% | 7.89 / 6.53 ms |
| `hysteria2` | 855.4 MB/s (667–942) | 576.4 MB/s (554–618) | +48.4% | 894.9 MB/s (876–916) | 497.5 MB/s (287–523) | +79.9% | 2.66 / 3.61 ms |
| `snell-v6` | 2278.2 MB/s (1948–2335) | 1149.7 MB/s (1130–1331) | +98.2% | 2845.3 MB/s (2600–2865) | 1900.8 MB/s (1815–1972) | +49.7% | 2.56 / 3.41 ms |
| `vmess` | 1926.8 MB/s (1696–2178) | 1159.0 MB/s (1103–1274) | +66.2% | 2568.9 MB/s (2327–2647) | 1999.3 MB/s (1812–2054) | +28.5% | 2.38 / 3.59 ms |
| `anytls` | 1980.8 MB/s (1129–2432) | 1625.6 MB/s (1466–1652) | +21.9% | 2220.9 MB/s (1783–2301) | 2106.5 MB/s (1975–2209) | +5.4% | 2.38 / 5.66 ms |
| `tuic` | 684.2 MB/s (629–729) | 488.1 MB/s (475–500) | +40.2% | 698.0 MB/s (683–718) | 481.9 MB/s (474–495) | +44.8% | 2.58 / 2.77 ms |
| `naive` | 1686.4 MB/s (1380–1774) | 1068.6 MB/s (831–1253) | +57.8% | 1703.6 MB/s (1625–1858) | 1046.3 MB/s (956–1092) | +62.8% | 2.56 / 3.61 ms |
| `http` | 4686.0 MB/s (4419–5172) | 4773.4 MB/s (4140–5467) | -1.8% | 5970.2 MB/s (5244–6352) | 6053.9 MB/s (5812–6345) | -1.4% | 2.44 / 2.99 ms |
| `socks` | 5318.6 MB/s (4422–5693) | 4924.0 MB/s (4181–5014) | +8.0% | 6092.7 MB/s (5661–6407) | 5128.7 MB/s (4742–5500) | +18.8% | 2.40 / 2.65 ms |
| `shadowtls` | 893.4 MB/s (834–910) | 728.9 MB/s (639–757) | +22.6% | 1154.1 MB/s (1142–1160) | 951.8 MB/s (945–1016) | +21.3% | 18.06 / 17.36 ms |
| `shadowtls-ss2022` | 764.9 MB/s (708–772) | 767.7 MB/s (744–843) | -0.4% | 1018.9 MB/s (1006–1024) | 1055.9 MB/s (1004–1100) | -3.5% | 18.13 / 19.46 ms |
| `shadowtls-snell-v6` | 867.8 MB/s (839–909) | 642.9 MB/s (625–655) | +35.0% | 1088.3 MB/s (1080–1094) | 903.2 MB/s (895–927) | +20.5% | 18.90 / 19.05 ms |
| `shadowtls-vless-plain` | 863.8 MB/s (771–962) | 838.2 MB/s (794–863) | +3.1% | 1223.0 MB/s (1168–1269) | 1094.1 MB/s (1064–1118) | +11.8% | 17.93 / 18.07 ms |
| `shadowtls-vmess` | 801.9 MB/s (766–867) | 652.8 MB/s (614–711) | +22.8% | 1080.4 MB/s (1046–1118) | 959.0 MB/s (890–970) | +12.7% | 17.94 / 21.18 ms |
| `shadowtls-trojan` | 818.6 MB/s (812–895) | 665.6 MB/s (636–678) | +23.0% | 1130.4 MB/s (1083–1150) | 946.0 MB/s (915–953) | +19.5% | 21.74 / 25.02 ms |
| `trusttunnel-h2` | 1612.8 MB/s (1503–1659) | N/A | N/A | 2353.0 MB/s (1841–2478) | N/A | N/A | 2.27 / N/A ms |
| `trusttunnel-h3` | 741.8 MB/s (654–757) | N/A | N/A | 1131.5 MB/s (1115–1173) | N/A | N/A | 2.71 / N/A ms |
