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
| `ss-aes256` | **1509.0 MB/s (1287–1690)** | 428.5 MB/s (381–466) | +252.2% | **1917.1 MB/s (1727–2021)** | 809.2 MB/s (784–835) | +136.9% | 4.41 / 6.35 ms |
| `ss-chacha20` | **933.4 MB/s (802–1033)** | 427.1 MB/s (383–470) | +118.5% | **1184.9 MB/s (1138–1323)** | 708.3 MB/s (671–738) | +67.3% | 4.12 / 5.59 ms |
| `ss-2022` | **1387.6 MB/s (1333–1643)** | 826.0 MB/s (798–829) | +68.0% | **1886.1 MB/s (1885–2073)** | 1101.2 MB/s (978–1202) | +71.3% | 4.67 / 7.04 ms |
| `ss-2022-multi` | **1535.8 MB/s (1357–1692)** | 942.5 MB/s (886–1071) | +62.9% | **1993.3 MB/s (1775–2086)** | 1413.3 MB/s (1242–1453) | +41.0% | 3.92 / 6.07 ms |
| `vless-plain` | **3488.2 MB/s (3442–3557)** | 2098.5 MB/s (1929–2175) | +66.2% | **3989.0 MB/s (3870–4051)** | 2968.3 MB/s (2561–3191) | +34.4% | 3.78 / 6.48 ms |
| `vless-tls-vision` | **1269.2 MB/s (1179–1302)** | 495.7 MB/s (463–520) | +156.0% | **1842.4 MB/s (1779–1896)** | 878.4 MB/s (792–921) | +109.7% | 6.40 / 18.60 ms |
| `vless-reality-vision` | **715.0 MB/s (696–1067)** | 520.0 MB/s (465–634) | +37.5% | **1597.6 MB/s (1469–1641)** | 809.9 MB/s (753–839) | +97.3% | 9.57 / 37.09 ms |
| `trojan-tls` | **1421.5 MB/s (1333–1587)** | 549.9 MB/s (489–565) | +158.5% | **2065.9 MB/s (1990–2081)** | 922.9 MB/s (859–964) | +123.8% | 11.01 / 14.56 ms |
| `hysteria2` | **370.3 MB/s (335–388)** | 268.7 MB/s (243–280) | +37.8% | **357.0 MB/s (351–382)** | 260.8 MB/s (258–273) | +36.9% | 4.34 / 6.11 ms |
| `snell-v6` | **1268.1 MB/s (1011–1390)** | 385.0 MB/s (339–412) | +229.4% | **1786.8 MB/s (1771–1868)** | 715.9 MB/s (694–751) | +149.6% | 6.06 / 6.63 ms |
| `vmess` | **984.5 MB/s (893–1156)** | 480.0 MB/s (425–574) | +105.1% | **1524.0 MB/s (1455–1531)** | 853.2 MB/s (785–865) | +78.6% | 4.06 / 8.84 ms |
| `anytls` | **1105.0 MB/s (824–1329)** | 577.0 MB/s (536–647) | +91.5% | **1609.9 MB/s (1552–1683)** | 957.6 MB/s (917–986) | +68.1% | 3.52 / 8.56 ms |
| `tuic` | **263.6 MB/s (255–300)** | 279.5 MB/s (262–294) | -5.7% | **303.1 MB/s (297–340)** | 265.9 MB/s (261–291) | +14.0% | 4.33 / 4.43 ms |
| `naive` | **966.1 MB/s (802–1028)** | 298.6 MB/s (277–308) | +223.5% | **890.2 MB/s (852–951)** | 374.2 MB/s (367–386) | +137.9% | 4.31 / 10.59 ms |
| `http` | **3441.6 MB/s (3106–3580)** | 3220.2 MB/s (2978–3469) | +6.9% | **4095.6 MB/s (3831–4258)** | 3740.2 MB/s (3138–3934) | +9.5% | 4.68 / 4.62 ms |
| `socks` | **3352.8 MB/s (2928–3542)** | 3096.9 MB/s (3026–3215) | +8.3% | **4076.5 MB/s (3922–4208)** | 3640.3 MB/s (3169–3853) | +12.0% | 4.88 / 6.09 ms |
| `shadowtls` | **1491.5 MB/s (1296–1538)** | 250.6 MB/s (239–263) | +495.2% | **2027.5 MB/s (1768–2051)** | 433.9 MB/s (425–449) | +367.2% | 4.47 / 51.67 ms |
| `shadowtls-ss2022` | **1514.7 MB/s (1365–1549)** | 362.1 MB/s (327–376) | +318.3% | **1985.9 MB/s (1872–2084)** | 591.7 MB/s (572–636) | +235.6% | 4.41 / 50.70 ms |
| `shadowtls-snell-v6` | **1230.6 MB/s (1089–1401)** | 276.9 MB/s (247–305) | +344.4% | **1755.8 MB/s (1701–1803)** | 496.3 MB/s (485–503) | +253.8% | 4.65 / 53.42 ms |
| `shadowtls-vless-plain` | **3242.6 MB/s (2808–3552)** | 447.4 MB/s (444–488) | +624.8% | **3744.8 MB/s (3451–4074)** | 761.9 MB/s (688–797) | +391.5% | 4.93 / 55.27 ms |
| `shadowtls-vmess` | **1125.9 MB/s (859–1138)** | 278.8 MB/s (260–288) | +303.9% | **1511.9 MB/s (1412–1531)** | 445.1 MB/s (441–456) | +239.7% | 4.65 / 53.38 ms |
| `shadowtls-trojan` | **1509.5 MB/s (1282–1633)** | 313.5 MB/s (301–321) | +381.6% | **1971.3 MB/s (1939–2047)** | 518.9 MB/s (512–535) | +279.9% | 8.64 / 62.01 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1509.0 MB/s (1287–1690) | 778.7 MB/s (572–789) | +93.8% | 1917.1 MB/s (1727–2021) | 1246.6 MB/s (1165–1316) | +53.8% |
| `ss-chacha20` | 933.4 MB/s (802–1033) | 692.5 MB/s (623–700) | +34.8% | 1184.9 MB/s (1138–1323) | 1110.8 MB/s (1046–1126) | +6.7% |
| `ss-2022` | 1387.6 MB/s (1333–1643) | 785.0 MB/s (727–937) | +76.8% | 1886.1 MB/s (1885–2073) | 1616.6 MB/s (1513–1634) | +16.7% |
| `ss-2022-multi` | 1535.8 MB/s (1357–1692) | N/A | N/A | 1993.3 MB/s (1775–2086) | N/A | N/A |
| `vless-plain` | 3488.2 MB/s (3442–3557) | 1998.7 MB/s (1945–2175) | +74.5% | 3989.0 MB/s (3870–4051) | 3167.3 MB/s (2910–3259) | +25.9% |
| `vless-tls-vision` | 1269.2 MB/s (1179–1302) | 992.7 MB/s (726–1023) | +27.9% | 1842.4 MB/s (1779–1896) | 1482.9 MB/s (1453–1542) | +24.2% |
| `vless-reality-vision` | 715.0 MB/s (696–1067) | N/A | N/A | 1597.6 MB/s (1469–1641) | N/A | N/A |
| `trojan-tls` | 1421.5 MB/s (1333–1587) | 819.5 MB/s (788–1034) | +73.5% | 2065.9 MB/s (1990–2081) | 1500.5 MB/s (1437–1574) | +37.7% |
| `hysteria2` | 370.3 MB/s (335–388) | 258.1 MB/s (235–269) | +43.5% | 357.0 MB/s (351–382) | 309.2 MB/s (308–314) | +15.5% |
| `snell-v6` | 1268.1 MB/s (1011–1390) | 648.6 MB/s (608–824) | +95.5% | 1786.8 MB/s (1771–1868) | 1300.7 MB/s (1196–1352) | +37.4% |
| `vmess` | 984.5 MB/s (893–1156) | N/A | N/A | 1524.0 MB/s (1455–1531) | N/A | N/A |
| `anytls` | 1105.0 MB/s (824–1329) | N/A | N/A | 1609.9 MB/s (1552–1683) | N/A | N/A |
| `tuic` | 263.6 MB/s (255–300) | N/A | N/A | 303.1 MB/s (297–340) | N/A | N/A |
| `naive` | 966.1 MB/s (802–1028) | N/A | N/A | 890.2 MB/s (852–951) | N/A | N/A |
| `http` | 3441.6 MB/s (3106–3580) | N/A | N/A | 4095.6 MB/s (3831–4258) | N/A | N/A |
| `socks` | 3352.8 MB/s (2928–3542) | N/A | N/A | 4076.5 MB/s (3922–4208) | N/A | N/A |
| `shadowtls` | 1491.5 MB/s (1296–1538) | N/A | N/A | 2027.5 MB/s (1768–2051) | N/A | N/A |
| `shadowtls-ss2022` | 1514.7 MB/s (1365–1549) | N/A | N/A | 1985.9 MB/s (1872–2084) | N/A | N/A |
| `shadowtls-snell-v6` | 1230.6 MB/s (1089–1401) | N/A | N/A | 1755.8 MB/s (1701–1803) | N/A | N/A |
| `shadowtls-vless-plain` | 3242.6 MB/s (2808–3552) | N/A | N/A | 3744.8 MB/s (3451–4074) | N/A | N/A |
| `shadowtls-vmess` | 1125.9 MB/s (859–1138) | N/A | N/A | 1511.9 MB/s (1412–1531) | N/A | N/A |
| `shadowtls-trojan` | 1509.5 MB/s (1282–1633) | N/A | N/A | 1971.3 MB/s (1939–2047) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1509.0 MB/s (1287–1690) | 791.7 MB/s (782–825) | +90.6% | 1917.1 MB/s (1727–2021) | 1422.6 MB/s (1398–1491) | +34.8% | 4.41 / 3.63 ms |
| `ss-chacha20` | 933.4 MB/s (802–1033) | 674.7 MB/s (664–676) | +38.3% | 1184.9 MB/s (1138–1323) | 1140.7 MB/s (1075–1153) | +3.9% | 4.12 / 5.12 ms |
| `ss-2022` | 1387.6 MB/s (1333–1643) | 1209.3 MB/s (1025–1236) | +14.7% | 1886.1 MB/s (1885–2073) | 1699.4 MB/s (1654–1743) | +11.0% | 4.67 / 4.11 ms |
| `ss-2022-multi` | 1535.8 MB/s (1357–1692) | 1040.3 MB/s (1015–1074) | +47.6% | 1993.3 MB/s (1775–2086) | 1674.6 MB/s (1642–1732) | +19.0% | 3.92 / 4.34 ms |
| `vless-plain` | 3488.2 MB/s (3442–3557) | 1561.9 MB/s (1545–1643) | +123.3% | 3989.0 MB/s (3870–4051) | 2555.9 MB/s (2428–2763) | +56.1% | 3.78 / 5.43 ms |
| `vless-tls-vision` | 1269.2 MB/s (1179–1302) | 785.2 MB/s (744–835) | +61.6% | 1842.4 MB/s (1779–1896) | 1380.5 MB/s (1363–1416) | +33.5% | 6.40 / 9.29 ms |
| `vless-reality-vision` | 715.0 MB/s (696–1067) | N/A | N/A | 1597.6 MB/s (1469–1641) | N/A | N/A | 9.57 / N/A ms |
| `trojan-tls` | 1421.5 MB/s (1333–1587) | 1029.8 MB/s (986–1055) | +38.0% | 2065.9 MB/s (1990–2081) | 1516.5 MB/s (1503–1608) | +36.2% | 11.01 / 8.29 ms |
| `hysteria2` | 370.3 MB/s (335–388) | 372.0 MB/s (317–391) | -0.5% | 357.0 MB/s (351–382) | 351.3 MB/s (315–375) | +1.6% | 4.34 / 4.70 ms |
| `snell-v6` | 1268.1 MB/s (1011–1390) | 806.5 MB/s (772–815) | +57.2% | 1786.8 MB/s (1771–1868) | 1380.4 MB/s (1326–1402) | +29.4% | 6.06 / 5.63 ms |
| `vmess` | 984.5 MB/s (893–1156) | N/A | N/A | 1524.0 MB/s (1455–1531) | N/A | N/A | 4.06 / N/A ms |
| `anytls` | 1105.0 MB/s (824–1329) | N/A | N/A | 1609.9 MB/s (1552–1683) | N/A | N/A | 3.52 / N/A ms |
| `tuic` | 263.6 MB/s (255–300) | N/A | N/A | 303.1 MB/s (297–340) | N/A | N/A | 4.33 / N/A ms |
| `naive` | 966.1 MB/s (802–1028) | N/A | N/A | 890.2 MB/s (852–951) | N/A | N/A | 4.31 / N/A ms |
| `http` | 3441.6 MB/s (3106–3580) | N/A | N/A | 4095.6 MB/s (3831–4258) | N/A | N/A | 4.68 / N/A ms |
| `socks` | 3352.8 MB/s (2928–3542) | N/A | N/A | 4076.5 MB/s (3922–4208) | N/A | N/A | 4.88 / N/A ms |
| `shadowtls` | 1491.5 MB/s (1296–1538) | N/A | N/A | 2027.5 MB/s (1768–2051) | N/A | N/A | 4.47 / N/A ms |
| `shadowtls-ss2022` | 1514.7 MB/s (1365–1549) | N/A | N/A | 1985.9 MB/s (1872–2084) | N/A | N/A | 4.41 / N/A ms |
| `shadowtls-snell-v6` | 1230.6 MB/s (1089–1401) | N/A | N/A | 1755.8 MB/s (1701–1803) | N/A | N/A | 4.65 / N/A ms |
| `shadowtls-vless-plain` | 3242.6 MB/s (2808–3552) | N/A | N/A | 3744.8 MB/s (3451–4074) | N/A | N/A | 4.93 / N/A ms |
| `shadowtls-vmess` | 1125.9 MB/s (859–1138) | N/A | N/A | 1511.9 MB/s (1412–1531) | N/A | N/A | 4.65 / N/A ms |
| `shadowtls-trojan` | 1509.5 MB/s (1282–1633) | N/A | N/A | 1971.3 MB/s (1939–2047) | N/A | N/A | 8.64 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1509.0 MB/s (1287–1690) | 593.0 MB/s (444–643) | +154.5% | 1917.1 MB/s (1727–2021) | 1101.3 MB/s (1011–1157) | +74.1% | 4.41 / 4.40 ms |
| `ss-chacha20` | 933.4 MB/s (802–1033) | 498.2 MB/s (439–549) | +87.4% | 1184.9 MB/s (1138–1323) | 902.9 MB/s (823–954) | +31.2% | 4.12 / 5.03 ms |
| `ss-2022` | 1387.6 MB/s (1333–1643) | 903.9 MB/s (769–1008) | +53.5% | 1886.1 MB/s (1885–2073) | 1525.5 MB/s (1494–1594) | +23.6% | 4.67 / 6.00 ms |
| `ss-2022-multi` | 1535.8 MB/s (1357–1692) | 982.7 MB/s (933–1085) | +56.3% | 1993.3 MB/s (1775–2086) | 1556.0 MB/s (1383–1613) | +28.1% | 3.92 / 5.18 ms |
| `vless-plain` | 3488.2 MB/s (3442–3557) | 3347.1 MB/s (3208–3448) | +4.2% | 3989.0 MB/s (3870–4051) | 3799.0 MB/s (3320–4117) | +5.0% | 3.78 / 4.74 ms |
| `vless-tls-vision` | 1269.2 MB/s (1179–1302) | 568.3 MB/s (503–607) | +123.3% | 1842.4 MB/s (1779–1896) | 1112.2 MB/s (1031–1144) | +65.7% | 6.40 / 11.85 ms |
| `vless-reality-vision` | 715.0 MB/s (696–1067) | N/A | N/A | 1597.6 MB/s (1469–1641) | N/A | N/A | 9.57 / N/A ms |
| `trojan-tls` | 1421.5 MB/s (1333–1587) | 540.5 MB/s (513–566) | +163.0% | 2065.9 MB/s (1990–2081) | 1051.9 MB/s (1046–1173) | +96.4% | 11.01 / 8.13 ms |
| `hysteria2` | 370.3 MB/s (335–388) | 277.8 MB/s (274–286) | +33.3% | 357.0 MB/s (351–382) | 253.1 MB/s (244–258) | +41.1% | 4.34 / 4.86 ms |
| `snell-v6` | 1268.1 MB/s (1011–1390) | 517.3 MB/s (392–596) | +145.2% | 1786.8 MB/s (1771–1868) | 975.8 MB/s (947–1003) | +83.1% | 6.06 / 6.11 ms |
| `vmess` | 984.5 MB/s (893–1156) | 505.7 MB/s (401–560) | +94.7% | 1524.0 MB/s (1455–1531) | 989.9 MB/s (846–1009) | +54.0% | 4.06 / 5.31 ms |
| `anytls` | 1105.0 MB/s (824–1329) | 971.2 MB/s (778–1008) | +13.8% | 1609.9 MB/s (1552–1683) | 1262.8 MB/s (1204–1368) | +27.5% | 3.52 / 7.98 ms |
| `tuic` | 263.6 MB/s (255–300) | 218.6 MB/s (212–220) | +20.6% | 303.1 MB/s (297–340) | 232.9 MB/s (228–247) | +30.1% | 4.33 / 4.87 ms |
| `naive` | 966.1 MB/s (802–1028) | N/A | N/A | 890.2 MB/s (852–951) | N/A | N/A | 4.31 / N/A ms |
| `http` | 3441.6 MB/s (3106–3580) | 3291.0 MB/s (3069–3374) | +4.6% | 4095.6 MB/s (3831–4258) | 3842.1 MB/s (3551–4037) | +6.6% | 4.68 / 4.55 ms |
| `socks` | 3352.8 MB/s (2928–3542) | 699.7 MB/s (529–764) | +379.2% | 4076.5 MB/s (3922–4208) | 1988.5 MB/s (1924–3872) | +105.0% | 4.88 / 4.98 ms |
| `shadowtls` | 1491.5 MB/s (1296–1538) | 367.6 MB/s (343–374) | +305.7% | 2027.5 MB/s (1768–2051) | 609.2 MB/s (586–628) | +232.8% | 4.47 / 42.25 ms |
| `shadowtls-ss2022` | 1514.7 MB/s (1365–1549) | 499.1 MB/s (455–504) | +203.5% | 1985.9 MB/s (1872–2084) | 701.1 MB/s (685–731) | +183.2% | 4.41 / 42.86 ms |
| `shadowtls-snell-v6` | 1230.6 MB/s (1089–1401) | 347.6 MB/s (322–358) | +254.1% | 1755.8 MB/s (1701–1803) | 566.4 MB/s (507–572) | +210.0% | 4.65 / 53.21 ms |
| `shadowtls-vless-plain` | 3242.6 MB/s (2808–3552) | 397.0 MB/s (347–420) | +716.7% | 3744.8 MB/s (3451–4074) | 657.8 MB/s (644–695) | +469.3% | 4.93 / 52.23 ms |
| `shadowtls-vmess` | 1125.9 MB/s (859–1138) | 354.2 MB/s (315–389) | +217.9% | 1511.9 MB/s (1412–1531) | 565.8 MB/s (529–572) | +167.2% | 4.65 / 49.92 ms |
| `shadowtls-trojan` | 1509.5 MB/s (1282–1633) | 346.7 MB/s (313–357) | +335.4% | 1971.3 MB/s (1939–2047) | 563.7 MB/s (550–595) | +249.7% | 8.64 / 59.47 ms |
