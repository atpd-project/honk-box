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
| `ss-aes256` | **1451.8 MB/s (1435–1611)** | 444.1 MB/s (418–502) | +226.9% | **1867.6 MB/s (1657–1960)** | 830.0 MB/s (767–867) | +125.0% | 4.44 / 5.27 ms |
| `ss-chacha20` | **1000.3 MB/s (846–1016)** | 370.0 MB/s (341–436) | +170.4% | **1252.2 MB/s (1096–1319)** | 591.6 MB/s (544–628) | +111.7% | 4.39 / 6.72 ms |
| `ss-2022` | **1524.3 MB/s (1330–1671)** | 921.9 MB/s (822–956) | +65.3% | **2065.7 MB/s (1925–2184)** | 1376.8 MB/s (1278–1403) | +50.0% | 4.05 / 7.16 ms |
| `ss-2022-multi` | **1640.6 MB/s (1326–1676)** | 980.1 MB/s (957–993) | +67.4% | **2047.0 MB/s (1752–2129)** | 1362.9 MB/s (1263–1439) | +50.2% | 4.27 / 4.83 ms |
| `vless-plain` | **3451.5 MB/s (3437–3710)** | 2195.4 MB/s (2141–2285) | +57.2% | **3935.3 MB/s (3637–4182)** | 2832.4 MB/s (2675–2943) | +38.9% | 4.11 / 5.69 ms |
| `vless-tls-vision` | **1323.4 MB/s (1269–1413)** | 551.3 MB/s (538–616) | +140.1% | **1780.3 MB/s (1757–1871)** | 881.5 MB/s (801–905) | +102.0% | 7.62 / 15.72 ms |
| `vless-reality-vision` | **1306.9 MB/s (1292–1478)** | 579.1 MB/s (524–596) | +125.7% | **1808.6 MB/s (1744–1918)** | 842.8 MB/s (764–854) | +114.6% | 13.69 / 28.92 ms |
| `trojan-tls` | **1416.0 MB/s (1363–1567)** | 559.3 MB/s (548–612) | +153.2% | **2014.4 MB/s (1918–2056)** | 908.5 MB/s (701–927) | +121.7% | 9.06 / 15.48 ms |
| `hysteria2` | **419.0 MB/s (402–442)** | 308.4 MB/s (297–319) | +35.9% | **407.4 MB/s (400–422)** | 297.0 MB/s (277–300) | +37.2% | 4.71 / 6.10 ms |
| `snell-v6` | **1274.7 MB/s (1141–1319)** | 376.4 MB/s (353–390) | +238.6% | **1784.0 MB/s (1742–1802)** | 719.1 MB/s (693–765) | +148.1% | 6.45 / 5.12 ms |
| `vmess` | **1054.4 MB/s (890–1173)** | 479.2 MB/s (452–520) | +120.0% | **1511.9 MB/s (1466–1577)** | 845.9 MB/s (816–891) | +78.7% | 4.92 / 9.97 ms |
| `anytls` | **1052.3 MB/s (810–1242)** | 605.4 MB/s (600–668) | +73.8% | **1669.7 MB/s (1420–1773)** | 1020.8 MB/s (946–1116) | +63.6% | 3.84 / 10.58 ms |
| `tuic` | **325.8 MB/s (304–346)** | 312.1 MB/s (303–326) | +4.4% | **368.9 MB/s (353–369)** | 308.4 MB/s (285–318) | +19.6% | 4.19 / 4.02 ms |
| `naive` | **1027.6 MB/s (930–1105)** | 350.4 MB/s (343–353) | +193.3% | **946.5 MB/s (893–983)** | 424.8 MB/s (415–427) | +122.8% | 4.53 / 10.72 ms |
| `http` | **3511.1 MB/s (3344–3535)** | 3318.6 MB/s (3171–3479) | +5.8% | **3993.8 MB/s (3972–4204)** | 3814.1 MB/s (3658–4041) | +4.7% | 5.42 / 5.70 ms |
| `socks` | **3498.3 MB/s (3127–3636)** | 3428.5 MB/s (3107–3477) | +2.0% | **4102.3 MB/s (3860–4171)** | 3783.3 MB/s (3438–3945) | +8.4% | 5.13 / 4.97 ms |
| `shadowtls` | **1405.6 MB/s (1270–1649)** | 263.8 MB/s (262–283) | +432.8% | **1814.2 MB/s (1727–1929)** | 441.3 MB/s (429–455) | +311.1% | 3.59 / 33.18 ms |
| `shadowtls-ss2022` | **1629.1 MB/s (1375–1673)** | 361.1 MB/s (353–381) | +351.1% | **2116.3 MB/s (1900–2220)** | 615.5 MB/s (578–651) | +243.8% | 4.38 / 34.27 ms |
| `shadowtls-snell-v6` | **1285.1 MB/s (1151–1298)** | 298.8 MB/s (289–309) | +330.0% | **1772.7 MB/s (1674–1793)** | 509.1 MB/s (500–537) | +248.2% | 5.34 / 34.21 ms |
| `shadowtls-vless-plain` | **3511.5 MB/s (3357–3652)** | 437.9 MB/s (429–455) | +702.0% | **4082.6 MB/s (4064–4129)** | 812.6 MB/s (759–822) | +402.4% | 4.85 / 32.93 ms |
| `shadowtls-vmess` | **1026.3 MB/s (796–1147)** | 284.2 MB/s (275–297) | +261.1% | **1516.9 MB/s (1471–1556)** | 481.5 MB/s (435–493) | +215.0% | 4.80 / 34.40 ms |
| `shadowtls-trojan` | **1463.7 MB/s (1284–1511)** | 323.4 MB/s (320–335) | +352.6% | **1984.0 MB/s (1869–2057)** | 547.6 MB/s (486–577) | +262.3% | 9.52 / 31.26 ms |
| `trusttunnel-h2` | **812.2 MB/s (760–845)** | - | - | **1350.6 MB/s (1248–1402)** | - | - | 4.01 / - ms |
| `trusttunnel-h3` | **355.8 MB/s (348–384)** | - | - | **644.1 MB/s (641–675)** | - | - | 4.50 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1451.8 MB/s (1435–1611) | 714.1 MB/s (601–727) | +103.3% | 1867.6 MB/s (1657–1960) | 1278.9 MB/s (1246–1408) | +46.0% |
| `ss-chacha20` | 1000.3 MB/s (846–1016) | 605.6 MB/s (499–621) | +65.2% | 1252.2 MB/s (1096–1319) | 1071.7 MB/s (1015–1104) | +16.8% |
| `ss-2022` | 1524.3 MB/s (1330–1671) | 806.1 MB/s (735–895) | +89.1% | 2065.7 MB/s (1925–2184) | 1503.2 MB/s (1476–1628) | +37.4% |
| `ss-2022-multi` | 1640.6 MB/s (1326–1676) | N/A | N/A | 2047.0 MB/s (1752–2129) | N/A | N/A |
| `vless-plain` | 3451.5 MB/s (3437–3710) | 2418.5 MB/s (2109–2478) | +42.7% | 3935.3 MB/s (3637–4182) | 3316.9 MB/s (3232–3601) | +18.6% |
| `vless-tls-vision` | 1323.4 MB/s (1269–1413) | 833.2 MB/s (778–956) | +58.8% | 1780.3 MB/s (1757–1871) | 1454.5 MB/s (1393–1489) | +22.4% |
| `vless-reality-vision` | 1306.9 MB/s (1292–1478) | 852.3 MB/s (735–898) | +53.3% | 1808.6 MB/s (1744–1918) | 1319.2 MB/s (1257–1336) | +37.1% |
| `trojan-tls` | 1416.0 MB/s (1363–1567) | 901.1 MB/s (862–1005) | +57.1% | 2014.4 MB/s (1918–2056) | 1480.7 MB/s (1392–1635) | +36.0% |
| `hysteria2` | 419.0 MB/s (402–442) | 302.8 MB/s (278–313) | +38.4% | 407.4 MB/s (400–422) | 339.9 MB/s (329–350) | +19.9% |
| `snell-v6` | 1274.7 MB/s (1141–1319) | 698.7 MB/s (662–802) | +82.4% | 1784.0 MB/s (1742–1802) | 1380.6 MB/s (1316–1402) | +29.2% |
| `vmess` | 1054.4 MB/s (890–1173) | N/A | N/A | 1511.9 MB/s (1466–1577) | N/A | N/A |
| `anytls` | 1052.3 MB/s (810–1242) | N/A | N/A | 1669.7 MB/s (1420–1773) | N/A | N/A |
| `tuic` | 325.8 MB/s (304–346) | N/A | N/A | 368.9 MB/s (353–369) | N/A | N/A |
| `naive` | 1027.6 MB/s (930–1105) | N/A | N/A | 946.5 MB/s (893–983) | N/A | N/A |
| `http` | 3511.1 MB/s (3344–3535) | N/A | N/A | 3993.8 MB/s (3972–4204) | N/A | N/A |
| `socks` | 3498.3 MB/s (3127–3636) | N/A | N/A | 4102.3 MB/s (3860–4171) | N/A | N/A |
| `shadowtls` | 1405.6 MB/s (1270–1649) | N/A | N/A | 1814.2 MB/s (1727–1929) | N/A | N/A |
| `shadowtls-ss2022` | 1629.1 MB/s (1375–1673) | N/A | N/A | 2116.3 MB/s (1900–2220) | N/A | N/A |
| `shadowtls-snell-v6` | 1285.1 MB/s (1151–1298) | N/A | N/A | 1772.7 MB/s (1674–1793) | N/A | N/A |
| `shadowtls-vless-plain` | 3511.5 MB/s (3357–3652) | N/A | N/A | 4082.6 MB/s (4064–4129) | N/A | N/A |
| `shadowtls-vmess` | 1026.3 MB/s (796–1147) | N/A | N/A | 1516.9 MB/s (1471–1556) | N/A | N/A |
| `shadowtls-trojan` | 1463.7 MB/s (1284–1511) | N/A | N/A | 1984.0 MB/s (1869–2057) | N/A | N/A |
| `trusttunnel-h2` | 812.2 MB/s (760–845) | N/A | N/A | 1350.6 MB/s (1248–1402) | N/A | N/A |
| `trusttunnel-h3` | 355.8 MB/s (348–384) | N/A | N/A | 644.1 MB/s (641–675) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 812.2 MB/s (760–845) | 351.4 MB/s (337–364) | +131.1% | 1350.6 MB/s (1248–1402) | 444.1 MB/s (431–472) | +204.1% | 4.01 / 4.95 ms | 0.875 / 4.281 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1451.8 MB/s (1435–1611) | 872.2 MB/s (752–907) | +66.5% | 1867.6 MB/s (1657–1960) | 1454.5 MB/s (1401–1532) | +28.4% | 4.44 / 4.08 ms |
| `ss-chacha20` | 1000.3 MB/s (846–1016) | 764.7 MB/s (699–766) | +30.8% | 1252.2 MB/s (1096–1319) | 1068.4 MB/s (1045–1173) | +17.2% | 4.39 / 5.73 ms |
| `ss-2022` | 1524.3 MB/s (1330–1671) | 982.4 MB/s (903–991) | +55.2% | 2065.7 MB/s (1925–2184) | 1705.4 MB/s (1683–1743) | +21.1% | 4.05 / 4.87 ms |
| `ss-2022-multi` | 1640.6 MB/s (1326–1676) | 1167.6 MB/s (1036–1191) | +40.5% | 2047.0 MB/s (1752–2129) | 1752.2 MB/s (1640–1808) | +16.8% | 4.27 / 4.51 ms |
| `vless-plain` | 3451.5 MB/s (3437–3710) | 766.0 MB/s (760–779) | +350.6% | 3935.3 MB/s (3637–4182) | 2242.7 MB/s (1859–2466) | +75.5% | 4.11 / 5.06 ms |
| `vless-tls-vision` | 1323.4 MB/s (1269–1413) | 824.7 MB/s (775–835) | +60.5% | 1780.3 MB/s (1757–1871) | 1375.3 MB/s (1367–1472) | +29.4% | 7.62 / 7.63 ms |
| `vless-reality-vision` | 1306.9 MB/s (1292–1478) | N/A | N/A | 1808.6 MB/s (1744–1918) | N/A | N/A | 13.69 / N/A ms |
| `trojan-tls` | 1416.0 MB/s (1363–1567) | 1002.7 MB/s (975–1018) | +41.2% | 2014.4 MB/s (1918–2056) | 1545.8 MB/s (1536–1622) | +30.3% | 9.06 / 8.10 ms |
| `hysteria2` | 419.0 MB/s (402–442) | 385.3 MB/s (373–427) | +8.8% | 407.4 MB/s (400–422) | 416.3 MB/s (393–426) | -2.1% | 4.71 / 4.24 ms |
| `snell-v6` | 1274.7 MB/s (1141–1319) | 763.1 MB/s (759–852) | +67.1% | 1784.0 MB/s (1742–1802) | 1181.1 MB/s (1005–1362) | +51.0% | 6.45 / 6.25 ms |
| `vmess` | 1054.4 MB/s (890–1173) | N/A | N/A | 1511.9 MB/s (1466–1577) | N/A | N/A | 4.92 / N/A ms |
| `anytls` | 1052.3 MB/s (810–1242) | N/A | N/A | 1669.7 MB/s (1420–1773) | N/A | N/A | 3.84 / N/A ms |
| `tuic` | 325.8 MB/s (304–346) | N/A | N/A | 368.9 MB/s (353–369) | N/A | N/A | 4.19 / N/A ms |
| `naive` | 1027.6 MB/s (930–1105) | N/A | N/A | 946.5 MB/s (893–983) | N/A | N/A | 4.53 / N/A ms |
| `http` | 3511.1 MB/s (3344–3535) | N/A | N/A | 3993.8 MB/s (3972–4204) | N/A | N/A | 5.42 / N/A ms |
| `socks` | 3498.3 MB/s (3127–3636) | N/A | N/A | 4102.3 MB/s (3860–4171) | N/A | N/A | 5.13 / N/A ms |
| `shadowtls` | 1405.6 MB/s (1270–1649) | N/A | N/A | 1814.2 MB/s (1727–1929) | N/A | N/A | 3.59 / N/A ms |
| `shadowtls-ss2022` | 1629.1 MB/s (1375–1673) | N/A | N/A | 2116.3 MB/s (1900–2220) | N/A | N/A | 4.38 / N/A ms |
| `shadowtls-snell-v6` | 1285.1 MB/s (1151–1298) | N/A | N/A | 1772.7 MB/s (1674–1793) | N/A | N/A | 5.34 / N/A ms |
| `shadowtls-vless-plain` | 3511.5 MB/s (3357–3652) | N/A | N/A | 4082.6 MB/s (4064–4129) | N/A | N/A | 4.85 / N/A ms |
| `shadowtls-vmess` | 1026.3 MB/s (796–1147) | N/A | N/A | 1516.9 MB/s (1471–1556) | N/A | N/A | 4.80 / N/A ms |
| `shadowtls-trojan` | 1463.7 MB/s (1284–1511) | N/A | N/A | 1984.0 MB/s (1869–2057) | N/A | N/A | 9.52 / N/A ms |
| `trusttunnel-h2` | 812.2 MB/s (760–845) | N/A | N/A | 1350.6 MB/s (1248–1402) | N/A | N/A | 4.01 / N/A ms |
| `trusttunnel-h3` | 355.8 MB/s (348–384) | N/A | N/A | 644.1 MB/s (641–675) | N/A | N/A | 4.50 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1451.8 MB/s (1435–1611) | 537.1 MB/s (518–572) | +170.3% | 1867.6 MB/s (1657–1960) | 1101.9 MB/s (987–1208) | +69.5% | 4.44 / 4.59 ms |
| `ss-chacha20` | 1000.3 MB/s (846–1016) | 467.2 MB/s (450–476) | +114.1% | 1252.2 MB/s (1096–1319) | 841.4 MB/s (822–906) | +48.8% | 4.39 / 4.10 ms |
| `ss-2022` | 1524.3 MB/s (1330–1671) | 991.7 MB/s (960–1051) | +53.7% | 2065.7 MB/s (1925–2184) | 1505.1 MB/s (1447–1648) | +37.2% | 4.05 / 5.87 ms |
| `ss-2022-multi` | 1640.6 MB/s (1326–1676) | 1018.3 MB/s (856–1056) | +61.1% | 2047.0 MB/s (1752–2129) | 1518.5 MB/s (1412–1585) | +34.8% | 4.27 / 5.33 ms |
| `vless-plain` | 3451.5 MB/s (3437–3710) | 3199.1 MB/s (3020–3502) | +7.9% | 3935.3 MB/s (3637–4182) | 2102.7 MB/s (1863–2385) | +87.2% | 4.11 / 4.89 ms |
| `vless-tls-vision` | 1323.4 MB/s (1269–1413) | 576.6 MB/s (537–615) | +129.5% | 1780.3 MB/s (1757–1871) | 1105.3 MB/s (1065–1208) | +61.1% | 7.62 / 13.46 ms |
| `vless-reality-vision` | 1306.9 MB/s (1292–1478) | **FAIL** | SOCKS5 reply error: b'\x05\x01\x00\x01\x00\x00\x00\x00\x00\x00' | 1808.6 MB/s (1744–1918) | **FAIL** | — | 13.69 / FAIL |
| `trojan-tls` | 1416.0 MB/s (1363–1567) | 564.5 MB/s (544–586) | +150.8% | 2014.4 MB/s (1918–2056) | 1123.4 MB/s (956–1227) | +79.3% | 9.06 / 14.18 ms |
| `hysteria2` | 419.0 MB/s (402–442) | 314.1 MB/s (296–326) | +33.4% | 407.4 MB/s (400–422) | 292.7 MB/s (284–301) | +39.2% | 4.71 / 4.67 ms |
| `snell-v6` | 1274.7 MB/s (1141–1319) | 508.6 MB/s (480–540) | +150.6% | 1784.0 MB/s (1742–1802) | 950.1 MB/s (911–1005) | +87.8% | 6.45 / 5.10 ms |
| `vmess` | 1054.4 MB/s (890–1173) | 485.2 MB/s (469–523) | +117.3% | 1511.9 MB/s (1466–1577) | 950.2 MB/s (915–1034) | +59.1% | 4.92 / 6.25 ms |
| `anytls` | 1052.3 MB/s (810–1242) | 969.8 MB/s (926–991) | +8.5% | 1669.7 MB/s (1420–1773) | 1356.1 MB/s (1312–1366) | +23.1% | 3.84 / 9.57 ms |
| `tuic` | 325.8 MB/s (304–346) | 245.5 MB/s (243–248) | +32.7% | 368.9 MB/s (353–369) | 257.9 MB/s (254–259) | +43.0% | 4.19 / 4.76 ms |
| `naive` | 1027.6 MB/s (930–1105) | **FAIL** | timed out | 946.5 MB/s (893–983) | **FAIL** | — | 4.53 / FAIL |
| `http` | 3511.1 MB/s (3344–3535) | 3443.6 MB/s (3293–3621) | +2.0% | 3993.8 MB/s (3972–4204) | 3913.6 MB/s (3760–4077) | +2.0% | 5.42 / 4.44 ms |
| `socks` | 3498.3 MB/s (3127–3636) | 713.8 MB/s (557–750) | +390.1% | 4102.3 MB/s (3860–4171) | 3953.9 MB/s (1976–4161) | +3.8% | 5.13 / 5.57 ms |
| `shadowtls` | 1405.6 MB/s (1270–1649) | 373.8 MB/s (364–390) | +276.0% | 1814.2 MB/s (1727–1929) | 621.8 MB/s (598–638) | +191.8% | 3.59 / 28.01 ms |
| `shadowtls-ss2022` | 1629.1 MB/s (1375–1673) | 471.4 MB/s (465–498) | +245.6% | 2116.3 MB/s (1900–2220) | 718.4 MB/s (709–738) | +194.6% | 4.38 / 30.13 ms |
| `shadowtls-snell-v6` | 1285.1 MB/s (1151–1298) | 354.4 MB/s (331–362) | +262.6% | 1772.7 MB/s (1674–1793) | 571.5 MB/s (431–613) | +210.2% | 5.34 / 31.83 ms |
| `shadowtls-vless-plain` | 3511.5 MB/s (3357–3652) | 419.0 MB/s (410–436) | +738.1% | 4082.6 MB/s (4064–4129) | 689.1 MB/s (679–704) | +492.4% | 4.85 / 32.53 ms |
| `shadowtls-vmess` | 1026.3 MB/s (796–1147) | 355.5 MB/s (341–377) | +188.7% | 1516.9 MB/s (1471–1556) | 577.3 MB/s (539–588) | +162.7% | 4.80 / 32.08 ms |
| `shadowtls-trojan` | 1463.7 MB/s (1284–1511) | 357.5 MB/s (331–370) | +309.5% | 1984.0 MB/s (1869–2057) | 614.1 MB/s (579–628) | +223.1% | 9.52 / 38.47 ms |
| `trusttunnel-h2` | 812.2 MB/s (760–845) | N/A | N/A | 1350.6 MB/s (1248–1402) | N/A | N/A | 4.01 / N/A ms |
| `trusttunnel-h3` | 355.8 MB/s (348–384) | N/A | N/A | 644.1 MB/s (641–675) | N/A | N/A | 4.50 / N/A ms |
