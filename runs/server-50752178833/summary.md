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
| `ss-aes256` | **1807.5 MB/s (1756–2154)** | 550.3 MB/s (522–588) | +228.5% | **2480.0 MB/s (2171–2538)** | 1041.6 MB/s (1017–1121) | +138.1% | 3.55 / 5.07 ms |
| `ss-chacha20` | **1205.1 MB/s (994–1246)** | 536.1 MB/s (511–554) | +124.8% | **1371.6 MB/s (1297–1632)** | 876.7 MB/s (859–881) | +56.5% | 3.49 / 4.32 ms |
| `ss-2022` | **1838.4 MB/s (1838–2180)** | 1162.8 MB/s (1020–1253) | +58.1% | **2606.9 MB/s (2255–2769)** | 1571.1 MB/s (1476–1609) | +65.9% | 3.46 / 4.61 ms |
| `ss-2022-multi` | **2179.1 MB/s (1827–2210)** | 1090.1 MB/s (1038–1281) | +99.9% | **2636.2 MB/s (2419–2721)** | 1683.7 MB/s (1483–1817) | +56.6% | 3.66 / 3.47 ms |
| `vless-plain` | **3912.6 MB/s (3649–4402)** | 2534.7 MB/s (2332–2575) | +54.4% | **4853.5 MB/s (4598–5010)** | 3544.1 MB/s (3242–3820) | +36.9% | 3.58 / 3.64 ms |
| `vless-tls-vision` | **1659.5 MB/s (1595–1747)** | 709.8 MB/s (670–756) | +133.8% | **2405.1 MB/s (2152–2472)** | 1057.3 MB/s (954–1202) | +127.5% | 7.04 / 16.45 ms |
| `vless-reality-vision` | **1722.1 MB/s (1655–1933)** | 709.1 MB/s (671–737) | +142.8% | **2248.6 MB/s (2072–2264)** | 1070.0 MB/s (1044–1106) | +110.1% | 9.43 / 26.97 ms |
| `trojan-tls` | **1914.8 MB/s (1832–1970)** | 777.3 MB/s (686–814) | +146.3% | **2517.6 MB/s (2394–2611)** | 1229.6 MB/s (1162–1249) | +104.8% | 7.97 / 15.98 ms |
| `hysteria2` | **539.8 MB/s (449–576)** | 393.0 MB/s (388–400) | +37.4% | **539.0 MB/s (519–559)** | 380.7 MB/s (372–406) | +41.6% | 3.17 / 4.47 ms |
| `snell-v6` | **1524.8 MB/s (1508–1541)** | 457.9 MB/s (440–488) | +233.0% | **2215.9 MB/s (2080–2343)** | 915.9 MB/s (823–957) | +141.9% | 3.56 / 4.87 ms |
| `vmess` | **1135.8 MB/s (1019–1489)** | 594.7 MB/s (569–608) | +91.0% | **1962.8 MB/s (1918–2051)** | 1059.3 MB/s (993–1110) | +85.3% | 3.73 / 5.29 ms |
| `anytls` | **1458.6 MB/s (904–2219)** | 770.0 MB/s (715–844) | +89.4% | **2036.7 MB/s (1736–2141)** | 1305.0 MB/s (1295–1393) | +56.1% | 3.91 / 8.59 ms |
| `tuic` | **423.4 MB/s (388–452)** | 382.6 MB/s (372–421) | +10.7% | **464.7 MB/s (440–469)** | 406.9 MB/s (390–415) | +14.2% | 3.80 / 4.34 ms |
| `naive` | **1330.5 MB/s (1130–1355)** | 458.2 MB/s (428–461) | +190.4% | **1300.6 MB/s (1209–1434)** | 574.9 MB/s (542–717) | +126.2% | 3.10 / 8.21 ms |
| `http` | **4313.1 MB/s (4158–4330)** | 4025.6 MB/s (3902–4193) | +7.1% | **4870.4 MB/s (4431–5139)** | 4749.7 MB/s (4652–4996) | +2.5% | 3.07 / 4.18 ms |
| `socks` | **4356.6 MB/s (4059–4371)** | 4019.9 MB/s (2390–4167) | +8.4% | **5121.6 MB/s (4674–5127)** | 4634.1 MB/s (4502–4796) | +10.5% | 4.75 / 4.70 ms |
| `shadowtls` | **1952.2 MB/s (1840–2078)** | 333.2 MB/s (318–339) | +485.9% | **2522.6 MB/s (2369–2679)** | 565.1 MB/s (543–573) | +346.4% | 3.46 / 25.46 ms |
| `shadowtls-ss2022` | **1625.7 MB/s (1448–2031)** | 442.5 MB/s (419–471) | +267.3% | **2579.0 MB/s (2509–2757)** | 784.3 MB/s (751–838) | +228.8% | 3.27 / 23.44 ms |
| `shadowtls-snell-v6` | **1533.1 MB/s (1520–1545)** | 370.3 MB/s (356–391) | +314.0% | **2357.9 MB/s (2266–2395)** | 657.5 MB/s (610–682) | +258.6% | 4.30 / 27.08 ms |
| `shadowtls-vless-plain` | **4127.0 MB/s (4060–4227)** | 555.1 MB/s (536–574) | +643.4% | **4797.7 MB/s (1444–5186)** | 980.9 MB/s (932–1049) | +389.1% | 3.05 / 28.01 ms |
| `shadowtls-vmess` | **1363.0 MB/s (1209–1464)** | 360.8 MB/s (336–381) | +277.8% | **1941.5 MB/s (1910–1980)** | 620.6 MB/s (541–635) | +212.8% | 3.45 / 27.85 ms |
| `shadowtls-trojan` | **1758.6 MB/s (1721–1778)** | 417.7 MB/s (399–435) | +321.0% | **2472.9 MB/s (2374–2593)** | 676.5 MB/s (651–716) | +265.5% | 6.72 / 33.55 ms |
| `trusttunnel-h2` | **1000.0 MB/s (965–1077)** | - | - | **1659.1 MB/s (1647–1720)** | - | - | 3.07 / - ms |
| `trusttunnel-h3` | **444.0 MB/s (432–499)** | - | - | **818.6 MB/s (807–847)** | - | - | 3.70 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1807.5 MB/s (1756–2154) | 930.0 MB/s (921–1064) | +94.4% | 2480.0 MB/s (2171–2538) | 1898.9 MB/s (1827–1936) | +30.6% |
| `ss-chacha20` | 1205.1 MB/s (994–1246) | 721.1 MB/s (594–776) | +67.1% | 1371.6 MB/s (1297–1632) | 1320.5 MB/s (1295–1362) | +3.9% |
| `ss-2022` | 1838.4 MB/s (1838–2180) | 1259.0 MB/s (1176–1326) | +46.0% | 2606.9 MB/s (2255–2769) | 2260.1 MB/s (2196–2336) | +15.3% |
| `ss-2022-multi` | 2179.1 MB/s (1827–2210) | N/A | N/A | 2636.2 MB/s (2419–2721) | N/A | N/A |
| `vless-plain` | 3912.6 MB/s (3649–4402) | 2787.9 MB/s (2458–3057) | +40.3% | 4853.5 MB/s (4598–5010) | 4025.7 MB/s (3941–4251) | +20.6% |
| `vless-tls-vision` | 1659.5 MB/s (1595–1747) | 1290.7 MB/s (1234–1360) | +28.6% | 2405.1 MB/s (2152–2472) | 2145.9 MB/s (2046–2177) | +12.1% |
| `vless-reality-vision` | 1722.1 MB/s (1655–1933) | 1213.2 MB/s (984–1226) | +41.9% | 2248.6 MB/s (2072–2264) | 1853.8 MB/s (1811–1966) | +21.3% |
| `trojan-tls` | 1914.8 MB/s (1832–1970) | 1454.5 MB/s (1343–1569) | +31.7% | 2517.6 MB/s (2394–2611) | 2251.3 MB/s (2178–2317) | +11.8% |
| `hysteria2` | 539.8 MB/s (449–576) | 409.9 MB/s (368–431) | +31.7% | 539.0 MB/s (519–559) | 466.4 MB/s (462–479) | +15.6% |
| `snell-v6` | 1524.8 MB/s (1508–1541) | 986.9 MB/s (877–1023) | +54.5% | 2215.9 MB/s (2080–2343) | 1875.3 MB/s (1814–1898) | +18.2% |
| `vmess` | 1135.8 MB/s (1019–1489) | N/A | N/A | 1962.8 MB/s (1918–2051) | N/A | N/A |
| `anytls` | 1458.6 MB/s (904–2219) | N/A | N/A | 2036.7 MB/s (1736–2141) | N/A | N/A |
| `tuic` | 423.4 MB/s (388–452) | N/A | N/A | 464.7 MB/s (440–469) | N/A | N/A |
| `naive` | 1330.5 MB/s (1130–1355) | N/A | N/A | 1300.6 MB/s (1209–1434) | N/A | N/A |
| `http` | 4313.1 MB/s (4158–4330) | N/A | N/A | 4870.4 MB/s (4431–5139) | N/A | N/A |
| `socks` | 4356.6 MB/s (4059–4371) | N/A | N/A | 5121.6 MB/s (4674–5127) | N/A | N/A |
| `shadowtls` | 1952.2 MB/s (1840–2078) | N/A | N/A | 2522.6 MB/s (2369–2679) | N/A | N/A |
| `shadowtls-ss2022` | 1625.7 MB/s (1448–2031) | N/A | N/A | 2579.0 MB/s (2509–2757) | N/A | N/A |
| `shadowtls-snell-v6` | 1533.1 MB/s (1520–1545) | N/A | N/A | 2357.9 MB/s (2266–2395) | N/A | N/A |
| `shadowtls-vless-plain` | 4127.0 MB/s (4060–4227) | N/A | N/A | 4797.7 MB/s (1444–5186) | N/A | N/A |
| `shadowtls-vmess` | 1363.0 MB/s (1209–1464) | N/A | N/A | 1941.5 MB/s (1910–1980) | N/A | N/A |
| `shadowtls-trojan` | 1758.6 MB/s (1721–1778) | N/A | N/A | 2472.9 MB/s (2374–2593) | N/A | N/A |
| `trusttunnel-h2` | 1000.0 MB/s (965–1077) | N/A | N/A | 1659.1 MB/s (1647–1720) | N/A | N/A |
| `trusttunnel-h3` | 444.0 MB/s (432–499) | N/A | N/A | 818.6 MB/s (807–847) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1000.0 MB/s (965–1077) | 441.9 MB/s (438–471) | +126.3% | 1659.1 MB/s (1647–1720) | 583.3 MB/s (544–601) | +184.4% | 3.07 / 3.57 ms | 0.656 / 3.219 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1807.5 MB/s (1756–2154) | 1238.6 MB/s (1181–1291) | +45.9% | 2480.0 MB/s (2171–2538) | 2008.9 MB/s (1978–2140) | +23.5% | 3.55 / 4.62 ms |
| `ss-chacha20` | 1205.1 MB/s (994–1246) | 910.8 MB/s (799–982) | +32.3% | 1371.6 MB/s (1297–1632) | 1366.7 MB/s (1337–1404) | +0.4% | 3.49 / 3.36 ms |
| `ss-2022` | 1838.4 MB/s (1838–2180) | 1587.5 MB/s (1428–1605) | +15.8% | 2606.9 MB/s (2255–2769) | 2476.8 MB/s (2456–2531) | +5.3% | 3.46 / 4.02 ms |
| `ss-2022-multi` | 2179.1 MB/s (1827–2210) | 1596.7 MB/s (1511–1601) | +36.5% | 2636.2 MB/s (2419–2721) | 2481.1 MB/s (2328–2581) | +6.3% | 3.66 / 3.65 ms |
| `vless-plain` | 3912.6 MB/s (3649–4402) | 1974.6 MB/s (1906–2128) | +98.1% | 4853.5 MB/s (4598–5010) | 3246.2 MB/s (3112–3443) | +49.5% | 3.58 / 4.23 ms |
| `vless-tls-vision` | 1659.5 MB/s (1595–1747) | 1194.8 MB/s (1107–1241) | +38.9% | 2405.1 MB/s (2152–2472) | 1910.4 MB/s (1878–1999) | +25.9% | 7.04 / 8.37 ms |
| `vless-reality-vision` | 1722.1 MB/s (1655–1933) | N/A | N/A | 2248.6 MB/s (2072–2264) | N/A | N/A | 9.43 / N/A ms |
| `trojan-tls` | 1914.8 MB/s (1832–1970) | 1537.0 MB/s (1494–1576) | +24.6% | 2517.6 MB/s (2394–2611) | 2127.7 MB/s (1985–2279) | +18.3% | 7.97 / 5.41 ms |
| `hysteria2` | 539.8 MB/s (449–576) | 513.9 MB/s (471–549) | +5.0% | 539.0 MB/s (519–559) | 499.1 MB/s (488–528) | +8.0% | 3.17 / 3.38 ms |
| `snell-v6` | 1524.8 MB/s (1508–1541) | 1288.2 MB/s (1200–1383) | +18.4% | 2215.9 MB/s (2080–2343) | 1929.6 MB/s (1855–1959) | +14.8% | 3.56 / 3.56 ms |
| `vmess` | 1135.8 MB/s (1019–1489) | N/A | N/A | 1962.8 MB/s (1918–2051) | N/A | N/A | 3.73 / N/A ms |
| `anytls` | 1458.6 MB/s (904–2219) | N/A | N/A | 2036.7 MB/s (1736–2141) | N/A | N/A | 3.91 / N/A ms |
| `tuic` | 423.4 MB/s (388–452) | N/A | N/A | 464.7 MB/s (440–469) | N/A | N/A | 3.80 / N/A ms |
| `naive` | 1330.5 MB/s (1130–1355) | N/A | N/A | 1300.6 MB/s (1209–1434) | N/A | N/A | 3.10 / N/A ms |
| `http` | 4313.1 MB/s (4158–4330) | N/A | N/A | 4870.4 MB/s (4431–5139) | N/A | N/A | 3.07 / N/A ms |
| `socks` | 4356.6 MB/s (4059–4371) | N/A | N/A | 5121.6 MB/s (4674–5127) | N/A | N/A | 4.75 / N/A ms |
| `shadowtls` | 1952.2 MB/s (1840–2078) | N/A | N/A | 2522.6 MB/s (2369–2679) | N/A | N/A | 3.46 / N/A ms |
| `shadowtls-ss2022` | 1625.7 MB/s (1448–2031) | N/A | N/A | 2579.0 MB/s (2509–2757) | N/A | N/A | 3.27 / N/A ms |
| `shadowtls-snell-v6` | 1533.1 MB/s (1520–1545) | N/A | N/A | 2357.9 MB/s (2266–2395) | N/A | N/A | 4.30 / N/A ms |
| `shadowtls-vless-plain` | 4127.0 MB/s (4060–4227) | N/A | N/A | 4797.7 MB/s (1444–5186) | N/A | N/A | 3.05 / N/A ms |
| `shadowtls-vmess` | 1363.0 MB/s (1209–1464) | N/A | N/A | 1941.5 MB/s (1910–1980) | N/A | N/A | 3.45 / N/A ms |
| `shadowtls-trojan` | 1758.6 MB/s (1721–1778) | N/A | N/A | 2472.9 MB/s (2374–2593) | N/A | N/A | 6.72 / N/A ms |
| `trusttunnel-h2` | 1000.0 MB/s (965–1077) | N/A | N/A | 1659.1 MB/s (1647–1720) | N/A | N/A | 3.07 / N/A ms |
| `trusttunnel-h3` | 444.0 MB/s (432–499) | N/A | N/A | 818.6 MB/s (807–847) | N/A | N/A | 3.70 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1807.5 MB/s (1756–2154) | 691.6 MB/s (646–730) | +161.3% | 2480.0 MB/s (2171–2538) | 1368.7 MB/s (1320–1461) | +81.2% | 3.55 / 4.21 ms |
| `ss-chacha20` | 1205.1 MB/s (994–1246) | 607.3 MB/s (569–682) | +98.4% | 1371.6 MB/s (1297–1632) | 1105.0 MB/s (1063–1129) | +24.1% | 3.49 / 3.58 ms |
| `ss-2022` | 1838.4 MB/s (1838–2180) | 1135.5 MB/s (1098–1168) | +61.9% | 2606.9 MB/s (2255–2769) | 1990.9 MB/s (1513–2053) | +30.9% | 3.46 / 3.85 ms |
| `ss-2022-multi` | 2179.1 MB/s (1827–2210) | 1222.0 MB/s (1143–1323) | +78.3% | 2636.2 MB/s (2419–2721) | 2005.2 MB/s (1824–2040) | +31.5% | 3.66 / 3.37 ms |
| `vless-plain` | 3912.6 MB/s (3649–4402) | 4010.8 MB/s (3866–4058) | -2.4% | 4853.5 MB/s (4598–5010) | 4835.1 MB/s (4539–4965) | +0.4% | 3.58 / 4.34 ms |
| `vless-tls-vision` | 1659.5 MB/s (1595–1747) | 749.2 MB/s (695–764) | +121.5% | 2405.1 MB/s (2152–2472) | 1465.2 MB/s (1365–1559) | +64.1% | 7.04 / 8.57 ms |
| `vless-reality-vision` | 1722.1 MB/s (1655–1933) | N/A | N/A | 2248.6 MB/s (2072–2264) | N/A | N/A | 9.43 / N/A ms |
| `trojan-tls` | 1914.8 MB/s (1832–1970) | 780.6 MB/s (745–789) | +145.3% | 2517.6 MB/s (2394–2611) | 1430.1 MB/s (1412–1499) | +76.0% | 7.97 / 8.24 ms |
| `hysteria2` | 539.8 MB/s (449–576) | 409.0 MB/s (383–425) | +32.0% | 539.0 MB/s (519–559) | 371.9 MB/s (355–388) | +44.9% | 3.17 / 3.40 ms |
| `snell-v6` | 1524.8 MB/s (1508–1541) | 634.5 MB/s (560–680) | +140.3% | 2215.9 MB/s (2080–2343) | 1264.3 MB/s (1165–1304) | +75.3% | 3.56 / 4.46 ms |
| `vmess` | 1135.8 MB/s (1019–1489) | 566.5 MB/s (541–645) | +100.5% | 1962.8 MB/s (1918–2051) | 1276.7 MB/s (1079–1347) | +53.7% | 3.73 / 4.96 ms |
| `anytls` | 1458.6 MB/s (904–2219) | 1228.4 MB/s (1142–1277) | +18.7% | 2036.7 MB/s (1736–2141) | 1673.3 MB/s (1589–1698) | +21.7% | 3.91 / 7.23 ms |
| `tuic` | 423.4 MB/s (388–452) | 310.4 MB/s (309–316) | +36.4% | 464.7 MB/s (440–469) | 323.0 MB/s (318–329) | +43.9% | 3.80 / 3.52 ms |
| `naive` | 1330.5 MB/s (1130–1355) | N/A | N/A | 1300.6 MB/s (1209–1434) | N/A | N/A | 3.10 / N/A ms |
| `http` | 4313.1 MB/s (4158–4330) | 4045.0 MB/s (3938–4328) | +6.6% | 4870.4 MB/s (4431–5139) | 4466.2 MB/s (2526–4845) | +9.0% | 3.07 / 3.83 ms |
| `socks` | 4356.6 MB/s (4059–4371) | 4164.3 MB/s (4049–4254) | +4.6% | 5121.6 MB/s (4674–5127) | 2416.7 MB/s (2042–2499) | +111.9% | 4.75 / 3.98 ms |
| `shadowtls` | 1952.2 MB/s (1840–2078) | 468.9 MB/s (449–473) | +316.3% | 2522.6 MB/s (2369–2679) | 788.1 MB/s (731–821) | +220.1% | 3.46 / 23.84 ms |
| `shadowtls-ss2022` | 1625.7 MB/s (1448–2031) | 604.5 MB/s (572–635) | +168.9% | 2579.0 MB/s (2509–2757) | 913.2 MB/s (898–928) | +182.4% | 3.27 / 22.91 ms |
| `shadowtls-snell-v6` | 1533.1 MB/s (1520–1545) | 456.8 MB/s (439–469) | +235.6% | 2357.9 MB/s (2266–2395) | 755.5 MB/s (721–762) | +212.1% | 4.30 / 24.45 ms |
| `shadowtls-vless-plain` | 4127.0 MB/s (4060–4227) | 546.2 MB/s (521–550) | +655.6% | 4797.7 MB/s (1444–5186) | 903.3 MB/s (893–913) | +431.1% | 3.05 / 23.70 ms |
| `shadowtls-vmess` | 1363.0 MB/s (1209–1464) | 456.2 MB/s (452–472) | +198.8% | 1941.5 MB/s (1910–1980) | 735.2 MB/s (711–758) | +164.1% | 3.45 / 26.18 ms |
| `shadowtls-trojan` | 1758.6 MB/s (1721–1778) | 459.8 MB/s (455–470) | +282.5% | 2472.9 MB/s (2374–2593) | 769.8 MB/s (735–795) | +221.2% | 6.72 / 33.34 ms |
| `trusttunnel-h2` | 1000.0 MB/s (965–1077) | N/A | N/A | 1659.1 MB/s (1647–1720) | N/A | N/A | 3.07 / N/A ms |
| `trusttunnel-h3` | 444.0 MB/s (432–499) | N/A | N/A | 818.6 MB/s (807–847) | N/A | N/A | 3.70 / N/A ms |
