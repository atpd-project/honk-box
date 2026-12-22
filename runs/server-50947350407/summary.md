## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **1934.0 MB/s (1822–2082)** | 779.2 MB/s (659–853) | +148.2% | **2362.8 MB/s (2107–2388)** | 1288.6 MB/s (1244–1354) | +83.4% | 3.17 / 4.43 ms |
| `ss-chacha20` | **1019.2 MB/s (773–1046)** | 584.2 MB/s (524–626) | +74.5% | **1134.7 MB/s (1100–1266)** | 925.7 MB/s (916–988) | +22.6% | 3.38 / 5.67 ms |
| `ss-2022` | **1963.4 MB/s (1938–2151)** | 1331.5 MB/s (1264–1399) | +47.5% | **2378.8 MB/s (2322–2396)** | 1820.5 MB/s (1748–1868) | +30.7% | 3.49 / 4.65 ms |
| `ss-2022-multi` | **2089.3 MB/s (1767–2182)** | 1239.1 MB/s (1147–1373) | +68.6% | **2403.4 MB/s (2299–2494)** | 1698.4 MB/s (1645–1841) | +41.5% | 3.64 / 4.99 ms |
| `vless-plain` | **3422.0 MB/s (2944–3575)** | 2417.2 MB/s (2278–2514) | +41.6% | **4621.9 MB/s (4327–4790)** | 3179.8 MB/s (2862–3574) | +45.4% | 3.82 / 4.25 ms |
| `vless-tls-vision` | **1817.8 MB/s (1644–1982)** | 802.4 MB/s (780–885) | +126.5% | **2111.2 MB/s (1977–2228)** | 1288.0 MB/s (1180–1341) | +63.9% | 5.14 / 14.24 ms |
| `vless-reality-vision` | **1667.0 MB/s (1432–1778)** | 774.5 MB/s (727–870) | +115.2% | **2016.7 MB/s (1944–2174)** | 1168.7 MB/s (1119–1206) | +72.6% | 6.12 / 33.47 ms |
| `trojan-tls` | **1798.1 MB/s (1745–1905)** | 824.9 MB/s (802–878) | +118.0% | **2216.8 MB/s (2047–2351)** | 1374.0 MB/s (1311–1441) | +61.3% | 5.79 / 9.02 ms |
| `hysteria2` | **561.9 MB/s (462–611)** | 395.5 MB/s (387–400) | +42.1% | **577.8 MB/s (555–587)** | 339.5 MB/s (269–389) | +70.2% | 3.56 / 4.82 ms |
| `snell-v6` | **1660.2 MB/s (1503–1714)** | 640.2 MB/s (626–659) | +159.3% | **2074.0 MB/s (2039–2169)** | 1093.3 MB/s (1075–1164) | +89.7% | 3.42 / 4.49 ms |
| `vmess` | **1342.2 MB/s (1161–1368)** | 795.5 MB/s (731–841) | +68.7% | **1839.0 MB/s (1776–1976)** | 1282.7 MB/s (1256–1309) | +43.4% | 3.40 / 7.64 ms |
| `anytls` | **1371.7 MB/s (838–1449)** | 871.6 MB/s (836–936) | +57.4% | **1661.2 MB/s (1540–1777)** | 1550.1 MB/s (1422–1591) | +7.2% | 3.42 / 4.24 ms |
| `tuic` | **454.6 MB/s (409–490)** | 406.5 MB/s (390–410) | +11.8% | **473.6 MB/s (449–494)** | 366.1 MB/s (356–375) | +29.4% | 3.18 / 4.13 ms |
| `naive` | **1265.8 MB/s (958–1339)** | 559.2 MB/s (494–580) | +126.4% | **1294.1 MB/s (1235–1327)** | 688.5 MB/s (658–713) | +87.9% | 3.36 / 5.31 ms |
| `http` | **3299.8 MB/s (3155–3662)** | 3330.1 MB/s (2930–3383) | -0.9% | **4668.3 MB/s (4542–4786)** | 4454.4 MB/s (4312–4475) | +4.8% | 3.25 / 4.31 ms |
| `socks` | **3460.0 MB/s (3331–3802)** | 3270.7 MB/s (3183–3466) | +5.8% | **4669.5 MB/s (4557–4802)** | 4309.4 MB/s (3791–4391) | +8.4% | 3.58 / 5.55 ms |
| `shadowtls` | **1813.0 MB/s (1753–2005)** | 400.8 MB/s (382–421) | +352.3% | **2354.6 MB/s (2241–2490)** | 601.1 MB/s (597–616) | +291.7% | 3.51 / 30.45 ms |
| `shadowtls-ss2022` | **2135.1 MB/s (1867–2202)** | 454.3 MB/s (431–504) | +370.0% | **2505.0 MB/s (2301–2547)** | 737.7 MB/s (704–759) | +239.6% | 3.27 / 25.18 ms |
| `shadowtls-snell-v6` | **1559.8 MB/s (1532–1641)** | 407.3 MB/s (383–431) | +283.0% | **1957.1 MB/s (1894–2129)** | 638.7 MB/s (631–660) | +206.4% | 4.40 / 30.64 ms |
| `shadowtls-vless-plain` | **2244.1 MB/s (2238–2420)** | 573.3 MB/s (501–585) | +291.4% | **4748.1 MB/s (3497–4869)** | 880.6 MB/s (872–930) | +439.2% | 3.71 / 29.70 ms |
| `shadowtls-vmess` | **1339.6 MB/s (1155–1403)** | 391.7 MB/s (375–414) | +242.0% | **1867.9 MB/s (1820–1953)** | 606.7 MB/s (600–629) | +207.9% | 3.60 / 35.16 ms |
| `shadowtls-trojan` | **1925.8 MB/s (1773–2013)** | 431.2 MB/s (424–468) | +346.6% | **2338.3 MB/s (2217–2356)** | 654.1 MB/s (640–677) | +257.5% | 7.04 / 32.94 ms |
| `trusttunnel-h2` | **1234.9 MB/s (1110–1266)** | - | - | **1728.3 MB/s (1607–1801)** | - | - | 3.59 / - ms |
| `trusttunnel-h3` | **488.6 MB/s (454–509)** | - | - | **793.9 MB/s (750–832)** | - | - | 4.00 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1934.0 MB/s (1822–2082) | 831.0 MB/s (794–1037) | +132.7% | 2362.8 MB/s (2107–2388) | 1830.3 MB/s (1796–1915) | +29.1% |
| `ss-chacha20` | 1019.2 MB/s (773–1046) | 686.8 MB/s (563–799) | +48.4% | 1134.7 MB/s (1100–1266) | 1158.6 MB/s (1146–1165) | -2.1% |
| `ss-2022` | 1963.4 MB/s (1938–2151) | 1244.9 MB/s (1222–1329) | +57.7% | 2378.8 MB/s (2322–2396) | 2120.8 MB/s (2004–2138) | +12.2% |
| `ss-2022-multi` | 2089.3 MB/s (1767–2182) | N/A | N/A | 2403.4 MB/s (2299–2494) | N/A | N/A |
| `vless-plain` | 3422.0 MB/s (2944–3575) | 2821.5 MB/s (2529–3190) | +21.3% | 4621.9 MB/s (4327–4790) | 3925.2 MB/s (3881–4074) | +17.7% |
| `vless-tls-vision` | 1817.8 MB/s (1644–1982) | 1371.6 MB/s (1126–1429) | +32.5% | 2111.2 MB/s (1977–2228) | 1986.0 MB/s (1844–2008) | +6.3% |
| `vless-reality-vision` | 1667.0 MB/s (1432–1778) | 1081.9 MB/s (1029–1185) | +54.1% | 2016.7 MB/s (1944–2174) | 1722.8 MB/s (1648–1811) | +17.1% |
| `trojan-tls` | 1798.1 MB/s (1745–1905) | 1340.5 MB/s (1316–1546) | +34.1% | 2216.8 MB/s (2047–2351) | 2123.0 MB/s (2009–2211) | +4.4% |
| `hysteria2` | 561.9 MB/s (462–611) | 386.0 MB/s (360–422) | +45.6% | 577.8 MB/s (555–587) | 477.0 MB/s (464–489) | +21.1% |
| `snell-v6` | 1660.2 MB/s (1503–1714) | 876.4 MB/s (853–950) | +89.4% | 2074.0 MB/s (2039–2169) | 1651.0 MB/s (1612–1742) | +25.6% |
| `vmess` | 1342.2 MB/s (1161–1368) | N/A | N/A | 1839.0 MB/s (1776–1976) | N/A | N/A |
| `anytls` | 1371.7 MB/s (838–1449) | N/A | N/A | 1661.2 MB/s (1540–1777) | N/A | N/A |
| `tuic` | 454.6 MB/s (409–490) | N/A | N/A | 473.6 MB/s (449–494) | N/A | N/A |
| `naive` | 1265.8 MB/s (958–1339) | N/A | N/A | 1294.1 MB/s (1235–1327) | N/A | N/A |
| `http` | 3299.8 MB/s (3155–3662) | N/A | N/A | 4668.3 MB/s (4542–4786) | N/A | N/A |
| `socks` | 3460.0 MB/s (3331–3802) | N/A | N/A | 4669.5 MB/s (4557–4802) | N/A | N/A |
| `shadowtls` | 1813.0 MB/s (1753–2005) | N/A | N/A | 2354.6 MB/s (2241–2490) | N/A | N/A |
| `shadowtls-ss2022` | 2135.1 MB/s (1867–2202) | N/A | N/A | 2505.0 MB/s (2301–2547) | N/A | N/A |
| `shadowtls-snell-v6` | 1559.8 MB/s (1532–1641) | N/A | N/A | 1957.1 MB/s (1894–2129) | N/A | N/A |
| `shadowtls-vless-plain` | 2244.1 MB/s (2238–2420) | N/A | N/A | 4748.1 MB/s (3497–4869) | N/A | N/A |
| `shadowtls-vmess` | 1339.6 MB/s (1155–1403) | N/A | N/A | 1867.9 MB/s (1820–1953) | N/A | N/A |
| `shadowtls-trojan` | 1925.8 MB/s (1773–2013) | N/A | N/A | 2338.3 MB/s (2217–2356) | N/A | N/A |
| `trusttunnel-h2` | 1234.9 MB/s (1110–1266) | N/A | N/A | 1728.3 MB/s (1607–1801) | N/A | N/A |
| `trusttunnel-h3` | 488.6 MB/s (454–509) | N/A | N/A | 793.9 MB/s (750–832) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1234.9 MB/s (1110–1266) | 526.4 MB/s (440–589) | +134.6% | 1728.3 MB/s (1607–1801) | 618.1 MB/s (612–642) | +179.6% | 3.59 / 4.36 ms | 0.719 / 3.000 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1934.0 MB/s (1822–2082) | 1535.6 MB/s (1430–1726) | +25.9% | 2362.8 MB/s (2107–2388) | 2080.0 MB/s (1967–2155) | +13.6% | 3.17 / 3.46 ms |
| `ss-chacha20` | 1019.2 MB/s (773–1046) | 716.4 MB/s (687–963) | +42.3% | 1134.7 MB/s (1100–1266) | 1127.1 MB/s (1104–1234) | +0.7% | 3.38 / 3.23 ms |
| `ss-2022` | 1963.4 MB/s (1938–2151) | 1892.2 MB/s (1755–1924) | +3.8% | 2378.8 MB/s (2322–2396) | 2361.1 MB/s (2274–2427) | +0.8% | 3.49 / 3.38 ms |
| `ss-2022-multi` | 2089.3 MB/s (1767–2182) | 1877.8 MB/s (1847–2010) | +11.3% | 2403.4 MB/s (2299–2494) | 2239.4 MB/s (2236–2348) | +7.3% | 3.64 / 3.45 ms |
| `vless-plain` | 3422.0 MB/s (2944–3575) | 2016.8 MB/s (1817–2054) | +69.7% | 4621.9 MB/s (4327–4790) | 2962.7 MB/s (2859–3141) | +56.0% | 3.82 / 3.11 ms |
| `vless-tls-vision` | 1817.8 MB/s (1644–1982) | 1335.6 MB/s (1300–1474) | +36.1% | 2111.2 MB/s (1977–2228) | 1915.4 MB/s (1763–2007) | +10.2% | 5.14 / 8.62 ms |
| `vless-reality-vision` | 1667.0 MB/s (1432–1778) | N/A | N/A | 2016.7 MB/s (1944–2174) | N/A | N/A | 6.12 / N/A ms |
| `trojan-tls` | 1798.1 MB/s (1745–1905) | 1626.5 MB/s (1490–1804) | +10.6% | 2216.8 MB/s (2047–2351) | 2102.7 MB/s (1919–2112) | +5.4% | 5.79 / 7.30 ms |
| `hysteria2` | 561.9 MB/s (462–611) | 574.0 MB/s (448–595) | -2.1% | 577.8 MB/s (555–587) | 540.0 MB/s (528–555) | +7.0% | 3.56 / 3.34 ms |
| `snell-v6` | 1660.2 MB/s (1503–1714) | 1521.5 MB/s (1383–1765) | +9.1% | 2074.0 MB/s (2039–2169) | 1892.1 MB/s (1755–1930) | +9.6% | 3.42 / 4.48 ms |
| `vmess` | 1342.2 MB/s (1161–1368) | N/A | N/A | 1839.0 MB/s (1776–1976) | N/A | N/A | 3.40 / N/A ms |
| `anytls` | 1371.7 MB/s (838–1449) | N/A | N/A | 1661.2 MB/s (1540–1777) | N/A | N/A | 3.42 / N/A ms |
| `tuic` | 454.6 MB/s (409–490) | N/A | N/A | 473.6 MB/s (449–494) | N/A | N/A | 3.18 / N/A ms |
| `naive` | 1265.8 MB/s (958–1339) | N/A | N/A | 1294.1 MB/s (1235–1327) | N/A | N/A | 3.36 / N/A ms |
| `http` | 3299.8 MB/s (3155–3662) | N/A | N/A | 4668.3 MB/s (4542–4786) | N/A | N/A | 3.25 / N/A ms |
| `socks` | 3460.0 MB/s (3331–3802) | N/A | N/A | 4669.5 MB/s (4557–4802) | N/A | N/A | 3.58 / N/A ms |
| `shadowtls` | 1813.0 MB/s (1753–2005) | N/A | N/A | 2354.6 MB/s (2241–2490) | N/A | N/A | 3.51 / N/A ms |
| `shadowtls-ss2022` | 2135.1 MB/s (1867–2202) | N/A | N/A | 2505.0 MB/s (2301–2547) | N/A | N/A | 3.27 / N/A ms |
| `shadowtls-snell-v6` | 1559.8 MB/s (1532–1641) | N/A | N/A | 1957.1 MB/s (1894–2129) | N/A | N/A | 4.40 / N/A ms |
| `shadowtls-vless-plain` | 2244.1 MB/s (2238–2420) | N/A | N/A | 4748.1 MB/s (3497–4869) | N/A | N/A | 3.71 / N/A ms |
| `shadowtls-vmess` | 1339.6 MB/s (1155–1403) | N/A | N/A | 1867.9 MB/s (1820–1953) | N/A | N/A | 3.60 / N/A ms |
| `shadowtls-trojan` | 1925.8 MB/s (1773–2013) | N/A | N/A | 2338.3 MB/s (2217–2356) | N/A | N/A | 7.04 / N/A ms |
| `trusttunnel-h2` | 1234.9 MB/s (1110–1266) | N/A | N/A | 1728.3 MB/s (1607–1801) | N/A | N/A | 3.59 / N/A ms |
| `trusttunnel-h3` | 488.6 MB/s (454–509) | N/A | N/A | 793.9 MB/s (750–832) | N/A | N/A | 4.00 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1934.0 MB/s (1822–2082) | 867.8 MB/s (684–938) | +122.9% | 2362.8 MB/s (2107–2388) | 1511.8 MB/s (1440–1623) | +56.3% | 3.17 / 3.71 ms |
| `ss-chacha20` | 1019.2 MB/s (773–1046) | 620.2 MB/s (552–710) | +64.3% | 1134.7 MB/s (1100–1266) | 1030.5 MB/s (1015–1067) | +10.1% | 3.38 / 4.00 ms |
| `ss-2022` | 1963.4 MB/s (1938–2151) | 1338.0 MB/s (1255–1504) | +46.7% | 2378.8 MB/s (2322–2396) | 2045.1 MB/s (2007–2082) | +16.3% | 3.49 / 4.05 ms |
| `ss-2022-multi` | 2089.3 MB/s (1767–2182) | 1426.5 MB/s (1219–1461) | +46.5% | 2403.4 MB/s (2299–2494) | 2074.8 MB/s (1829–2120) | +15.8% | 3.64 / 4.25 ms |
| `vless-plain` | 3422.0 MB/s (2944–3575) | 1303.8 MB/s (1245–1322) | +162.5% | 4621.9 MB/s (4327–4790) | 3534.9 MB/s (3056–4187) | +30.8% | 3.82 / 4.21 ms |
| `vless-tls-vision` | 1817.8 MB/s (1644–1982) | 867.0 MB/s (811–885) | +109.7% | 2111.2 MB/s (1977–2228) | 1497.4 MB/s (1411–1541) | +41.0% | 5.14 / 11.09 ms |
| `vless-reality-vision` | 1667.0 MB/s (1432–1778) | 863.5 MB/s (813–909) | +93.1% | 2016.7 MB/s (1944–2174) | 1426.3 MB/s (1357–1600) | +41.4% | 6.12 / 10.98 ms |
| `trojan-tls` | 1798.1 MB/s (1745–1905) | 805.6 MB/s (790–900) | +123.2% | 2216.8 MB/s (2047–2351) | 1538.1 MB/s (1479–1578) | +44.1% | 5.79 / 11.52 ms |
| `hysteria2` | 561.9 MB/s (462–611) | 432.3 MB/s (392–437) | +30.0% | 577.8 MB/s (555–587) | 384.7 MB/s (377–407) | +50.2% | 3.56 / 3.93 ms |
| `snell-v6` | 1660.2 MB/s (1503–1714) | 698.6 MB/s (659–843) | +137.6% | 2074.0 MB/s (2039–2169) | 1442.8 MB/s (1283–1507) | +43.7% | 3.42 / 5.07 ms |
| `vmess` | 1342.2 MB/s (1161–1368) | 762.2 MB/s (685–812) | +76.1% | 1839.0 MB/s (1776–1976) | 1528.9 MB/s (1242–1597) | +20.3% | 3.40 / 4.64 ms |
| `anytls` | 1371.7 MB/s (838–1449) | 1197.8 MB/s (979–1272) | +14.5% | 1661.2 MB/s (1540–1777) | 1639.5 MB/s (1530–1681) | +1.3% | 3.42 / 7.17 ms |
| `tuic` | 454.6 MB/s (409–490) | 330.2 MB/s (319–346) | +37.7% | 473.6 MB/s (449–494) | 350.6 MB/s (338–355) | +35.1% | 3.18 / 4.28 ms |
| `naive` | 1265.8 MB/s (958–1339) | **FAIL** | timed out | 1294.1 MB/s (1235–1327) | **FAIL** | — | 3.36 / FAIL |
| `http` | 3299.8 MB/s (3155–3662) | 3350.1 MB/s (3262–3715) | -1.5% | 4668.3 MB/s (4542–4786) | 4397.1 MB/s (3184–4741) | +6.2% | 3.25 / 3.97 ms |
| `socks` | 3460.0 MB/s (3331–3802) | 3402.4 MB/s (3251–3645) | +1.7% | 4669.5 MB/s (4557–4802) | 3292.8 MB/s (2934–3830) | +41.8% | 3.58 / 4.34 ms |
| `shadowtls` | 1813.0 MB/s (1753–2005) | 480.3 MB/s (465–503) | +277.5% | 2354.6 MB/s (2241–2490) | 737.1 MB/s (712–742) | +219.4% | 3.51 / 25.54 ms |
| `shadowtls-ss2022` | 2135.1 MB/s (1867–2202) | 581.8 MB/s (546–596) | +267.0% | 2505.0 MB/s (2301–2547) | 793.4 MB/s (759–830) | +215.7% | 3.27 / 26.52 ms |
| `shadowtls-snell-v6` | 1559.8 MB/s (1532–1641) | 456.4 MB/s (442–484) | +241.8% | 1957.1 MB/s (1894–2129) | 688.1 MB/s (669–703) | +184.4% | 4.40 / 29.55 ms |
| `shadowtls-vless-plain` | 2244.1 MB/s (2238–2420) | 570.8 MB/s (526–586) | +293.2% | 4748.1 MB/s (3497–4869) | 814.0 MB/s (797–857) | +483.3% | 3.71 / 22.70 ms |
| `shadowtls-vmess` | 1339.6 MB/s (1155–1403) | 465.4 MB/s (453–472) | +187.8% | 1867.9 MB/s (1820–1953) | 707.7 MB/s (669–728) | +163.9% | 3.60 / 29.64 ms |
| `shadowtls-trojan` | 1925.8 MB/s (1773–2013) | 457.2 MB/s (453–495) | +321.2% | 2338.3 MB/s (2217–2356) | 696.4 MB/s (690–728) | +235.8% | 7.04 / 35.63 ms |
| `trusttunnel-h2` | 1234.9 MB/s (1110–1266) | N/A | N/A | 1728.3 MB/s (1607–1801) | N/A | N/A | 3.59 / N/A ms |
| `trusttunnel-h3` | 488.6 MB/s (454–509) | N/A | N/A | 793.9 MB/s (750–832) | N/A | N/A | 4.00 / N/A ms |
