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
| `ss-aes256` | **1499.8 MB/s (1373–1511)** | 408.2 MB/s (379–465) | +267.4% | **1796.7 MB/s (1599–1964)** | 761.5 MB/s (733–829) | +135.9% | 4.81 / 6.29 ms |
| `ss-chacha20` | **1004.7 MB/s (797–1040)** | 401.6 MB/s (381–460) | +150.2% | **1207.4 MB/s (1181–1262)** | 718.3 MB/s (659–734) | +68.1% | 3.75 / 6.85 ms |
| `ss-2022` | **1497.8 MB/s (1300–1640)** | 983.1 MB/s (867–1083) | +52.4% | **1920.3 MB/s (1857–1985)** | 1300.6 MB/s (1227–1475) | +47.6% | 4.52 / 7.19 ms |
| `ss-2022-multi` | **1538.8 MB/s (1350–1575)** | 904.4 MB/s (870–951) | +70.1% | **1910.2 MB/s (1871–1970)** | 1340.1 MB/s (1280–1381) | +42.5% | 4.57 / 6.09 ms |
| `vless-plain` | **3167.0 MB/s (3121–3553)** | 2113.3 MB/s (1851–2209) | +49.9% | **3812.0 MB/s (3780–4029)** | 2677.3 MB/s (2493–2908) | +42.4% | 3.92 / 5.04 ms |
| `vless-tls-vision` | **1279.8 MB/s (1127–1297)** | 497.5 MB/s (491–548) | +157.3% | **1788.3 MB/s (1717–1829)** | 823.0 MB/s (797–905) | +117.3% | 5.37 / 18.74 ms |
| `vless-reality-vision` | **764.9 MB/s (731–1034)** | 526.0 MB/s (493–590) | +45.4% | **1619.1 MB/s (1483–1682)** | 811.0 MB/s (744–840) | +99.6% | 12.50 / 37.55 ms |
| `trojan-tls` | **1272.1 MB/s (1218–1445)** | 520.7 MB/s (499–564) | +144.3% | **1559.6 MB/s (1399–1622)** | 918.2 MB/s (840–978) | +69.8% | 15.85 / 16.06 ms |
| `hysteria2` | **348.8 MB/s (323–400)** | 212.7 MB/s (206–217) | +64.0% | **373.8 MB/s (358–377)** | 266.9 MB/s (203–277) | +40.1% | 4.62 / 4.98 ms |
| `snell-v6` | **1296.8 MB/s (1194–1367)** | 384.1 MB/s (316–420) | +237.6% | **1699.6 MB/s (1670–1784)** | 710.5 MB/s (645–722) | +139.2% | 5.53 / 5.80 ms |
| `vmess` | **1002.5 MB/s (825–1076)** | 478.0 MB/s (420–506) | +109.7% | **1545.0 MB/s (1514–1587)** | 815.3 MB/s (806–840) | +89.5% | 4.61 / 8.03 ms |
| `anytls` | **1143.5 MB/s (745–1370)** | 553.9 MB/s (521–618) | +106.4% | **1603.4 MB/s (1479–1650)** | 1003.6 MB/s (828–1061) | +59.8% | 4.39 / 11.28 ms |
| `tuic` | **293.4 MB/s (267–323)** | 287.6 MB/s (268–292) | +2.0% | **335.9 MB/s (324–340)** | 274.6 MB/s (255–279) | +22.3% | 4.38 / 5.67 ms |
| `naive` | **964.7 MB/s (804–1001)** | 298.1 MB/s (287–310) | +223.6% | **901.9 MB/s (863–914)** | 380.2 MB/s (379–390) | +137.2% | 3.92 / 7.59 ms |
| `http` | **3126.0 MB/s (3044–3297)** | 3176.5 MB/s (3100–3432) | -1.6% | **3972.8 MB/s (3838–4043)** | 3857.5 MB/s (3664–3878) | +3.0% | 4.38 / 4.77 ms |
| `socks` | **3505.2 MB/s (3204–3591)** | 3164.0 MB/s (2949–3391) | +10.8% | **4094.4 MB/s (4009–4116)** | 3816.2 MB/s (3591–3949) | +7.3% | 4.76 / 5.63 ms |
| `shadowtls` | **1383.8 MB/s (1274–1582)** | 261.9 MB/s (241–311) | +428.5% | **1869.7 MB/s (1557–2038)** | 429.8 MB/s (413–462) | +335.0% | 3.84 / 32.15 ms |
| `shadowtls-ss2022` | **1469.7 MB/s (1268–1541)** | 365.6 MB/s (353–414) | +302.0% | **2059.7 MB/s (1863–2084)** | 637.2 MB/s (593–652) | +223.2% | 4.50 / 37.77 ms |
| `shadowtls-snell-v6` | **1046.7 MB/s (1019–1247)** | 275.9 MB/s (255–320) | +279.3% | **1785.3 MB/s (1731–1838)** | 517.6 MB/s (515–526) | +244.9% | 5.68 / 30.80 ms |
| `shadowtls-vless-plain` | **3645.5 MB/s (3314–3682)** | 411.4 MB/s (395–428) | +786.0% | **3995.1 MB/s (3964–4058)** | 769.4 MB/s (762–863) | +419.3% | 4.72 / 32.04 ms |
| `shadowtls-vmess` | **1057.1 MB/s (956–1122)** | 274.6 MB/s (268–308) | +285.0% | **1481.2 MB/s (1369–1578)** | 471.3 MB/s (441–479) | +214.3% | 5.40 / 36.16 ms |
| `shadowtls-trojan` | **1343.8 MB/s (1330–1588)** | 308.4 MB/s (294–333) | +335.7% | **1983.2 MB/s (1920–1987)** | 444.0 MB/s (439–470) | +346.7% | 9.99 / 53.35 ms |
| `trusttunnel-h2` | **814.1 MB/s (723–851)** | - | - | **1343.9 MB/s (1209–1358)** | - | - | 4.12 / - ms |
| `trusttunnel-h3` | **311.7 MB/s (295–318)** | - | - | **589.1 MB/s (563–627)** | - | - | 4.81 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1499.8 MB/s (1373–1511) | 676.1 MB/s (608–737) | +121.8% | 1796.7 MB/s (1599–1964) | 1017.6 MB/s (943–1074) | +76.6% |
| `ss-chacha20` | 1004.7 MB/s (797–1040) | 524.6 MB/s (468–663) | +91.5% | 1207.4 MB/s (1181–1262) | 1056.5 MB/s (1045–1120) | +14.3% |
| `ss-2022` | 1497.8 MB/s (1300–1640) | 926.5 MB/s (810–1066) | +61.7% | 1920.3 MB/s (1857–1985) | 1577.3 MB/s (1521–1619) | +21.7% |
| `ss-2022-multi` | 1538.8 MB/s (1350–1575) | N/A | N/A | 1910.2 MB/s (1871–1970) | N/A | N/A |
| `vless-plain` | 3167.0 MB/s (3121–3553) | 2049.1 MB/s (1783–2225) | +54.6% | 3812.0 MB/s (3780–4029) | 3186.9 MB/s (2970–3314) | +19.6% |
| `vless-tls-vision` | 1279.8 MB/s (1127–1297) | 1030.7 MB/s (734–1059) | +24.2% | 1788.3 MB/s (1717–1829) | 1439.7 MB/s (1397–1466) | +24.2% |
| `vless-reality-vision` | 764.9 MB/s (731–1034) | 722.7 MB/s (703–910) | +5.8% | 1619.1 MB/s (1483–1682) | 1293.7 MB/s (1229–1306) | +25.1% |
| `trojan-tls` | 1272.1 MB/s (1218–1445) | 768.6 MB/s (740–839) | +65.5% | 1559.6 MB/s (1399–1622) | 1538.8 MB/s (1487–1629) | +1.4% |
| `hysteria2` | 348.8 MB/s (323–400) | 250.0 MB/s (241–270) | +39.5% | 373.8 MB/s (358–377) | 311.9 MB/s (309–319) | +19.9% |
| `snell-v6` | 1296.8 MB/s (1194–1367) | 745.0 MB/s (597–866) | +74.1% | 1699.6 MB/s (1670–1784) | 1329.6 MB/s (1277–1361) | +27.8% |
| `vmess` | 1002.5 MB/s (825–1076) | N/A | N/A | 1545.0 MB/s (1514–1587) | N/A | N/A |
| `anytls` | 1143.5 MB/s (745–1370) | N/A | N/A | 1603.4 MB/s (1479–1650) | N/A | N/A |
| `tuic` | 293.4 MB/s (267–323) | N/A | N/A | 335.9 MB/s (324–340) | N/A | N/A |
| `naive` | 964.7 MB/s (804–1001) | N/A | N/A | 901.9 MB/s (863–914) | N/A | N/A |
| `http` | 3126.0 MB/s (3044–3297) | N/A | N/A | 3972.8 MB/s (3838–4043) | N/A | N/A |
| `socks` | 3505.2 MB/s (3204–3591) | N/A | N/A | 4094.4 MB/s (4009–4116) | N/A | N/A |
| `shadowtls` | 1383.8 MB/s (1274–1582) | N/A | N/A | 1869.7 MB/s (1557–2038) | N/A | N/A |
| `shadowtls-ss2022` | 1469.7 MB/s (1268–1541) | N/A | N/A | 2059.7 MB/s (1863–2084) | N/A | N/A |
| `shadowtls-snell-v6` | 1046.7 MB/s (1019–1247) | N/A | N/A | 1785.3 MB/s (1731–1838) | N/A | N/A |
| `shadowtls-vless-plain` | 3645.5 MB/s (3314–3682) | N/A | N/A | 3995.1 MB/s (3964–4058) | N/A | N/A |
| `shadowtls-vmess` | 1057.1 MB/s (956–1122) | N/A | N/A | 1481.2 MB/s (1369–1578) | N/A | N/A |
| `shadowtls-trojan` | 1343.8 MB/s (1330–1588) | N/A | N/A | 1983.2 MB/s (1920–1987) | N/A | N/A |
| `trusttunnel-h2` | 814.1 MB/s (723–851) | N/A | N/A | 1343.9 MB/s (1209–1358) | N/A | N/A |
| `trusttunnel-h3` | 311.7 MB/s (295–318) | N/A | N/A | 589.1 MB/s (563–627) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 814.1 MB/s (723–851) | 325.2 MB/s (308–339) | +150.4% | 1343.9 MB/s (1209–1358) | 413.0 MB/s (347–422) | +225.4% | 4.12 / 5.50 ms | 0.875 / 4.562 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1499.8 MB/s (1373–1511) | 817.9 MB/s (774–884) | +83.4% | 1796.7 MB/s (1599–1964) | 1422.2 MB/s (1410–1479) | +26.3% | 4.81 / 5.58 ms |
| `ss-chacha20` | 1004.7 MB/s (797–1040) | 724.0 MB/s (613–753) | +38.8% | 1207.4 MB/s (1181–1262) | 930.0 MB/s (883–935) | +29.8% | 3.75 / 5.09 ms |
| `ss-2022` | 1497.8 MB/s (1300–1640) | 1041.0 MB/s (1020–1071) | +43.9% | 1920.3 MB/s (1857–1985) | 1696.3 MB/s (1608–1725) | +13.2% | 4.52 / 4.17 ms |
| `ss-2022-multi` | 1538.8 MB/s (1350–1575) | 1049.6 MB/s (924–1144) | +46.6% | 1910.2 MB/s (1871–1970) | 1714.8 MB/s (1624–1736) | +11.4% | 4.57 / 4.66 ms |
| `vless-plain` | 3167.0 MB/s (3121–3553) | 1580.2 MB/s (1546–1729) | +100.4% | 3812.0 MB/s (3780–4029) | 2052.9 MB/s (1653–2291) | +85.7% | 3.92 / 4.94 ms |
| `vless-tls-vision` | 1279.8 MB/s (1127–1297) | 811.3 MB/s (755–856) | +57.7% | 1788.3 MB/s (1717–1829) | 1398.1 MB/s (1370–1422) | +27.9% | 5.37 / 6.34 ms |
| `vless-reality-vision` | 764.9 MB/s (731–1034) | N/A | N/A | 1619.1 MB/s (1483–1682) | N/A | N/A | 12.50 / N/A ms |
| `trojan-tls` | 1272.1 MB/s (1218–1445) | 1020.5 MB/s (970–1033) | +24.7% | 1559.6 MB/s (1399–1622) | 1542.8 MB/s (1483–1598) | +1.1% | 15.85 / 8.45 ms |
| `hysteria2` | 348.8 MB/s (323–400) | 378.6 MB/s (341–381) | -7.9% | 373.8 MB/s (358–377) | 360.7 MB/s (358–375) | +3.6% | 4.62 / 4.84 ms |
| `snell-v6` | 1296.8 MB/s (1194–1367) | 788.5 MB/s (778–811) | +64.5% | 1699.6 MB/s (1670–1784) | 1322.7 MB/s (1293–1412) | +28.5% | 5.53 / 5.36 ms |
| `vmess` | 1002.5 MB/s (825–1076) | N/A | N/A | 1545.0 MB/s (1514–1587) | N/A | N/A | 4.61 / N/A ms |
| `anytls` | 1143.5 MB/s (745–1370) | N/A | N/A | 1603.4 MB/s (1479–1650) | N/A | N/A | 4.39 / N/A ms |
| `tuic` | 293.4 MB/s (267–323) | N/A | N/A | 335.9 MB/s (324–340) | N/A | N/A | 4.38 / N/A ms |
| `naive` | 964.7 MB/s (804–1001) | N/A | N/A | 901.9 MB/s (863–914) | N/A | N/A | 3.92 / N/A ms |
| `http` | 3126.0 MB/s (3044–3297) | N/A | N/A | 3972.8 MB/s (3838–4043) | N/A | N/A | 4.38 / N/A ms |
| `socks` | 3505.2 MB/s (3204–3591) | N/A | N/A | 4094.4 MB/s (4009–4116) | N/A | N/A | 4.76 / N/A ms |
| `shadowtls` | 1383.8 MB/s (1274–1582) | N/A | N/A | 1869.7 MB/s (1557–2038) | N/A | N/A | 3.84 / N/A ms |
| `shadowtls-ss2022` | 1469.7 MB/s (1268–1541) | N/A | N/A | 2059.7 MB/s (1863–2084) | N/A | N/A | 4.50 / N/A ms |
| `shadowtls-snell-v6` | 1046.7 MB/s (1019–1247) | N/A | N/A | 1785.3 MB/s (1731–1838) | N/A | N/A | 5.68 / N/A ms |
| `shadowtls-vless-plain` | 3645.5 MB/s (3314–3682) | N/A | N/A | 3995.1 MB/s (3964–4058) | N/A | N/A | 4.72 / N/A ms |
| `shadowtls-vmess` | 1057.1 MB/s (956–1122) | N/A | N/A | 1481.2 MB/s (1369–1578) | N/A | N/A | 5.40 / N/A ms |
| `shadowtls-trojan` | 1343.8 MB/s (1330–1588) | N/A | N/A | 1983.2 MB/s (1920–1987) | N/A | N/A | 9.99 / N/A ms |
| `trusttunnel-h2` | 814.1 MB/s (723–851) | N/A | N/A | 1343.9 MB/s (1209–1358) | N/A | N/A | 4.12 / N/A ms |
| `trusttunnel-h3` | 311.7 MB/s (295–318) | N/A | N/A | 589.1 MB/s (563–627) | N/A | N/A | 4.81 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1499.8 MB/s (1373–1511) | 531.2 MB/s (471–666) | +182.3% | 1796.7 MB/s (1599–1964) | 1054.9 MB/s (979–1156) | +70.3% | 4.81 / 4.53 ms |
| `ss-chacha20` | 1004.7 MB/s (797–1040) | 405.1 MB/s (402–471) | +148.0% | 1207.4 MB/s (1181–1262) | 920.8 MB/s (863–931) | +31.1% | 3.75 / 5.29 ms |
| `ss-2022` | 1497.8 MB/s (1300–1640) | 963.9 MB/s (907–1000) | +55.4% | 1920.3 MB/s (1857–1985) | 1523.9 MB/s (1437–1582) | +26.0% | 4.52 / 6.55 ms |
| `ss-2022-multi` | 1538.8 MB/s (1350–1575) | 946.9 MB/s (898–1039) | +62.5% | 1910.2 MB/s (1871–1970) | 1562.2 MB/s (1364–1603) | +22.3% | 4.57 / 4.39 ms |
| `vless-plain` | 3167.0 MB/s (3121–3553) | 3411.0 MB/s (3271–3569) | -7.2% | 3812.0 MB/s (3780–4029) | 1732.2 MB/s (1014–2226) | +120.1% | 3.92 / 4.70 ms |
| `vless-tls-vision` | 1279.8 MB/s (1127–1297) | 568.5 MB/s (534–594) | +125.1% | 1788.3 MB/s (1717–1829) | 1071.3 MB/s (1010–1088) | +66.9% | 5.37 / 12.21 ms |
| `vless-reality-vision` | 764.9 MB/s (731–1034) | N/A | N/A | 1619.1 MB/s (1483–1682) | N/A | N/A | 12.50 / N/A ms |
| `trojan-tls` | 1272.1 MB/s (1218–1445) | 543.7 MB/s (506–585) | +134.0% | 1559.6 MB/s (1399–1622) | 1120.7 MB/s (1011–1179) | +39.2% | 15.85 / 9.87 ms |
| `hysteria2` | 348.8 MB/s (323–400) | 272.4 MB/s (268–292) | +28.1% | 373.8 MB/s (358–377) | 254.4 MB/s (251–263) | +46.9% | 4.62 / 4.38 ms |
| `snell-v6` | 1296.8 MB/s (1194–1367) | 526.5 MB/s (523–599) | +146.3% | 1699.6 MB/s (1670–1784) | 944.4 MB/s (885–1011) | +80.0% | 5.53 / 7.01 ms |
| `vmess` | 1002.5 MB/s (825–1076) | 472.9 MB/s (429–514) | +112.0% | 1545.0 MB/s (1514–1587) | 932.4 MB/s (868–956) | +65.7% | 4.61 / 6.69 ms |
| `anytls` | 1143.5 MB/s (745–1370) | 958.8 MB/s (791–1022) | +19.3% | 1603.4 MB/s (1479–1650) | 1282.3 MB/s (1249–1331) | +25.0% | 4.39 / 8.00 ms |
| `tuic` | 293.4 MB/s (267–323) | 218.4 MB/s (211–221) | +34.3% | 335.9 MB/s (324–340) | 231.5 MB/s (230–245) | +45.1% | 4.38 / 5.10 ms |
| `naive` | 964.7 MB/s (804–1001) | N/A | N/A | 901.9 MB/s (863–914) | N/A | N/A | 3.92 / N/A ms |
| `http` | 3126.0 MB/s (3044–3297) | 3165.1 MB/s (3002–3295) | -1.2% | 3972.8 MB/s (3838–4043) | 3593.4 MB/s (1710–3754) | +10.6% | 4.38 / 5.69 ms |
| `socks` | 3505.2 MB/s (3204–3591) | 3436.7 MB/s (2826–3471) | +2.0% | 4094.4 MB/s (4009–4116) | 2357.0 MB/s (2072–4041) | +73.7% | 4.76 / 4.80 ms |
| `shadowtls` | 1383.8 MB/s (1274–1582) | 352.0 MB/s (342–379) | +293.1% | 1869.7 MB/s (1557–2038) | 613.2 MB/s (584–638) | +204.9% | 3.84 / 29.70 ms |
| `shadowtls-ss2022` | 1469.7 MB/s (1268–1541) | 484.2 MB/s (478–498) | +203.5% | 2059.7 MB/s (1863–2084) | 725.8 MB/s (699–735) | +183.8% | 4.50 / 33.43 ms |
| `shadowtls-snell-v6` | 1046.7 MB/s (1019–1247) | 344.9 MB/s (330–358) | +203.5% | 1785.3 MB/s (1731–1838) | 569.3 MB/s (565–579) | +213.6% | 5.68 / 34.12 ms |
| `shadowtls-vless-plain` | 3645.5 MB/s (3314–3682) | 423.9 MB/s (411–442) | +760.0% | 3995.1 MB/s (3964–4058) | 700.2 MB/s (681–735) | +470.6% | 4.72 / 30.24 ms |
| `shadowtls-vmess` | 1057.1 MB/s (956–1122) | 356.0 MB/s (353–378) | +197.0% | 1481.2 MB/s (1369–1578) | 588.4 MB/s (572–590) | +151.7% | 5.40 / 31.26 ms |
| `shadowtls-trojan` | 1343.8 MB/s (1330–1588) | 367.0 MB/s (346–382) | +266.1% | 1983.2 MB/s (1920–1987) | 588.8 MB/s (587–616) | +236.8% | 9.99 / 28.45 ms |
| `trusttunnel-h2` | 814.1 MB/s (723–851) | N/A | N/A | 1343.9 MB/s (1209–1358) | N/A | N/A | 4.12 / N/A ms |
| `trusttunnel-h3` | 311.7 MB/s (295–318) | N/A | N/A | 589.1 MB/s (563–627) | N/A | N/A | 4.81 / N/A ms |
