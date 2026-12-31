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
| `ss-aes256` | **1476.8 MB/s (1295–1570)** | 422.3 MB/s (397–436) | +249.7% | **1727.5 MB/s (1683–1793)** | 803.5 MB/s (767–844) | +115.0% | 5.70 / 7.18 ms |
| `ss-chacha20` | **861.0 MB/s (828–1012)** | 420.4 MB/s (390–434) | +104.8% | **1246.9 MB/s (1071–1300)** | 701.5 MB/s (690–711) | +77.7% | 4.29 / 6.31 ms |
| `ss-2022` | **1537.5 MB/s (1258–1589)** | 829.7 MB/s (790–860) | +85.3% | **1858.9 MB/s (1773–1997)** | 1059.9 MB/s (1008–1137) | +75.4% | 5.51 / 6.54 ms |
| `ss-2022-multi` | **1554.5 MB/s (1463–1748)** | 936.2 MB/s (876–1071) | +66.0% | **1965.6 MB/s (1884–2088)** | 1339.1 MB/s (1285–1357) | +46.8% | 5.62 / 5.05 ms |
| `vless-plain` | **3215.2 MB/s (3068–3465)** | 2031.7 MB/s (1823–2130) | +58.3% | **3901.5 MB/s (3725–3969)** | 2680.3 MB/s (2260–2973) | +45.6% | 4.96 / 5.64 ms |
| `vless-tls-vision` | **1396.4 MB/s (1330–1620)** | 518.8 MB/s (478–557) | +169.2% | **1904.9 MB/s (1859–2036)** | 817.8 MB/s (796–873) | +132.9% | 8.50 / 21.39 ms |
| `vless-reality-vision` | **1275.6 MB/s (1223–1337)** | 502.7 MB/s (455–560) | +153.7% | **1716.8 MB/s (1597–1844)** | 785.4 MB/s (752–854) | +118.6% | 13.34 / 40.96 ms |
| `trojan-tls` | **1380.9 MB/s (1201–1470)** | 571.2 MB/s (502–583) | +141.8% | **1881.3 MB/s (1807–2013)** | 880.6 MB/s (816–928) | +113.7% | 10.36 / 10.10 ms |
| `hysteria2` | **338.1 MB/s (283–382)** | 266.0 MB/s (263–292) | +27.1% | **341.4 MB/s (337–342)** | 275.1 MB/s (255–282) | +24.1% | 4.95 / 6.24 ms |
| `snell-v6` | **1084.5 MB/s (1045–1190)** | 390.6 MB/s (324–398) | +177.7% | **1753.0 MB/s (1710–1802)** | 706.3 MB/s (670–730) | +148.2% | 5.63 / 6.79 ms |
| `vmess` | **793.2 MB/s (769–1006)** | 488.8 MB/s (378–505) | +62.3% | **1366.7 MB/s (1351–1430)** | 836.6 MB/s (811–850) | +63.4% | 5.17 / 6.83 ms |
| `anytls` | **1196.3 MB/s (791–1338)** | 516.6 MB/s (487–523) | +131.5% | **1586.1 MB/s (1405–1631)** | 925.4 MB/s (850–1000) | +71.4% | 3.95 / 10.61 ms |
| `tuic` | **278.5 MB/s (262–283)** | 273.6 MB/s (261–279) | +1.8% | **322.1 MB/s (318–339)** | 278.8 MB/s (271–298) | +15.5% | 4.74 / 5.18 ms |
| `naive` | **795.6 MB/s (743–851)** | 295.4 MB/s (274–312) | +169.4% | **814.1 MB/s (775–872)** | 377.8 MB/s (372–382) | +115.5% | 4.89 / 9.84 ms |
| `http` | **3178.5 MB/s (3089–3702)** | 3155.6 MB/s (2922–3315) | +0.7% | **3907.0 MB/s (3633–4026)** | 3797.9 MB/s (3671–3819) | +2.9% | 5.43 / 5.38 ms |
| `socks` | **3288.5 MB/s (3267–3376)** | 3395.6 MB/s (3305–3496) | -3.2% | **3908.2 MB/s (3575–3958)** | 2923.5 MB/s (2873–3552) | +33.7% | 5.39 / 9.58 ms |
| `shadowtls` | **529.3 MB/s (500–556)** | 264.4 MB/s (255–273) | +100.2% | **818.2 MB/s (789–859)** | 432.1 MB/s (420–447) | +89.3% | 27.10 / 32.86 ms |
| `shadowtls-ss2022` | **545.9 MB/s (500–573)** | 348.4 MB/s (334–376) | +56.7% | **801.5 MB/s (796–812)** | 646.4 MB/s (608–668) | +24.0% | 24.52 / 32.75 ms |
| `shadowtls-snell-v6` | **486.3 MB/s (479–533)** | 301.0 MB/s (271–316) | +61.6% | **777.8 MB/s (748–830)** | 514.3 MB/s (504–525) | +51.2% | 29.02 / 35.59 ms |
| `shadowtls-vless-plain` | **450.7 MB/s (404–493)** | 437.6 MB/s (424–479) | +3.0% | **800.3 MB/s (797–814)** | 787.6 MB/s (756–794) | +1.6% | 27.88 / 34.36 ms |
| `shadowtls-vmess` | **538.9 MB/s (527–574)** | 299.1 MB/s (272–326) | +80.2% | **775.7 MB/s (759–790)** | 455.9 MB/s (438–478) | +70.1% | 26.39 / 33.91 ms |
| `shadowtls-trojan` | **512.6 MB/s (488–590)** | 322.9 MB/s (310–326) | +58.8% | **794.0 MB/s (781–829)** | 540.2 MB/s (520–556) | +47.0% | 35.54 / 44.04 ms |
| `trusttunnel-h2` | **765.0 MB/s (697–800)** | - | - | **1261.4 MB/s (1178–1311)** | - | - | 4.37 / - ms |
| `trusttunnel-h3` | **342.0 MB/s (285–363)** | - | - | **343.9 MB/s (340–350)** | - | - | 4.53 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1476.8 MB/s (1295–1570) | 661.1 MB/s (550–779) | +123.4% | 1727.5 MB/s (1683–1793) | 1172.2 MB/s (1156–1339) | +47.4% |
| `ss-chacha20` | 861.0 MB/s (828–1012) | 655.3 MB/s (547–688) | +31.4% | 1246.9 MB/s (1071–1300) | 1071.4 MB/s (1043–1110) | +16.4% |
| `ss-2022` | 1537.5 MB/s (1258–1589) | 961.3 MB/s (764–1012) | +59.9% | 1858.9 MB/s (1773–1997) | 1498.6 MB/s (1374–1564) | +24.0% |
| `ss-2022-multi` | 1554.5 MB/s (1463–1748) | N/A | N/A | 1965.6 MB/s (1884–2088) | N/A | N/A |
| `vless-plain` | 3215.2 MB/s (3068–3465) | 2202.9 MB/s (1875–2295) | +46.0% | 3901.5 MB/s (3725–3969) | 3136.0 MB/s (2953–3193) | +24.4% |
| `vless-tls-vision` | 1396.4 MB/s (1330–1620) | 785.5 MB/s (688–1074) | +77.8% | 1904.9 MB/s (1859–2036) | 1506.4 MB/s (1443–1574) | +26.5% |
| `vless-reality-vision` | 1275.6 MB/s (1223–1337) | 832.9 MB/s (665–920) | +53.2% | 1716.8 MB/s (1597–1844) | 1272.5 MB/s (1220–1362) | +34.9% |
| `trojan-tls` | 1380.9 MB/s (1201–1470) | 752.5 MB/s (683–934) | +83.5% | 1881.3 MB/s (1807–2013) | 1521.8 MB/s (1428–1631) | +23.6% |
| `hysteria2` | 338.1 MB/s (283–382) | 246.9 MB/s (240–264) | +36.9% | 341.4 MB/s (337–342) | 304.5 MB/s (301–311) | +12.1% |
| `snell-v6` | 1084.5 MB/s (1045–1190) | 615.6 MB/s (571–797) | +76.2% | 1753.0 MB/s (1710–1802) | 1241.8 MB/s (1174–1339) | +41.2% |
| `vmess` | 793.2 MB/s (769–1006) | N/A | N/A | 1366.7 MB/s (1351–1430) | N/A | N/A |
| `anytls` | 1196.3 MB/s (791–1338) | N/A | N/A | 1586.1 MB/s (1405–1631) | N/A | N/A |
| `tuic` | 278.5 MB/s (262–283) | N/A | N/A | 322.1 MB/s (318–339) | N/A | N/A |
| `naive` | 795.6 MB/s (743–851) | N/A | N/A | 814.1 MB/s (775–872) | N/A | N/A |
| `http` | 3178.5 MB/s (3089–3702) | N/A | N/A | 3907.0 MB/s (3633–4026) | N/A | N/A |
| `socks` | 3288.5 MB/s (3267–3376) | N/A | N/A | 3908.2 MB/s (3575–3958) | N/A | N/A |
| `shadowtls` | 529.3 MB/s (500–556) | N/A | N/A | 818.2 MB/s (789–859) | N/A | N/A |
| `shadowtls-ss2022` | 545.9 MB/s (500–573) | N/A | N/A | 801.5 MB/s (796–812) | N/A | N/A |
| `shadowtls-snell-v6` | 486.3 MB/s (479–533) | N/A | N/A | 777.8 MB/s (748–830) | N/A | N/A |
| `shadowtls-vless-plain` | 450.7 MB/s (404–493) | N/A | N/A | 800.3 MB/s (797–814) | N/A | N/A |
| `shadowtls-vmess` | 538.9 MB/s (527–574) | N/A | N/A | 775.7 MB/s (759–790) | N/A | N/A |
| `shadowtls-trojan` | 512.6 MB/s (488–590) | N/A | N/A | 794.0 MB/s (781–829) | N/A | N/A |
| `trusttunnel-h2` | 765.0 MB/s (697–800) | N/A | N/A | 1261.4 MB/s (1178–1311) | N/A | N/A |
| `trusttunnel-h3` | 342.0 MB/s (285–363) | N/A | N/A | 343.9 MB/s (340–350) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 765.0 MB/s (697–800) | 326.8 MB/s (298–356) | +134.1% | 1261.4 MB/s (1178–1311) | 394.9 MB/s (392–418) | +219.4% | 4.37 / 5.18 ms | 0.906 / 4.750 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1476.8 MB/s (1295–1570) | 823.0 MB/s (776–856) | +79.4% | 1727.5 MB/s (1683–1793) | 1368.2 MB/s (1291–1470) | +26.3% | 5.70 / 4.55 ms |
| `ss-chacha20` | 861.0 MB/s (828–1012) | 718.1 MB/s (664–780) | +19.9% | 1246.9 MB/s (1071–1300) | 1171.7 MB/s (1100–1196) | +6.4% | 4.29 / 4.82 ms |
| `ss-2022` | 1537.5 MB/s (1258–1589) | 1120.1 MB/s (946–1156) | +37.3% | 1858.9 MB/s (1773–1997) | 1703.8 MB/s (1684–1717) | +9.1% | 5.51 / 4.61 ms |
| `ss-2022-multi` | 1554.5 MB/s (1463–1748) | 1023.9 MB/s (1009–1043) | +51.8% | 1965.6 MB/s (1884–2088) | 1669.1 MB/s (1512–1712) | +17.8% | 5.62 / 4.43 ms |
| `vless-plain` | 3215.2 MB/s (3068–3465) | 803.6 MB/s (726–813) | +300.1% | 3901.5 MB/s (3725–3969) | 2245.0 MB/s (2132–2299) | +73.8% | 4.96 / 4.48 ms |
| `vless-tls-vision` | 1396.4 MB/s (1330–1620) | 808.4 MB/s (739–865) | +72.7% | 1904.9 MB/s (1859–2036) | 1363.1 MB/s (1359–1430) | +39.7% | 8.50 / 10.63 ms |
| `vless-reality-vision` | 1275.6 MB/s (1223–1337) | N/A | N/A | 1716.8 MB/s (1597–1844) | N/A | N/A | 13.34 / N/A ms |
| `trojan-tls` | 1380.9 MB/s (1201–1470) | 1021.4 MB/s (967–1033) | +35.2% | 1881.3 MB/s (1807–2013) | 1530.9 MB/s (1519–1572) | +22.9% | 10.36 / 12.63 ms |
| `hysteria2` | 338.1 MB/s (283–382) | 356.7 MB/s (325–367) | -5.2% | 341.4 MB/s (337–342) | 332.1 MB/s (330–341) | +2.8% | 4.95 / 4.53 ms |
| `snell-v6` | 1084.5 MB/s (1045–1190) | 833.2 MB/s (806–893) | +30.2% | 1753.0 MB/s (1710–1802) | 1400.8 MB/s (1368–1432) | +25.1% | 5.63 / 4.99 ms |
| `vmess` | 793.2 MB/s (769–1006) | N/A | N/A | 1366.7 MB/s (1351–1430) | N/A | N/A | 5.17 / N/A ms |
| `anytls` | 1196.3 MB/s (791–1338) | N/A | N/A | 1586.1 MB/s (1405–1631) | N/A | N/A | 3.95 / N/A ms |
| `tuic` | 278.5 MB/s (262–283) | N/A | N/A | 322.1 MB/s (318–339) | N/A | N/A | 4.74 / N/A ms |
| `naive` | 795.6 MB/s (743–851) | N/A | N/A | 814.1 MB/s (775–872) | N/A | N/A | 4.89 / N/A ms |
| `http` | 3178.5 MB/s (3089–3702) | N/A | N/A | 3907.0 MB/s (3633–4026) | N/A | N/A | 5.43 / N/A ms |
| `socks` | 3288.5 MB/s (3267–3376) | N/A | N/A | 3908.2 MB/s (3575–3958) | N/A | N/A | 5.39 / N/A ms |
| `shadowtls` | 529.3 MB/s (500–556) | N/A | N/A | 818.2 MB/s (789–859) | N/A | N/A | 27.10 / N/A ms |
| `shadowtls-ss2022` | 545.9 MB/s (500–573) | N/A | N/A | 801.5 MB/s (796–812) | N/A | N/A | 24.52 / N/A ms |
| `shadowtls-snell-v6` | 486.3 MB/s (479–533) | N/A | N/A | 777.8 MB/s (748–830) | N/A | N/A | 29.02 / N/A ms |
| `shadowtls-vless-plain` | 450.7 MB/s (404–493) | N/A | N/A | 800.3 MB/s (797–814) | N/A | N/A | 27.88 / N/A ms |
| `shadowtls-vmess` | 538.9 MB/s (527–574) | N/A | N/A | 775.7 MB/s (759–790) | N/A | N/A | 26.39 / N/A ms |
| `shadowtls-trojan` | 512.6 MB/s (488–590) | N/A | N/A | 794.0 MB/s (781–829) | N/A | N/A | 35.54 / N/A ms |
| `trusttunnel-h2` | 765.0 MB/s (697–800) | N/A | N/A | 1261.4 MB/s (1178–1311) | N/A | N/A | 4.37 / N/A ms |
| `trusttunnel-h3` | 342.0 MB/s (285–363) | N/A | N/A | 343.9 MB/s (340–350) | N/A | N/A | 4.53 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1476.8 MB/s (1295–1570) | 590.2 MB/s (526–680) | +150.2% | 1727.5 MB/s (1683–1793) | 991.7 MB/s (923–1142) | +74.2% | 5.70 / 4.49 ms |
| `ss-chacha20` | 861.0 MB/s (828–1012) | 487.9 MB/s (418–552) | +76.4% | 1246.9 MB/s (1071–1300) | 721.6 MB/s (676–847) | +72.8% | 4.29 / 5.51 ms |
| `ss-2022` | 1537.5 MB/s (1258–1589) | 938.1 MB/s (888–1165) | +63.9% | 1858.9 MB/s (1773–1997) | 1527.7 MB/s (1409–1545) | +21.7% | 5.51 / 5.75 ms |
| `ss-2022-multi` | 1554.5 MB/s (1463–1748) | 958.6 MB/s (941–1070) | +62.2% | 1965.6 MB/s (1884–2088) | 1539.8 MB/s (1442–1599) | +27.7% | 5.62 / 4.73 ms |
| `vless-plain` | 3215.2 MB/s (3068–3465) | 3319.2 MB/s (3106–3486) | -3.1% | 3901.5 MB/s (3725–3969) | 2258.3 MB/s (1820–2327) | +72.8% | 4.96 / 5.32 ms |
| `vless-tls-vision` | 1396.4 MB/s (1330–1620) | 538.8 MB/s (479–614) | +159.2% | 1904.9 MB/s (1859–2036) | 1039.3 MB/s (1027–1114) | +83.3% | 8.50 / 11.70 ms |
| `vless-reality-vision` | 1275.6 MB/s (1223–1337) | 540.5 MB/s (484–556) | +136.0% | 1716.8 MB/s (1597–1844) | 1045.3 MB/s (1011–1108) | +64.2% | 13.34 / 17.47 ms |
| `trojan-tls` | 1380.9 MB/s (1201–1470) | 557.2 MB/s (509–585) | +147.8% | 1881.3 MB/s (1807–2013) | 1053.5 MB/s (1001–1163) | +78.6% | 10.36 / 10.78 ms |
| `hysteria2` | 338.1 MB/s (283–382) | 248.6 MB/s (248–262) | +36.0% | 341.4 MB/s (337–342) | 237.5 MB/s (229–241) | +43.8% | 4.95 / 4.49 ms |
| `snell-v6` | 1084.5 MB/s (1045–1190) | 465.3 MB/s (410–590) | +133.1% | 1753.0 MB/s (1710–1802) | 920.0 MB/s (872–958) | +90.5% | 5.63 / 5.39 ms |
| `vmess` | 793.2 MB/s (769–1006) | 458.3 MB/s (404–510) | +73.1% | 1366.7 MB/s (1351–1430) | 928.3 MB/s (863–990) | +47.2% | 5.17 / 4.16 ms |
| `anytls` | 1196.3 MB/s (791–1338) | 930.3 MB/s (743–942) | +28.6% | 1586.1 MB/s (1405–1631) | 1215.9 MB/s (1206–1303) | +30.4% | 3.95 / 5.77 ms |
| `tuic` | 278.5 MB/s (262–283) | 209.9 MB/s (205–214) | +32.7% | 322.1 MB/s (318–339) | 233.1 MB/s (224–243) | +38.2% | 4.74 / 5.22 ms |
| `naive` | 795.6 MB/s (743–851) | 533.8 MB/s (479–550) | +49.0% | 814.1 MB/s (775–872) | 498.3 MB/s (448–502) | +63.4% | 4.89 / 8.79 ms |
| `http` | 3178.5 MB/s (3089–3702) | 3453.6 MB/s (3296–3468) | -8.0% | 3907.0 MB/s (3633–4026) | 3445.6 MB/s (1986–3865) | +13.4% | 5.43 / 5.20 ms |
| `socks` | 3288.5 MB/s (3267–3376) | 3326.6 MB/s (3052–3466) | -1.1% | 3908.2 MB/s (3575–3958) | 1940.5 MB/s (1745–3943) | +101.4% | 5.39 / 6.48 ms |
| `shadowtls` | 529.3 MB/s (500–556) | 362.5 MB/s (350–374) | +46.0% | 818.2 MB/s (789–859) | 596.2 MB/s (594–607) | +37.2% | 27.10 / 33.60 ms |
| `shadowtls-ss2022` | 545.9 MB/s (500–573) | 479.5 MB/s (471–493) | +13.8% | 801.5 MB/s (796–812) | 717.3 MB/s (698–739) | +11.7% | 24.52 / 28.36 ms |
| `shadowtls-snell-v6` | 486.3 MB/s (479–533) | 350.3 MB/s (319–386) | +38.8% | 777.8 MB/s (748–830) | 579.4 MB/s (556–602) | +34.3% | 29.02 / 32.27 ms |
| `shadowtls-vless-plain` | 450.7 MB/s (404–493) | 405.3 MB/s (380–420) | +11.2% | 800.3 MB/s (797–814) | 676.6 MB/s (658–738) | +18.3% | 27.88 / 32.42 ms |
| `shadowtls-vmess` | 538.9 MB/s (527–574) | 339.9 MB/s (323–357) | +58.5% | 775.7 MB/s (759–790) | 564.8 MB/s (534–573) | +37.3% | 26.39 / 28.10 ms |
| `shadowtls-trojan` | 512.6 MB/s (488–590) | 352.2 MB/s (341–363) | +45.6% | 794.0 MB/s (781–829) | 602.7 MB/s (590–620) | +31.7% | 35.54 / 34.59 ms |
| `trusttunnel-h2` | 765.0 MB/s (697–800) | N/A | N/A | 1261.4 MB/s (1178–1311) | N/A | N/A | 4.37 / N/A ms |
| `trusttunnel-h3` | 342.0 MB/s (285–363) | N/A | N/A | 343.9 MB/s (340–350) | N/A | N/A | 4.53 / N/A ms |
