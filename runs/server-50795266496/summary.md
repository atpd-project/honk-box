## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **1478.2 MB/s (1214–1517)** | 406.8 MB/s (404–438) | +263.4% | **1859.5 MB/s (1600–1911)** | 805.1 MB/s (789–838) | +131.0% | 5.08 / 7.32 ms |
| `ss-chacha20` | **898.5 MB/s (806–991)** | 415.6 MB/s (370–459) | +116.2% | **1207.1 MB/s (1162–1359)** | 742.0 MB/s (704–744) | +62.7% | 4.55 / 6.05 ms |
| `ss-2022` | **1485.3 MB/s (1354–1561)** | 859.1 MB/s (821–877) | +72.9% | **1946.1 MB/s (1806–2015)** | 1111.4 MB/s (994–1142) | +75.1% | 5.50 / 6.19 ms |
| `ss-2022-multi` | **1452.8 MB/s (1347–1523)** | 910.8 MB/s (883–971) | +59.5% | **1917.2 MB/s (1803–2165)** | 1349.1 MB/s (1242–1436) | +42.1% | 3.98 / 8.85 ms |
| `vless-plain` | **3311.9 MB/s (2959–3507)** | 2036.6 MB/s (1952–2123) | +62.6% | **3905.2 MB/s (3733–4040)** | 2836.3 MB/s (2703–2958) | +37.7% | 4.95 / 6.96 ms |
| `vless-tls-vision` | **1282.7 MB/s (1247–1329)** | 524.4 MB/s (514–570) | +144.6% | **1797.7 MB/s (1692–1846)** | 837.7 MB/s (775–872) | +114.6% | 9.29 / 14.60 ms |
| `vless-reality-vision` | **1292.2 MB/s (1243–1320)** | 527.6 MB/s (481–546) | +144.9% | **1783.4 MB/s (1710–1848)** | 774.4 MB/s (755–860) | +130.3% | 12.11 / 35.99 ms |
| `trojan-tls` | **1438.8 MB/s (1310–1503)** | 564.6 MB/s (535–576) | +154.8% | **1973.5 MB/s (1820–2063)** | 891.3 MB/s (845–930) | +121.4% | 11.94 / 13.36 ms |
| `hysteria2` | **356.9 MB/s (317–380)** | 274.7 MB/s (264–283) | +29.9% | **368.1 MB/s (347–388)** | 270.5 MB/s (266–276) | +36.1% | 4.46 / 5.48 ms |
| `snell-v6` | **1020.5 MB/s (1018–1035)** | 400.7 MB/s (313–416) | +154.7% | **1759.1 MB/s (1725–1827)** | 675.3 MB/s (659–752) | +160.5% | 4.31 / 8.20 ms |
| `vmess` | **900.1 MB/s (792–1125)** | 491.7 MB/s (457–557) | +83.1% | **1510.2 MB/s (1454–1574)** | 845.4 MB/s (791–868) | +78.6% | 4.87 / 8.51 ms |
| `anytls` | **1030.9 MB/s (777–1308)** | 603.8 MB/s (522–631) | +70.7% | **1663.6 MB/s (1517–1723)** | 990.2 MB/s (830–1050) | +68.0% | 4.31 / 7.09 ms |
| `tuic` | **288.9 MB/s (269–301)** | 267.5 MB/s (258–271) | +8.0% | **324.6 MB/s (322–331)** | 273.0 MB/s (256–280) | +18.9% | 4.41 / 4.84 ms |
| `naive` | **974.4 MB/s (785–984)** | 298.0 MB/s (287–299) | +226.9% | **903.1 MB/s (824–938)** | 377.9 MB/s (370–386) | +139.0% | 4.35 / 6.66 ms |
| `http` | **3149.6 MB/s (3090–3470)** | 3211.6 MB/s (3095–3485) | -1.9% | **3805.5 MB/s (3364–4163)** | 3675.1 MB/s (3563–3765) | +3.5% | 4.30 / 9.33 ms |
| `socks` | **3213.4 MB/s (3137–3592)** | 3128.0 MB/s (3059–3396) | +2.7% | **3855.3 MB/s (3731–4190)** | 3725.3 MB/s (3133–3791) | +3.5% | 4.84 / 6.56 ms |
| `shadowtls` | **1342.9 MB/s (1256–1548)** | 261.1 MB/s (237–277) | +414.3% | **1957.7 MB/s (1829–2017)** | 431.8 MB/s (413–454) | +353.4% | 5.34 / 33.78 ms |
| `shadowtls-ss2022` | **1483.1 MB/s (1318–1528)** | 383.2 MB/s (334–401) | +287.0% | **2004.3 MB/s (1753–2101)** | 631.9 MB/s (585–653) | +217.2% | 4.05 / 31.95 ms |
| `shadowtls-snell-v6` | **1184.4 MB/s (1083–1257)** | 296.2 MB/s (277–315) | +299.9% | **1766.1 MB/s (1651–1835)** | 497.2 MB/s (468–527) | +255.2% | 5.07 / 39.03 ms |
| `shadowtls-vless-plain` | **573.7 MB/s (528–772)** | 445.6 MB/s (428–466) | +28.8% | **2397.7 MB/s (2224–3854)** | 750.1 MB/s (712–821) | +219.6% | 4.35 / 34.11 ms |
| `shadowtls-vmess` | **1062.3 MB/s (1023–1127)** | 265.0 MB/s (248–292) | +300.8% | **1427.7 MB/s (1380–1500)** | 459.4 MB/s (448–481) | +210.8% | 4.38 / 39.58 ms |
| `shadowtls-trojan` | **1349.6 MB/s (934–1388)** | 326.6 MB/s (313–339) | +313.3% | **1942.3 MB/s (1849–2030)** | 538.5 MB/s (528–550) | +260.7% | 8.90 / 37.71 ms |
| `trusttunnel-h2` | **814.3 MB/s (752–859)** | - | - | **1299.4 MB/s (1234–1317)** | - | - | 4.16 / - ms |
| `trusttunnel-h3` | **306.5 MB/s (301–326)** | - | - | **603.7 MB/s (591–622)** | - | - | 5.05 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1478.2 MB/s (1214–1517) | 583.0 MB/s (485–781) | +153.5% | 1859.5 MB/s (1600–1911) | 1322.3 MB/s (1220–1345) | +40.6% |
| `ss-chacha20` | 898.5 MB/s (806–991) | 587.2 MB/s (476–695) | +53.0% | 1207.1 MB/s (1162–1359) | 1068.7 MB/s (1009–1134) | +13.0% |
| `ss-2022` | 1485.3 MB/s (1354–1561) | 1012.3 MB/s (878–1028) | +46.7% | 1946.1 MB/s (1806–2015) | 1570.6 MB/s (1563–1598) | +23.9% |
| `ss-2022-multi` | 1452.8 MB/s (1347–1523) | N/A | N/A | 1917.2 MB/s (1803–2165) | N/A | N/A |
| `vless-plain` | 3311.9 MB/s (2959–3507) | 2000.9 MB/s (1854–2179) | +65.5% | 3905.2 MB/s (3733–4040) | 3201.7 MB/s (3158–3346) | +22.0% |
| `vless-tls-vision` | 1282.7 MB/s (1247–1329) | 709.4 MB/s (703–996) | +80.8% | 1797.7 MB/s (1692–1846) | 1380.1 MB/s (1323–1496) | +30.3% |
| `vless-reality-vision` | 1292.2 MB/s (1243–1320) | 711.2 MB/s (631–726) | +81.7% | 1783.4 MB/s (1710–1848) | 1262.8 MB/s (1220–1287) | +41.2% |
| `trojan-tls` | 1438.8 MB/s (1310–1503) | 1036.8 MB/s (988–1074) | +38.8% | 1973.5 MB/s (1820–2063) | 1533.8 MB/s (1427–1631) | +28.7% |
| `hysteria2` | 356.9 MB/s (317–380) | N/A | N/A | 368.1 MB/s (347–388) | N/A | N/A |
| `snell-v6` | 1020.5 MB/s (1018–1035) | 872.9 MB/s (812–891) | +16.9% | 1759.1 MB/s (1725–1827) | 1309.2 MB/s (1292–1321) | +34.4% |
| `vmess` | 900.1 MB/s (792–1125) | N/A | N/A | 1510.2 MB/s (1454–1574) | N/A | N/A |
| `anytls` | 1030.9 MB/s (777–1308) | N/A | N/A | 1663.6 MB/s (1517–1723) | N/A | N/A |
| `tuic` | 288.9 MB/s (269–301) | N/A | N/A | 324.6 MB/s (322–331) | N/A | N/A |
| `naive` | 974.4 MB/s (785–984) | N/A | N/A | 903.1 MB/s (824–938) | N/A | N/A |
| `http` | 3149.6 MB/s (3090–3470) | N/A | N/A | 3805.5 MB/s (3364–4163) | N/A | N/A |
| `socks` | 3213.4 MB/s (3137–3592) | N/A | N/A | 3855.3 MB/s (3731–4190) | N/A | N/A |
| `shadowtls` | 1342.9 MB/s (1256–1548) | N/A | N/A | 1957.7 MB/s (1829–2017) | N/A | N/A |
| `shadowtls-ss2022` | 1483.1 MB/s (1318–1528) | N/A | N/A | 2004.3 MB/s (1753–2101) | N/A | N/A |
| `shadowtls-snell-v6` | 1184.4 MB/s (1083–1257) | N/A | N/A | 1766.1 MB/s (1651–1835) | N/A | N/A |
| `shadowtls-vless-plain` | 573.7 MB/s (528–772) | N/A | N/A | 2397.7 MB/s (2224–3854) | N/A | N/A |
| `shadowtls-vmess` | 1062.3 MB/s (1023–1127) | N/A | N/A | 1427.7 MB/s (1380–1500) | N/A | N/A |
| `shadowtls-trojan` | 1349.6 MB/s (934–1388) | N/A | N/A | 1942.3 MB/s (1849–2030) | N/A | N/A |
| `trusttunnel-h2` | 814.3 MB/s (752–859) | N/A | N/A | 1299.4 MB/s (1234–1317) | N/A | N/A |
| `trusttunnel-h3` | 306.5 MB/s (301–326) | N/A | N/A | 603.7 MB/s (591–622) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 814.3 MB/s (752–859) | 328.2 MB/s (295–349) | +148.1% | 1299.4 MB/s (1234–1317) | 414.6 MB/s (396–432) | +213.4% | 4.16 / 4.91 ms | 0.906 / 4.656 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1478.2 MB/s (1214–1517) | 900.3 MB/s (805–1026) | +64.2% | 1859.5 MB/s (1600–1911) | 1419.9 MB/s (1370–1453) | +31.0% | 5.08 / 4.89 ms |
| `ss-chacha20` | 898.5 MB/s (806–991) | 746.0 MB/s (684–755) | +20.4% | 1207.1 MB/s (1162–1359) | 1111.2 MB/s (1055–1171) | +8.6% | 4.55 / 5.59 ms |
| `ss-2022` | 1485.3 MB/s (1354–1561) | 1018.6 MB/s (931–1049) | +45.8% | 1946.1 MB/s (1806–2015) | 1655.0 MB/s (1629–1680) | +17.6% | 5.50 / 4.76 ms |
| `ss-2022-multi` | 1452.8 MB/s (1347–1523) | 1199.1 MB/s (1170–1251) | +21.2% | 1917.2 MB/s (1803–2165) | 1656.9 MB/s (1620–1712) | +15.7% | 3.98 / 4.78 ms |
| `vless-plain` | 3311.9 MB/s (2959–3507) | 1528.9 MB/s (1504–1540) | +116.6% | 3905.2 MB/s (3733–4040) | 2586.8 MB/s (2493–2619) | +51.0% | 4.95 / 3.71 ms |
| `vless-tls-vision` | 1282.7 MB/s (1247–1329) | 830.0 MB/s (750–889) | +54.5% | 1797.7 MB/s (1692–1846) | 1358.3 MB/s (1342–1393) | +32.3% | 9.29 / 8.24 ms |
| `vless-reality-vision` | 1292.2 MB/s (1243–1320) | N/A | N/A | 1783.4 MB/s (1710–1848) | N/A | N/A | 12.11 / N/A ms |
| `trojan-tls` | 1438.8 MB/s (1310–1503) | 1026.8 MB/s (986–1048) | +40.1% | 1973.5 MB/s (1820–2063) | 1504.5 MB/s (1502–1566) | +31.2% | 11.94 / 10.02 ms |
| `hysteria2` | 356.9 MB/s (317–380) | 366.5 MB/s (343–389) | -2.6% | 368.1 MB/s (347–388) | 359.6 MB/s (355–401) | +2.4% | 4.46 / 4.97 ms |
| `snell-v6` | 1020.5 MB/s (1018–1035) | 774.3 MB/s (761–785) | +31.8% | 1759.1 MB/s (1725–1827) | 1339.4 MB/s (1332–1371) | +31.3% | 4.31 / 5.19 ms |
| `vmess` | 900.1 MB/s (792–1125) | N/A | N/A | 1510.2 MB/s (1454–1574) | N/A | N/A | 4.87 / N/A ms |
| `anytls` | 1030.9 MB/s (777–1308) | N/A | N/A | 1663.6 MB/s (1517–1723) | N/A | N/A | 4.31 / N/A ms |
| `tuic` | 288.9 MB/s (269–301) | N/A | N/A | 324.6 MB/s (322–331) | N/A | N/A | 4.41 / N/A ms |
| `naive` | 974.4 MB/s (785–984) | N/A | N/A | 903.1 MB/s (824–938) | N/A | N/A | 4.35 / N/A ms |
| `http` | 3149.6 MB/s (3090–3470) | N/A | N/A | 3805.5 MB/s (3364–4163) | N/A | N/A | 4.30 / N/A ms |
| `socks` | 3213.4 MB/s (3137–3592) | N/A | N/A | 3855.3 MB/s (3731–4190) | N/A | N/A | 4.84 / N/A ms |
| `shadowtls` | 1342.9 MB/s (1256–1548) | N/A | N/A | 1957.7 MB/s (1829–2017) | N/A | N/A | 5.34 / N/A ms |
| `shadowtls-ss2022` | 1483.1 MB/s (1318–1528) | N/A | N/A | 2004.3 MB/s (1753–2101) | N/A | N/A | 4.05 / N/A ms |
| `shadowtls-snell-v6` | 1184.4 MB/s (1083–1257) | N/A | N/A | 1766.1 MB/s (1651–1835) | N/A | N/A | 5.07 / N/A ms |
| `shadowtls-vless-plain` | 573.7 MB/s (528–772) | N/A | N/A | 2397.7 MB/s (2224–3854) | N/A | N/A | 4.35 / N/A ms |
| `shadowtls-vmess` | 1062.3 MB/s (1023–1127) | N/A | N/A | 1427.7 MB/s (1380–1500) | N/A | N/A | 4.38 / N/A ms |
| `shadowtls-trojan` | 1349.6 MB/s (934–1388) | N/A | N/A | 1942.3 MB/s (1849–2030) | N/A | N/A | 8.90 / N/A ms |
| `trusttunnel-h2` | 814.3 MB/s (752–859) | N/A | N/A | 1299.4 MB/s (1234–1317) | N/A | N/A | 4.16 / N/A ms |
| `trusttunnel-h3` | 306.5 MB/s (301–326) | N/A | N/A | 603.7 MB/s (591–622) | N/A | N/A | 5.05 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1478.2 MB/s (1214–1517) | 567.7 MB/s (424–579) | +160.4% | 1859.5 MB/s (1600–1911) | 1072.6 MB/s (1002–1098) | +73.4% | 5.08 / 5.09 ms |
| `ss-chacha20` | 898.5 MB/s (806–991) | 452.0 MB/s (406–545) | +98.8% | 1207.1 MB/s (1162–1359) | 887.0 MB/s (866–935) | +36.1% | 4.55 / 6.65 ms |
| `ss-2022` | 1485.3 MB/s (1354–1561) | 946.2 MB/s (914–1074) | +57.0% | 1946.1 MB/s (1806–2015) | 1593.8 MB/s (1469–1642) | +22.1% | 5.50 / 5.32 ms |
| `ss-2022-multi` | 1452.8 MB/s (1347–1523) | 955.1 MB/s (853–1031) | +52.1% | 1917.2 MB/s (1803–2165) | 1591.2 MB/s (1389–1666) | +20.5% | 3.98 / 5.32 ms |
| `vless-plain` | 3311.9 MB/s (2959–3507) | 3202.5 MB/s (3091–3494) | +3.4% | 3905.2 MB/s (3733–4040) | 3733.5 MB/s (3341–3848) | +4.6% | 4.95 / 4.95 ms |
| `vless-tls-vision` | 1282.7 MB/s (1247–1329) | 525.5 MB/s (500–602) | +144.1% | 1797.7 MB/s (1692–1846) | 1069.1 MB/s (999–1152) | +68.1% | 9.29 / 11.86 ms |
| `vless-reality-vision` | 1292.2 MB/s (1243–1320) | N/A | N/A | 1783.4 MB/s (1710–1848) | N/A | N/A | 12.11 / N/A ms |
| `trojan-tls` | 1438.8 MB/s (1310–1503) | 515.3 MB/s (486–636) | +179.2% | 1973.5 MB/s (1820–2063) | 1070.2 MB/s (919–1187) | +84.4% | 11.94 / 13.55 ms |
| `hysteria2` | 356.9 MB/s (317–380) | 282.4 MB/s (262–284) | +26.4% | 368.1 MB/s (347–388) | 252.3 MB/s (247–257) | +45.9% | 4.46 / 4.72 ms |
| `snell-v6` | 1020.5 MB/s (1018–1035) | 506.6 MB/s (386–568) | +101.4% | 1759.1 MB/s (1725–1827) | 925.4 MB/s (879–973) | +90.1% | 4.31 / 6.35 ms |
| `vmess` | 900.1 MB/s (792–1125) | 442.5 MB/s (417–524) | +103.4% | 1510.2 MB/s (1454–1574) | 932.9 MB/s (850–980) | +61.9% | 4.87 / 6.67 ms |
| `anytls` | 1030.9 MB/s (777–1308) | 949.9 MB/s (814–979) | +8.5% | 1663.6 MB/s (1517–1723) | 1246.0 MB/s (1170–1251) | +33.5% | 4.31 / 9.34 ms |
| `tuic` | 288.9 MB/s (269–301) | 219.4 MB/s (212–225) | +31.6% | 324.6 MB/s (322–331) | 241.3 MB/s (234–246) | +34.6% | 4.41 / 4.67 ms |
| `naive` | 974.4 MB/s (785–984) | N/A | N/A | 903.1 MB/s (824–938) | N/A | N/A | 4.35 / N/A ms |
| `http` | 3149.6 MB/s (3090–3470) | 3051.6 MB/s (2966–3294) | +3.2% | 3805.5 MB/s (3364–4163) | 3621.9 MB/s (2370–3899) | +5.1% | 4.30 / 6.03 ms |
| `socks` | 3213.4 MB/s (3137–3592) | 3401.0 MB/s (3017–3539) | -5.5% | 3855.3 MB/s (3731–4190) | 1900.9 MB/s (1618–3859) | +102.8% | 4.84 / 5.25 ms |
| `shadowtls` | 1342.9 MB/s (1256–1548) | 356.0 MB/s (341–375) | +277.3% | 1957.7 MB/s (1829–2017) | 619.3 MB/s (604–642) | +216.1% | 5.34 / 32.49 ms |
| `shadowtls-ss2022` | 1483.1 MB/s (1318–1528) | 489.3 MB/s (483–517) | +203.1% | 2004.3 MB/s (1753–2101) | 734.6 MB/s (721–742) | +172.9% | 4.05 / 30.95 ms |
| `shadowtls-snell-v6` | 1184.4 MB/s (1083–1257) | 358.2 MB/s (348–376) | +230.6% | 1766.1 MB/s (1651–1835) | 568.8 MB/s (554–576) | +210.5% | 5.07 / 27.44 ms |
| `shadowtls-vless-plain` | 573.7 MB/s (528–772) | 438.9 MB/s (390–444) | +30.7% | 2397.7 MB/s (2224–3854) | 704.5 MB/s (663–723) | +240.3% | 4.35 / 29.88 ms |
| `shadowtls-vmess` | 1062.3 MB/s (1023–1127) | 363.2 MB/s (306–367) | +192.5% | 1427.7 MB/s (1380–1500) | 565.0 MB/s (543–581) | +152.7% | 4.38 / 30.62 ms |
| `shadowtls-trojan` | 1349.6 MB/s (934–1388) | 353.1 MB/s (330–371) | +282.2% | 1942.3 MB/s (1849–2030) | 601.6 MB/s (579–621) | +222.9% | 8.90 / 35.41 ms |
| `trusttunnel-h2` | 814.3 MB/s (752–859) | N/A | N/A | 1299.4 MB/s (1234–1317) | N/A | N/A | 4.16 / N/A ms |
| `trusttunnel-h3` | 306.5 MB/s (301–326) | N/A | N/A | 603.7 MB/s (591–622) | N/A | N/A | 5.05 / N/A ms |
