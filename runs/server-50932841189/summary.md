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
| `ss-aes256` | **1993.0 MB/s (1818–2232)** | 624.0 MB/s (578–634) | +219.4% | **2631.4 MB/s (2522–2833)** | 1032.3 MB/s (970–1160) | +154.9% | 3.35 / 4.05 ms |
| `ss-chacha20` | **1278.9 MB/s (1032–1293)** | 532.9 MB/s (514–573) | +140.0% | **1479.7 MB/s (1229–1606)** | 922.8 MB/s (857–979) | +60.3% | 3.53 / 4.58 ms |
| `ss-2022` | **2195.3 MB/s (1855–2369)** | 1281.0 MB/s (1097–1291) | +71.4% | **2709.3 MB/s (2660–2872)** | 1672.9 MB/s (1614–1868) | +62.0% | 2.82 / 4.29 ms |
| `ss-2022-multi` | **2180.6 MB/s (1871–2341)** | 1273.2 MB/s (1017–1341) | +71.3% | **2781.9 MB/s (2624–2803)** | 1636.6 MB/s (1587–1818) | +70.0% | 3.61 / 3.71 ms |
| `vless-plain` | **4398.1 MB/s (4120–4561)** | 2757.3 MB/s (2625–2874) | +59.5% | **4945.2 MB/s (4855–5393)** | 3429.9 MB/s (3227–3583) | +44.2% | 3.95 / 4.65 ms |
| `vless-tls-vision` | **1820.0 MB/s (1646–1898)** | 690.7 MB/s (680–735) | +163.5% | **2524.5 MB/s (2446–2571)** | 1173.4 MB/s (1130–1187) | +115.2% | 9.04 / 14.39 ms |
| `vless-reality-vision` | **1797.8 MB/s (1724–1902)** | 694.8 MB/s (665–721) | +158.7% | **2418.5 MB/s (2333–2476)** | 1080.8 MB/s (1058–1145) | +123.8% | 9.33 / 31.82 ms |
| `trojan-tls` | **2097.2 MB/s (2007–2166)** | 783.1 MB/s (743–886) | +167.8% | **2759.7 MB/s (2700–2855)** | 1278.1 MB/s (1212–1294) | +115.9% | 5.62 / 13.07 ms |
| `hysteria2` | **575.2 MB/s (481–595)** | 418.0 MB/s (403–442) | +37.6% | **539.5 MB/s (522–556)** | 385.8 MB/s (373–404) | +39.8% | 2.64 / 4.02 ms |
| `snell-v6` | **1720.4 MB/s (1556–1807)** | 495.4 MB/s (469–533) | +247.3% | **2424.3 MB/s (2163–2502)** | 939.9 MB/s (907–967) | +157.9% | 3.73 / 5.95 ms |
| `vmess` | **1250.5 MB/s (1183–1489)** | 604.5 MB/s (584–622) | +106.9% | **2026.7 MB/s (2004–2132)** | 1118.3 MB/s (1076–1188) | +81.2% | 3.22 / 5.43 ms |
| `anytls` | **1280.9 MB/s (1029–1577)** | 878.1 MB/s (801–984) | +45.9% | **2172.8 MB/s (1713–2234)** | 1321.5 MB/s (1108–1390) | +64.4% | 3.21 / 9.21 ms |
| `tuic` | **433.8 MB/s (395–445)** | 411.8 MB/s (398–443) | +5.3% | **482.5 MB/s (463–487)** | 406.1 MB/s (397–409) | +18.8% | 3.55 / 3.88 ms |
| `naive` | **1334.5 MB/s (1073–1355)** | 454.3 MB/s (429–458) | +193.8% | **1418.8 MB/s (1298–1456)** | 568.4 MB/s (540–570) | +149.6% | 3.37 / 5.63 ms |
| `http` | **4297.3 MB/s (4057–4532)** | 4258.4 MB/s (4184–4316) | +0.9% | **5225.1 MB/s (4861–5353)** | 4260.0 MB/s (4073–4766) | +22.7% | 3.61 / 3.88 ms |
| `socks` | **4306.7 MB/s (4180–4522)** | 4246.6 MB/s (4046–4362) | +1.4% | **5181.5 MB/s (4969–5234)** | 4515.6 MB/s (4271–4600) | +14.7% | 3.33 / 3.67 ms |
| `shadowtls` | **2186.1 MB/s (1926–2208)** | 334.8 MB/s (325–349) | +553.0% | **2565.6 MB/s (2484–2782)** | 577.7 MB/s (557–594) | +344.1% | 3.40 / 17.57 ms |
| `shadowtls-ss2022` | **2201.7 MB/s (2169–2258)** | 476.3 MB/s (456–512) | +362.3% | **2846.7 MB/s (2703–2931)** | 782.9 MB/s (737–822) | +263.6% | 3.47 / 25.03 ms |
| `shadowtls-snell-v6` | **1728.7 MB/s (1550–1757)** | 377.7 MB/s (360–381) | +357.7% | **2324.1 MB/s (2277–2376)** | 664.2 MB/s (626–678) | +249.9% | 4.53 / 26.88 ms |
| `shadowtls-vless-plain` | **4432.6 MB/s (4206–4542)** | 574.2 MB/s (557–577) | +672.0% | **5259.4 MB/s (4962–5388)** | 989.2 MB/s (942–1018) | +431.7% | 3.01 / 25.04 ms |
| `shadowtls-vmess` | **1513.7 MB/s (1120–1642)** | 351.9 MB/s (347–371) | +330.2% | **2054.9 MB/s (1895–2077)** | 614.6 MB/s (595–638) | +234.3% | 3.75 / 21.94 ms |
| `shadowtls-trojan` | **1902.6 MB/s (1808–2254)** | 415.1 MB/s (409–463) | +358.4% | **2698.8 MB/s (2653–2848)** | 700.0 MB/s (662–775) | +285.5% | 9.61 / 34.66 ms |
| `trusttunnel-h2` | **1108.2 MB/s (1048–1129)** | - | - | **1862.5 MB/s (1711–1901)** | - | - | 3.27 / - ms |
| `trusttunnel-h3` | **475.4 MB/s (449–495)** | - | - | **858.4 MB/s (826–887)** | - | - | 3.39 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1993.0 MB/s (1818–2232) | 1065.5 MB/s (1054–1068) | +87.0% | 2631.4 MB/s (2522–2833) | 2010.8 MB/s (1810–2076) | +30.9% |
| `ss-chacha20` | 1278.9 MB/s (1032–1293) | 784.8 MB/s (680–789) | +63.0% | 1479.7 MB/s (1229–1606) | 1336.8 MB/s (1192–1460) | +10.7% |
| `ss-2022` | 2195.3 MB/s (1855–2369) | 1273.8 MB/s (1244–1391) | +72.3% | 2709.3 MB/s (2660–2872) | 2313.4 MB/s (2262–2448) | +17.1% |
| `ss-2022-multi` | 2180.6 MB/s (1871–2341) | N/A | N/A | 2781.9 MB/s (2624–2803) | N/A | N/A |
| `vless-plain` | 4398.1 MB/s (4120–4561) | 2974.4 MB/s (2891–3206) | +47.9% | 4945.2 MB/s (4855–5393) | 4363.7 MB/s (4212–4446) | +13.3% |
| `vless-tls-vision` | 1820.0 MB/s (1646–1898) | 1466.0 MB/s (1276–1571) | +24.2% | 2524.5 MB/s (2446–2571) | 2125.4 MB/s (1999–2196) | +18.8% |
| `vless-reality-vision` | 1797.8 MB/s (1724–1902) | 1223.6 MB/s (1175–1258) | +46.9% | 2418.5 MB/s (2333–2476) | 1923.0 MB/s (1842–1929) | +25.8% |
| `trojan-tls` | 2097.2 MB/s (2007–2166) | 1314.5 MB/s (1276–1489) | +59.5% | 2759.7 MB/s (2700–2855) | 2396.6 MB/s (2239–2494) | +15.2% |
| `hysteria2` | 575.2 MB/s (481–595) | 437.0 MB/s (408–444) | +31.6% | 539.5 MB/s (522–556) | 497.3 MB/s (485–511) | +8.5% |
| `snell-v6` | 1720.4 MB/s (1556–1807) | 1234.3 MB/s (1132–1291) | +39.4% | 2424.3 MB/s (2163–2502) | 1993.0 MB/s (1975–2083) | +21.6% |
| `vmess` | 1250.5 MB/s (1183–1489) | N/A | N/A | 2026.7 MB/s (2004–2132) | N/A | N/A |
| `anytls` | 1280.9 MB/s (1029–1577) | N/A | N/A | 2172.8 MB/s (1713–2234) | N/A | N/A |
| `tuic` | 433.8 MB/s (395–445) | N/A | N/A | 482.5 MB/s (463–487) | N/A | N/A |
| `naive` | 1334.5 MB/s (1073–1355) | N/A | N/A | 1418.8 MB/s (1298–1456) | N/A | N/A |
| `http` | 4297.3 MB/s (4057–4532) | N/A | N/A | 5225.1 MB/s (4861–5353) | N/A | N/A |
| `socks` | 4306.7 MB/s (4180–4522) | N/A | N/A | 5181.5 MB/s (4969–5234) | N/A | N/A |
| `shadowtls` | 2186.1 MB/s (1926–2208) | N/A | N/A | 2565.6 MB/s (2484–2782) | N/A | N/A |
| `shadowtls-ss2022` | 2201.7 MB/s (2169–2258) | N/A | N/A | 2846.7 MB/s (2703–2931) | N/A | N/A |
| `shadowtls-snell-v6` | 1728.7 MB/s (1550–1757) | N/A | N/A | 2324.1 MB/s (2277–2376) | N/A | N/A |
| `shadowtls-vless-plain` | 4432.6 MB/s (4206–4542) | N/A | N/A | 5259.4 MB/s (4962–5388) | N/A | N/A |
| `shadowtls-vmess` | 1513.7 MB/s (1120–1642) | N/A | N/A | 2054.9 MB/s (1895–2077) | N/A | N/A |
| `shadowtls-trojan` | 1902.6 MB/s (1808–2254) | N/A | N/A | 2698.8 MB/s (2653–2848) | N/A | N/A |
| `trusttunnel-h2` | 1108.2 MB/s (1048–1129) | N/A | N/A | 1862.5 MB/s (1711–1901) | N/A | N/A |
| `trusttunnel-h3` | 475.4 MB/s (449–495) | N/A | N/A | 858.4 MB/s (826–887) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1108.2 MB/s (1048–1129) | 474.9 MB/s (461–495) | +133.4% | 1862.5 MB/s (1711–1901) | 594.3 MB/s (577–608) | +213.4% | 3.27 / 4.33 ms | 0.625 / 3.250 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1993.0 MB/s (1818–2232) | 1385.9 MB/s (1270–1427) | +43.8% | 2631.4 MB/s (2522–2833) | 2113.3 MB/s (2013–2171) | +24.5% | 3.35 / 3.65 ms |
| `ss-chacha20` | 1278.9 MB/s (1032–1293) | 958.8 MB/s (924–1013) | +33.4% | 1479.7 MB/s (1229–1606) | 1437.8 MB/s (1401–1466) | +2.9% | 3.53 / 3.73 ms |
| `ss-2022` | 2195.3 MB/s (1855–2369) | 1883.7 MB/s (1844–1961) | +16.5% | 2709.3 MB/s (2660–2872) | 2634.8 MB/s (2547–2658) | +2.8% | 2.82 / 3.98 ms |
| `ss-2022-multi` | 2180.6 MB/s (1871–2341) | 1921.3 MB/s (1548–2001) | +13.5% | 2781.9 MB/s (2624–2803) | 2598.3 MB/s (2297–2718) | +7.1% | 3.61 / 3.48 ms |
| `vless-plain` | 4398.1 MB/s (4120–4561) | 2138.9 MB/s (1803–2215) | +105.6% | 4945.2 MB/s (4855–5393) | 3381.3 MB/s (3279–3423) | +46.3% | 3.95 / 3.68 ms |
| `vless-tls-vision` | 1820.0 MB/s (1646–1898) | 1302.5 MB/s (1229–1344) | +39.7% | 2524.5 MB/s (2446–2571) | 2120.0 MB/s (2049–2197) | +19.1% | 9.04 / 7.62 ms |
| `vless-reality-vision` | 1797.8 MB/s (1724–1902) | N/A | N/A | 2418.5 MB/s (2333–2476) | N/A | N/A | 9.33 / N/A ms |
| `trojan-tls` | 2097.2 MB/s (2007–2166) | 1581.9 MB/s (1580–1626) | +32.6% | 2759.7 MB/s (2700–2855) | 2316.5 MB/s (2247–2394) | +19.1% | 5.62 / 6.89 ms |
| `hysteria2` | 575.2 MB/s (481–595) | 540.0 MB/s (506–579) | +6.5% | 539.5 MB/s (522–556) | 527.2 MB/s (513–543) | +2.3% | 2.64 / 3.44 ms |
| `snell-v6` | 1720.4 MB/s (1556–1807) | 1377.0 MB/s (1192–1401) | +24.9% | 2424.3 MB/s (2163–2502) | 2063.0 MB/s (1919–2117) | +17.5% | 3.73 / 3.63 ms |
| `vmess` | 1250.5 MB/s (1183–1489) | N/A | N/A | 2026.7 MB/s (2004–2132) | N/A | N/A | 3.22 / N/A ms |
| `anytls` | 1280.9 MB/s (1029–1577) | N/A | N/A | 2172.8 MB/s (1713–2234) | N/A | N/A | 3.21 / N/A ms |
| `tuic` | 433.8 MB/s (395–445) | N/A | N/A | 482.5 MB/s (463–487) | N/A | N/A | 3.55 / N/A ms |
| `naive` | 1334.5 MB/s (1073–1355) | N/A | N/A | 1418.8 MB/s (1298–1456) | N/A | N/A | 3.37 / N/A ms |
| `http` | 4297.3 MB/s (4057–4532) | N/A | N/A | 5225.1 MB/s (4861–5353) | N/A | N/A | 3.61 / N/A ms |
| `socks` | 4306.7 MB/s (4180–4522) | N/A | N/A | 5181.5 MB/s (4969–5234) | N/A | N/A | 3.33 / N/A ms |
| `shadowtls` | 2186.1 MB/s (1926–2208) | N/A | N/A | 2565.6 MB/s (2484–2782) | N/A | N/A | 3.40 / N/A ms |
| `shadowtls-ss2022` | 2201.7 MB/s (2169–2258) | N/A | N/A | 2846.7 MB/s (2703–2931) | N/A | N/A | 3.47 / N/A ms |
| `shadowtls-snell-v6` | 1728.7 MB/s (1550–1757) | N/A | N/A | 2324.1 MB/s (2277–2376) | N/A | N/A | 4.53 / N/A ms |
| `shadowtls-vless-plain` | 4432.6 MB/s (4206–4542) | N/A | N/A | 5259.4 MB/s (4962–5388) | N/A | N/A | 3.01 / N/A ms |
| `shadowtls-vmess` | 1513.7 MB/s (1120–1642) | N/A | N/A | 2054.9 MB/s (1895–2077) | N/A | N/A | 3.75 / N/A ms |
| `shadowtls-trojan` | 1902.6 MB/s (1808–2254) | N/A | N/A | 2698.8 MB/s (2653–2848) | N/A | N/A | 9.61 / N/A ms |
| `trusttunnel-h2` | 1108.2 MB/s (1048–1129) | N/A | N/A | 1862.5 MB/s (1711–1901) | N/A | N/A | 3.27 / N/A ms |
| `trusttunnel-h3` | 475.4 MB/s (449–495) | N/A | N/A | 858.4 MB/s (826–887) | N/A | N/A | 3.39 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1993.0 MB/s (1818–2232) | 744.1 MB/s (621–746) | +167.8% | 2631.4 MB/s (2522–2833) | 1427.6 MB/s (1328–1484) | +84.3% | 3.35 / 4.30 ms |
| `ss-chacha20` | 1278.9 MB/s (1032–1293) | 606.8 MB/s (569–607) | +110.8% | 1479.7 MB/s (1229–1606) | 1125.4 MB/s (1021–1165) | +31.5% | 3.53 / 4.10 ms |
| `ss-2022` | 2195.3 MB/s (1855–2369) | 1303.1 MB/s (1198–1333) | +68.5% | 2709.3 MB/s (2660–2872) | 2114.1 MB/s (1851–2164) | +28.2% | 2.82 / 4.03 ms |
| `ss-2022-multi` | 2180.6 MB/s (1871–2341) | 1309.5 MB/s (1263–1363) | +66.5% | 2781.9 MB/s (2624–2803) | 2076.7 MB/s (1661–2163) | +34.0% | 3.61 / 3.52 ms |
| `vless-plain` | 4398.1 MB/s (4120–4561) | 4215.8 MB/s (4101–4530) | +4.3% | 4945.2 MB/s (4855–5393) | 5085.9 MB/s (4833–5191) | -2.8% | 3.95 / 3.58 ms |
| `vless-tls-vision` | 1820.0 MB/s (1646–1898) | 734.1 MB/s (717–791) | +147.9% | 2524.5 MB/s (2446–2571) | 1471.2 MB/s (1274–1539) | +71.6% | 9.04 / 13.64 ms |
| `vless-reality-vision` | 1797.8 MB/s (1724–1902) | 736.4 MB/s (691–806) | +144.1% | 2418.5 MB/s (2333–2476) | 1467.9 MB/s (1394–1501) | +64.8% | 9.33 / 13.04 ms |
| `trojan-tls` | 2097.2 MB/s (2007–2166) | 757.1 MB/s (724–817) | +177.0% | 2759.7 MB/s (2700–2855) | 1472.2 MB/s (1440–1607) | +87.5% | 5.62 / 7.82 ms |
| `hysteria2` | 575.2 MB/s (481–595) | 422.2 MB/s (409–447) | +36.2% | 539.5 MB/s (522–556) | 379.6 MB/s (375–398) | +42.1% | 2.64 / 3.70 ms |
| `snell-v6` | 1720.4 MB/s (1556–1807) | 640.8 MB/s (559–717) | +168.5% | 2424.3 MB/s (2163–2502) | 1217.6 MB/s (1216–1286) | +99.1% | 3.73 / 4.36 ms |
| `vmess` | 1250.5 MB/s (1183–1489) | 570.8 MB/s (561–665) | +119.1% | 2026.7 MB/s (2004–2132) | 1312.5 MB/s (1240–1340) | +54.4% | 3.22 / 4.59 ms |
| `anytls` | 1280.9 MB/s (1029–1577) | 1283.0 MB/s (1213–1320) | -0.2% | 2172.8 MB/s (1713–2234) | 1719.7 MB/s (1593–1783) | +26.4% | 3.21 / 4.39 ms |
| `tuic` | 433.8 MB/s (395–445) | 320.0 MB/s (319–321) | +35.5% | 482.5 MB/s (463–487) | 340.5 MB/s (335–347) | +41.7% | 3.55 / 3.33 ms |
| `naive` | 1334.5 MB/s (1073–1355) | **FAIL** | timed out | 1418.8 MB/s (1298–1456) | **FAIL** | — | 3.37 / FAIL |
| `http` | 4297.3 MB/s (4057–4532) | 4391.4 MB/s (4174–4516) | -2.1% | 5225.1 MB/s (4861–5353) | 4863.1 MB/s (2963–5199) | +7.4% | 3.61 / 4.05 ms |
| `socks` | 4306.7 MB/s (4180–4522) | 4326.4 MB/s (4043–4381) | -0.5% | 5181.5 MB/s (4969–5234) | 2574.1 MB/s (1494–4981) | +101.3% | 3.33 / 4.61 ms |
| `shadowtls` | 2186.1 MB/s (1926–2208) | 470.2 MB/s (446–485) | +364.9% | 2565.6 MB/s (2484–2782) | 815.1 MB/s (772–846) | +214.7% | 3.40 / 25.29 ms |
| `shadowtls-ss2022` | 2201.7 MB/s (2169–2258) | 616.8 MB/s (595–625) | +257.0% | 2846.7 MB/s (2703–2931) | 923.9 MB/s (893–956) | +208.1% | 3.47 / 23.34 ms |
| `shadowtls-snell-v6` | 1728.7 MB/s (1550–1757) | 451.3 MB/s (448–459) | +283.0% | 2324.1 MB/s (2277–2376) | 752.1 MB/s (727–762) | +209.0% | 4.53 / 16.18 ms |
| `shadowtls-vless-plain` | 4432.6 MB/s (4206–4542) | 552.9 MB/s (548–565) | +701.7% | 5259.4 MB/s (4962–5388) | 972.3 MB/s (937–1001) | +440.9% | 3.01 / 23.00 ms |
| `shadowtls-vmess` | 1513.7 MB/s (1120–1642) | 471.4 MB/s (452–476) | +221.1% | 2054.9 MB/s (1895–2077) | 785.6 MB/s (762–796) | +161.6% | 3.75 / 26.83 ms |
| `shadowtls-trojan` | 1902.6 MB/s (1808–2254) | 470.8 MB/s (466–479) | +304.1% | 2698.8 MB/s (2653–2848) | 778.6 MB/s (774–809) | +246.6% | 9.61 / 27.73 ms |
| `trusttunnel-h2` | 1108.2 MB/s (1048–1129) | N/A | N/A | 1862.5 MB/s (1711–1901) | N/A | N/A | 3.27 / N/A ms |
| `trusttunnel-h3` | 475.4 MB/s (449–495) | N/A | N/A | 858.4 MB/s (826–887) | N/A | N/A | 3.39 / N/A ms |
