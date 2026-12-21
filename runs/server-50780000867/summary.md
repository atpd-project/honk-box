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
| `ss-aes256` | **2204.0 MB/s (2016–2233)** | 563.2 MB/s (524–602) | +291.3% | **2464.2 MB/s (2428–2616)** | 1023.0 MB/s (911–1092) | +140.9% | 4.30 / 3.90 ms |
| `ss-chacha20` | **1205.9 MB/s (975–1282)** | 558.7 MB/s (515–578) | +115.8% | **1520.3 MB/s (1419–1658)** | 909.6 MB/s (849–968) | +67.1% | 3.17 / 3.92 ms |
| `ss-2022` | **2263.3 MB/s (1873–2328)** | 1163.5 MB/s (1083–1289) | +94.5% | **2860.8 MB/s (2766–2997)** | 1635.7 MB/s (1540–1697) | +74.9% | 3.53 / 3.74 ms |
| `ss-2022-multi` | **2178.1 MB/s (1894–2302)** | 1272.5 MB/s (1137–1326) | +71.2% | **2776.9 MB/s (2484–2880)** | 1754.4 MB/s (1699–1833) | +58.3% | 3.35 / 5.59 ms |
| `vless-plain` | **4362.5 MB/s (4073–4596)** | 2741.6 MB/s (2585–2918) | +59.1% | **4958.9 MB/s (4814–5289)** | 3349.2 MB/s (3064–3758) | +48.1% | 3.33 / 6.01 ms |
| `vless-tls-vision` | **1833.7 MB/s (1715–1895)** | 704.6 MB/s (697–716) | +160.3% | **2424.8 MB/s (2410–2504)** | 1172.9 MB/s (1145–1189) | +106.7% | 6.12 / 11.26 ms |
| `vless-reality-vision` | **1795.0 MB/s (1023–1867)** | 670.8 MB/s (640–792) | +167.6% | **2289.7 MB/s (1793–2438)** | 993.8 MB/s (928–1148) | +130.4% | 9.30 / 28.81 ms |
| `trojan-tls` | **2022.4 MB/s (1829–2087)** | 719.5 MB/s (706–759) | +181.1% | **2791.4 MB/s (2669–2811)** | 1210.7 MB/s (1166–1299) | +130.6% | 7.18 / 10.78 ms |
| `hysteria2` | **541.1 MB/s (473–596)** | 389.5 MB/s (377–426) | +38.9% | **540.1 MB/s (537–555)** | 374.7 MB/s (371–396) | +44.1% | 3.60 / 3.90 ms |
| `snell-v6` | **1739.0 MB/s (1575–1768)** | 496.9 MB/s (478–532) | +249.9% | **2434.2 MB/s (2366–2571)** | 939.8 MB/s (851–958) | +159.0% | 3.89 / 4.46 ms |
| `vmess` | **1234.4 MB/s (1180–1515)** | 602.2 MB/s (551–631) | +105.0% | **2056.9 MB/s (2001–2166)** | 1042.7 MB/s (982–1129) | +97.3% | 3.15 / 5.97 ms |
| `anytls` | **1553.8 MB/s (1155–1802)** | 781.2 MB/s (753–845) | +98.9% | **2041.0 MB/s (1880–2207)** | 1282.4 MB/s (1239–1355) | +59.2% | 3.91 / 4.84 ms |
| `tuic` | **433.8 MB/s (398–443)** | 403.7 MB/s (375–448) | +7.4% | **487.4 MB/s (477–494)** | 372.2 MB/s (370–381) | +31.0% | 3.44 / 3.75 ms |
| `naive` | **1365.6 MB/s (1348–1470)** | 481.6 MB/s (439–491) | +183.5% | **1373.4 MB/s (1317–1442)** | 548.2 MB/s (542–572) | +150.5% | 3.92 / 6.50 ms |
| `http` | **4435.4 MB/s (4171–4512)** | 4267.9 MB/s (4166–4311) | +3.9% | **5251.6 MB/s (4656–5307)** | 4712.1 MB/s (4464–4946) | +11.4% | 3.84 / 4.64 ms |
| `socks` | **4531.8 MB/s (4098–4621)** | 4096.0 MB/s (3980–4134) | +10.6% | **5063.4 MB/s (5005–5347)** | 4764.8 MB/s (4584–4916) | +6.3% | 3.84 / 5.33 ms |
| `shadowtls` | **2169.2 MB/s (1768–2246)** | 351.8 MB/s (331–360) | +516.5% | **2761.0 MB/s (2756–2816)** | 560.5 MB/s (535–594) | +392.6% | 3.14 / 21.88 ms |
| `shadowtls-ss2022` | **2229.5 MB/s (1851–2353)** | 464.0 MB/s (457–508) | +380.5% | **2739.3 MB/s (2666–2979)** | 811.9 MB/s (774–829) | +237.4% | 3.03 / 24.29 ms |
| `shadowtls-snell-v6` | **1562.4 MB/s (1529–1768)** | 381.6 MB/s (373–397) | +309.4% | **2397.7 MB/s (2155–2476)** | 666.5 MB/s (653–693) | +259.7% | 3.41 / 28.04 ms |
| `shadowtls-vless-plain` | **4177.9 MB/s (4101–4431)** | 570.4 MB/s (554–584) | +632.4% | **5207.5 MB/s (5069–5339)** | 1010.5 MB/s (966–1036) | +415.3% | 3.01 / 23.58 ms |
| `shadowtls-vmess` | **1176.3 MB/s (1146–1515)** | 365.0 MB/s (343–373) | +222.3% | **2104.0 MB/s (2008–2150)** | 608.0 MB/s (582–638) | +246.1% | 3.78 / 26.50 ms |
| `shadowtls-trojan` | **1807.4 MB/s (1662–2056)** | 423.4 MB/s (404–444) | +326.9% | **2735.9 MB/s (2547–2770)** | 705.6 MB/s (675–719) | +287.8% | 3.84 / 36.93 ms |
| `trusttunnel-h2` | **1072.0 MB/s (912–1198)** | - | - | **1786.9 MB/s (1258–1863)** | - | - | 3.08 / - ms |
| `trusttunnel-h3` | **465.5 MB/s (435–489)** | - | - | **858.4 MB/s (838–884)** | - | - | 3.79 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2204.0 MB/s (2016–2233) | 897.6 MB/s (830–1004) | +145.5% | 2464.2 MB/s (2428–2616) | 1904.7 MB/s (1850–1937) | +29.4% |
| `ss-chacha20` | 1205.9 MB/s (975–1282) | 778.3 MB/s (687–799) | +54.9% | 1520.3 MB/s (1419–1658) | 1369.2 MB/s (1319–1399) | +11.0% |
| `ss-2022` | 2263.3 MB/s (1873–2328) | 1274.6 MB/s (1246–1458) | +77.6% | 2860.8 MB/s (2766–2997) | 2324.5 MB/s (2236–2354) | +23.1% |
| `ss-2022-multi` | 2178.1 MB/s (1894–2302) | N/A | N/A | 2776.9 MB/s (2484–2880) | N/A | N/A |
| `vless-plain` | 4362.5 MB/s (4073–4596) | 2801.8 MB/s (2700–3060) | +55.7% | 4958.9 MB/s (4814–5289) | 4294.8 MB/s (3712–4458) | +15.5% |
| `vless-tls-vision` | 1833.7 MB/s (1715–1895) | 1312.3 MB/s (1295–1496) | +39.7% | 2424.8 MB/s (2410–2504) | 2232.9 MB/s (2181–2258) | +8.6% |
| `vless-reality-vision` | 1795.0 MB/s (1023–1867) | 1157.7 MB/s (1140–1353) | +55.1% | 2289.7 MB/s (1793–2438) | 1894.8 MB/s (1872–1983) | +20.8% |
| `trojan-tls` | 2022.4 MB/s (1829–2087) | 1272.2 MB/s (1250–1552) | +59.0% | 2791.4 MB/s (2669–2811) | 2247.2 MB/s (2120–2311) | +24.2% |
| `hysteria2` | 541.1 MB/s (473–596) | 423.9 MB/s (397–437) | +27.7% | 540.1 MB/s (537–555) | 500.5 MB/s (496–502) | +7.9% |
| `snell-v6` | 1739.0 MB/s (1575–1768) | 1077.2 MB/s (981–1271) | +61.4% | 2434.2 MB/s (2366–2571) | 1962.1 MB/s (1867–2095) | +24.1% |
| `vmess` | 1234.4 MB/s (1180–1515) | N/A | N/A | 2056.9 MB/s (2001–2166) | N/A | N/A |
| `anytls` | 1553.8 MB/s (1155–1802) | N/A | N/A | 2041.0 MB/s (1880–2207) | N/A | N/A |
| `tuic` | 433.8 MB/s (398–443) | N/A | N/A | 487.4 MB/s (477–494) | N/A | N/A |
| `naive` | 1365.6 MB/s (1348–1470) | N/A | N/A | 1373.4 MB/s (1317–1442) | N/A | N/A |
| `http` | 4435.4 MB/s (4171–4512) | N/A | N/A | 5251.6 MB/s (4656–5307) | N/A | N/A |
| `socks` | 4531.8 MB/s (4098–4621) | N/A | N/A | 5063.4 MB/s (5005–5347) | N/A | N/A |
| `shadowtls` | 2169.2 MB/s (1768–2246) | N/A | N/A | 2761.0 MB/s (2756–2816) | N/A | N/A |
| `shadowtls-ss2022` | 2229.5 MB/s (1851–2353) | N/A | N/A | 2739.3 MB/s (2666–2979) | N/A | N/A |
| `shadowtls-snell-v6` | 1562.4 MB/s (1529–1768) | N/A | N/A | 2397.7 MB/s (2155–2476) | N/A | N/A |
| `shadowtls-vless-plain` | 4177.9 MB/s (4101–4431) | N/A | N/A | 5207.5 MB/s (5069–5339) | N/A | N/A |
| `shadowtls-vmess` | 1176.3 MB/s (1146–1515) | N/A | N/A | 2104.0 MB/s (2008–2150) | N/A | N/A |
| `shadowtls-trojan` | 1807.4 MB/s (1662–2056) | N/A | N/A | 2735.9 MB/s (2547–2770) | N/A | N/A |
| `trusttunnel-h2` | 1072.0 MB/s (912–1198) | N/A | N/A | 1786.9 MB/s (1258–1863) | N/A | N/A |
| `trusttunnel-h3` | 465.5 MB/s (435–489) | N/A | N/A | 858.4 MB/s (838–884) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1072.0 MB/s (912–1198) | 493.8 MB/s (445–512) | +117.1% | 1786.9 MB/s (1258–1863) | 598.9 MB/s (567–616) | +198.3% | 3.08 / 3.95 ms | 0.656 / 3.250 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2204.0 MB/s (2016–2233) | 1245.5 MB/s (1212–1327) | +77.0% | 2464.2 MB/s (2428–2616) | 2116.9 MB/s (2017–2245) | +16.4% | 4.30 / 3.63 ms |
| `ss-chacha20` | 1205.9 MB/s (975–1282) | 952.9 MB/s (934–997) | +26.6% | 1520.3 MB/s (1419–1658) | 1400.8 MB/s (1374–1484) | +8.5% | 3.17 / 4.49 ms |
| `ss-2022` | 2263.3 MB/s (1873–2328) | 1659.2 MB/s (1484–1820) | +36.4% | 2860.8 MB/s (2766–2997) | 2638.3 MB/s (2412–2675) | +8.4% | 3.53 / 3.37 ms |
| `ss-2022-multi` | 2178.1 MB/s (1894–2302) | 1681.0 MB/s (1533–1879) | +29.6% | 2776.9 MB/s (2484–2880) | 2682.7 MB/s (2502–2828) | +3.5% | 3.35 / 4.28 ms |
| `vless-plain` | 4362.5 MB/s (4073–4596) | 807.6 MB/s (760–867) | +440.2% | 4958.9 MB/s (4814–5289) | 3012.4 MB/s (1913–3161) | +64.6% | 3.33 / 3.35 ms |
| `vless-tls-vision` | 1833.7 MB/s (1715–1895) | 1229.9 MB/s (1145–1272) | +49.1% | 2424.8 MB/s (2410–2504) | 2057.0 MB/s (1997–2099) | +17.9% | 6.12 / 6.21 ms |
| `vless-reality-vision` | 1795.0 MB/s (1023–1867) | N/A | N/A | 2289.7 MB/s (1793–2438) | N/A | N/A | 9.30 / N/A ms |
| `trojan-tls` | 2022.4 MB/s (1829–2087) | 1646.6 MB/s (1634–1691) | +22.8% | 2791.4 MB/s (2669–2811) | 2401.9 MB/s (2324–2464) | +16.2% | 7.18 / 4.30 ms |
| `hysteria2` | 541.1 MB/s (473–596) | 537.5 MB/s (489–574) | +0.7% | 540.1 MB/s (537–555) | 529.0 MB/s (511–542) | +2.1% | 3.60 / 3.77 ms |
| `snell-v6` | 1739.0 MB/s (1575–1768) | 1234.5 MB/s (1186–1521) | +40.9% | 2434.2 MB/s (2366–2571) | 2040.3 MB/s (1947–2124) | +19.3% | 3.89 / 4.57 ms |
| `vmess` | 1234.4 MB/s (1180–1515) | N/A | N/A | 2056.9 MB/s (2001–2166) | N/A | N/A | 3.15 / N/A ms |
| `anytls` | 1553.8 MB/s (1155–1802) | N/A | N/A | 2041.0 MB/s (1880–2207) | N/A | N/A | 3.91 / N/A ms |
| `tuic` | 433.8 MB/s (398–443) | N/A | N/A | 487.4 MB/s (477–494) | N/A | N/A | 3.44 / N/A ms |
| `naive` | 1365.6 MB/s (1348–1470) | N/A | N/A | 1373.4 MB/s (1317–1442) | N/A | N/A | 3.92 / N/A ms |
| `http` | 4435.4 MB/s (4171–4512) | N/A | N/A | 5251.6 MB/s (4656–5307) | N/A | N/A | 3.84 / N/A ms |
| `socks` | 4531.8 MB/s (4098–4621) | N/A | N/A | 5063.4 MB/s (5005–5347) | N/A | N/A | 3.84 / N/A ms |
| `shadowtls` | 2169.2 MB/s (1768–2246) | N/A | N/A | 2761.0 MB/s (2756–2816) | N/A | N/A | 3.14 / N/A ms |
| `shadowtls-ss2022` | 2229.5 MB/s (1851–2353) | N/A | N/A | 2739.3 MB/s (2666–2979) | N/A | N/A | 3.03 / N/A ms |
| `shadowtls-snell-v6` | 1562.4 MB/s (1529–1768) | N/A | N/A | 2397.7 MB/s (2155–2476) | N/A | N/A | 3.41 / N/A ms |
| `shadowtls-vless-plain` | 4177.9 MB/s (4101–4431) | N/A | N/A | 5207.5 MB/s (5069–5339) | N/A | N/A | 3.01 / N/A ms |
| `shadowtls-vmess` | 1176.3 MB/s (1146–1515) | N/A | N/A | 2104.0 MB/s (2008–2150) | N/A | N/A | 3.78 / N/A ms |
| `shadowtls-trojan` | 1807.4 MB/s (1662–2056) | N/A | N/A | 2735.9 MB/s (2547–2770) | N/A | N/A | 3.84 / N/A ms |
| `trusttunnel-h2` | 1072.0 MB/s (912–1198) | N/A | N/A | 1786.9 MB/s (1258–1863) | N/A | N/A | 3.08 / N/A ms |
| `trusttunnel-h3` | 465.5 MB/s (435–489) | N/A | N/A | 858.4 MB/s (838–884) | N/A | N/A | 3.79 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2204.0 MB/s (2016–2233) | 704.6 MB/s (624–724) | +212.8% | 2464.2 MB/s (2428–2616) | 1428.5 MB/s (1389–1505) | +72.5% | 4.30 / 3.63 ms |
| `ss-chacha20` | 1205.9 MB/s (975–1282) | 629.0 MB/s (579–672) | +91.7% | 1520.3 MB/s (1419–1658) | 1093.1 MB/s (1060–1194) | +39.1% | 3.17 / 3.86 ms |
| `ss-2022` | 2263.3 MB/s (1873–2328) | 1287.0 MB/s (1223–1304) | +75.9% | 2860.8 MB/s (2766–2997) | 1988.2 MB/s (1801–2154) | +43.9% | 3.53 / 4.18 ms |
| `ss-2022-multi` | 2178.1 MB/s (1894–2302) | 1320.1 MB/s (1142–1332) | +65.0% | 2776.9 MB/s (2484–2880) | 2052.5 MB/s (1770–2183) | +35.3% | 3.35 / 3.94 ms |
| `vless-plain` | 4362.5 MB/s (4073–4596) | 4279.0 MB/s (4160–4327) | +2.0% | 4958.9 MB/s (4814–5289) | 2454.9 MB/s (2437–2957) | +102.0% | 3.33 / 3.94 ms |
| `vless-tls-vision` | 1833.7 MB/s (1715–1895) | 741.1 MB/s (716–792) | +147.4% | 2424.8 MB/s (2410–2504) | 1361.5 MB/s (1292–1484) | +78.1% | 6.12 / 9.60 ms |
| `vless-reality-vision` | 1795.0 MB/s (1023–1867) | N/A | N/A | 2289.7 MB/s (1793–2438) | N/A | N/A | 9.30 / N/A ms |
| `trojan-tls` | 2022.4 MB/s (1829–2087) | 730.4 MB/s (702–807) | +176.9% | 2791.4 MB/s (2669–2811) | 1513.1 MB/s (1423–1632) | +84.5% | 7.18 / 8.74 ms |
| `hysteria2` | 541.1 MB/s (473–596) | 412.0 MB/s (408–425) | +31.3% | 540.1 MB/s (537–555) | 366.9 MB/s (340–370) | +47.2% | 3.60 / 4.09 ms |
| `snell-v6` | 1739.0 MB/s (1575–1768) | 616.5 MB/s (553–665) | +182.1% | 2434.2 MB/s (2366–2571) | 1228.1 MB/s (1175–1290) | +98.2% | 3.89 / 4.44 ms |
| `vmess` | 1234.4 MB/s (1180–1515) | 604.5 MB/s (594–706) | +104.2% | 2056.9 MB/s (2001–2166) | 1303.7 MB/s (1229–1419) | +57.8% | 3.15 / 3.90 ms |
| `anytls` | 1553.8 MB/s (1155–1802) | 1232.6 MB/s (1199–1342) | +26.1% | 2041.0 MB/s (1880–2207) | 1707.1 MB/s (1649–1785) | +19.6% | 3.91 / 5.73 ms |
| `tuic` | 433.8 MB/s (398–443) | 321.9 MB/s (318–325) | +34.7% | 487.4 MB/s (477–494) | 338.0 MB/s (323–347) | +44.2% | 3.44 / 3.63 ms |
| `naive` | 1365.6 MB/s (1348–1470) | N/A | N/A | 1373.4 MB/s (1317–1442) | N/A | N/A | 3.92 / N/A ms |
| `http` | 4435.4 MB/s (4171–4512) | 4303.9 MB/s (4053–4329) | +3.1% | 5251.6 MB/s (4656–5307) | 4898.4 MB/s (4780–5096) | +7.2% | 3.84 / 3.77 ms |
| `socks` | 4531.8 MB/s (4098–4621) | 4223.2 MB/s (3921–4496) | +7.3% | 5063.4 MB/s (5005–5347) | 2434.2 MB/s (2180–2894) | +108.0% | 3.84 / 4.09 ms |
| `shadowtls` | 2169.2 MB/s (1768–2246) | 470.0 MB/s (468–481) | +361.5% | 2761.0 MB/s (2756–2816) | 790.5 MB/s (778–828) | +249.3% | 3.14 / 21.24 ms |
| `shadowtls-ss2022` | 2229.5 MB/s (1851–2353) | 601.6 MB/s (593–607) | +270.6% | 2739.3 MB/s (2666–2979) | 908.4 MB/s (895–922) | +201.6% | 3.03 / 22.95 ms |
| `shadowtls-snell-v6` | 1562.4 MB/s (1529–1768) | 470.6 MB/s (448–485) | +232.0% | 2397.7 MB/s (2155–2476) | 745.0 MB/s (711–765) | +221.8% | 3.41 / 28.74 ms |
| `shadowtls-vless-plain` | 4177.9 MB/s (4101–4431) | 539.8 MB/s (534–552) | +674.0% | 5207.5 MB/s (5069–5339) | 940.8 MB/s (870–969) | +453.5% | 3.01 / 17.92 ms |
| `shadowtls-vmess` | 1176.3 MB/s (1146–1515) | 469.0 MB/s (460–476) | +150.8% | 2104.0 MB/s (2008–2150) | 773.7 MB/s (747–803) | +171.9% | 3.78 / 26.23 ms |
| `shadowtls-trojan` | 1807.4 MB/s (1662–2056) | 463.2 MB/s (449–481) | +290.2% | 2735.9 MB/s (2547–2770) | 776.5 MB/s (771–824) | +252.3% | 3.84 / 27.76 ms |
| `trusttunnel-h2` | 1072.0 MB/s (912–1198) | N/A | N/A | 1786.9 MB/s (1258–1863) | N/A | N/A | 3.08 / N/A ms |
| `trusttunnel-h3` | 465.5 MB/s (435–489) | N/A | N/A | 858.4 MB/s (838–884) | N/A | N/A | 3.79 / N/A ms |
