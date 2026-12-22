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
| `ss-aes256` | **1502.0 MB/s (1204–1616)** | 412.9 MB/s (393–423) | +263.8% | **1915.6 MB/s (1726–1956)** | 783.8 MB/s (755–888) | +144.4% | 4.99 / 5.93 ms |
| `ss-chacha20` | **1017.6 MB/s (788–1058)** | 415.5 MB/s (385–421) | +144.9% | **1333.4 MB/s (1248–1347)** | 728.6 MB/s (672–747) | +83.0% | 4.01 / 4.63 ms |
| `ss-2022` | **1482.9 MB/s (1380–1546)** | 874.7 MB/s (816–900) | +69.5% | **1956.3 MB/s (1737–2053)** | 1359.2 MB/s (1247–1397) | +43.9% | 4.12 / 5.71 ms |
| `ss-2022-multi` | **1539.8 MB/s (1448–1677)** | 889.6 MB/s (863–902) | +73.1% | **1992.9 MB/s (1927–2020)** | 1313.7 MB/s (1129–1373) | +51.7% | 4.65 / 5.73 ms |
| `vless-plain` | **3439.9 MB/s (3064–3462)** | 2079.0 MB/s (1868–2266) | +65.5% | **3809.1 MB/s (3679–3929)** | 2823.9 MB/s (2327–2965) | +34.9% | 5.08 / 5.24 ms |
| `vless-tls-vision` | **1273.4 MB/s (1229–1364)** | 509.8 MB/s (493–608) | +149.8% | **1708.6 MB/s (1619–1783)** | 858.5 MB/s (826–906) | +99.0% | 7.60 / 15.41 ms |
| `vless-reality-vision` | **1254.6 MB/s (1208–1314)** | 467.4 MB/s (447–514) | +168.4% | **1714.0 MB/s (1603–1819)** | 788.7 MB/s (715–859) | +117.3% | 9.51 / 37.20 ms |
| `trojan-tls` | **1351.4 MB/s (1281–1507)** | 527.7 MB/s (515–571) | +156.1% | **1960.7 MB/s (1909–1972)** | 842.4 MB/s (791–919) | +132.8% | 9.78 / 12.00 ms |
| `hysteria2` | **346.0 MB/s (319–384)** | 275.9 MB/s (261–291) | +25.4% | **374.4 MB/s (367–383)** | 277.2 MB/s (262–302) | +35.1% | 4.72 / 5.05 ms |
| `snell-v6` | **1123.7 MB/s (952–1333)** | 379.5 MB/s (354–403) | +196.1% | **1714.2 MB/s (1638–1798)** | 687.8 MB/s (659–715) | +149.2% | 4.24 / 10.23 ms |
| `vmess` | **1064.4 MB/s (939–1118)** | 469.2 MB/s (439–495) | +126.9% | **1505.6 MB/s (1432–1554)** | 836.1 MB/s (824–853) | +80.1% | 4.66 / 7.60 ms |
| `anytls` | **1130.5 MB/s (785–1557)** | 565.0 MB/s (528–644) | +100.1% | **1491.9 MB/s (1294–1674)** | 1002.1 MB/s (840–1017) | +48.9% | 4.89 / 11.91 ms |
| `tuic` | **291.8 MB/s (265–297)** | 287.3 MB/s (276–292) | +1.5% | **330.3 MB/s (320–341)** | 269.8 MB/s (261–283) | +22.4% | 4.51 / 5.81 ms |
| `naive` | **748.0 MB/s (686–836)** | 295.4 MB/s (270–311) | +153.2% | **617.7 MB/s (579–747)** | 384.5 MB/s (377–389) | +60.6% | 4.70 / 10.08 ms |
| `http` | **3047.3 MB/s (2915–3067)** | 3020.3 MB/s (2897–3256) | +0.9% | **3904.2 MB/s (3753–4211)** | 3463.9 MB/s (3093–3799) | +12.7% | 4.16 / 7.31 ms |
| `socks` | **3040.8 MB/s (2902–3473)** | 3243.9 MB/s (3021–3353) | -6.3% | **3840.2 MB/s (3679–4130)** | 3189.0 MB/s (3068–3594) | +20.4% | 4.37 / 6.49 ms |
| `shadowtls` | **524.1 MB/s (511–575)** | 241.2 MB/s (223–245) | +117.3% | **810.3 MB/s (806–820)** | 411.8 MB/s (338–445) | +96.7% | 30.07 / 35.12 ms |
| `shadowtls-ss2022` | **534.5 MB/s (499–540)** | 364.9 MB/s (331–379) | +46.5% | **826.3 MB/s (762–835)** | 615.4 MB/s (582–660) | +34.3% | 27.57 / 34.97 ms |
| `shadowtls-snell-v6` | **529.3 MB/s (505–589)** | 291.6 MB/s (282–330) | +81.5% | **808.6 MB/s (764–811)** | 513.8 MB/s (493–532) | +57.4% | 30.15 / 34.48 ms |
| `shadowtls-vless-plain` | **458.2 MB/s (453–491)** | 414.2 MB/s (389–471) | +10.6% | **745.8 MB/s (731–865)** | 732.6 MB/s (717–760) | +1.8% | 29.02 / 34.50 ms |
| `shadowtls-vmess` | **564.2 MB/s (551–626)** | 288.1 MB/s (282–337) | +95.8% | **770.1 MB/s (744–794)** | 459.6 MB/s (455–472) | +67.6% | 26.84 / 32.32 ms |
| `shadowtls-trojan` | **511.0 MB/s (415–535)** | 322.5 MB/s (300–326) | +58.5% | **813.5 MB/s (809–837)** | 458.0 MB/s (384–488) | +77.6% | 31.47 / 50.56 ms |
| `trusttunnel-h2` | **809.8 MB/s (764–819)** | - | - | **1294.2 MB/s (1225–1320)** | - | - | 4.81 / - ms |
| `trusttunnel-h3` | **302.3 MB/s (287–329)** | - | - | **609.9 MB/s (595–613)** | - | - | 4.95 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1502.0 MB/s (1204–1616) | 753.1 MB/s (680–792) | +99.5% | 1915.6 MB/s (1726–1956) | 1271.2 MB/s (1189–1355) | +50.7% |
| `ss-chacha20` | 1017.6 MB/s (788–1058) | 689.2 MB/s (553–699) | +47.6% | 1333.4 MB/s (1248–1347) | 1044.9 MB/s (1012–1113) | +27.6% |
| `ss-2022` | 1482.9 MB/s (1380–1546) | 763.4 MB/s (722–782) | +94.2% | 1956.3 MB/s (1737–2053) | 1568.1 MB/s (1476–1628) | +24.8% |
| `ss-2022-multi` | 1539.8 MB/s (1448–1677) | N/A | N/A | 1992.9 MB/s (1927–2020) | N/A | N/A |
| `vless-plain` | 3439.9 MB/s (3064–3462) | 1971.2 MB/s (1897–2161) | +74.5% | 3809.1 MB/s (3679–3929) | 3251.2 MB/s (3204–3368) | +17.2% |
| `vless-tls-vision` | 1273.4 MB/s (1229–1364) | 879.5 MB/s (837–1005) | +44.8% | 1708.6 MB/s (1619–1783) | 1420.2 MB/s (1381–1493) | +20.3% |
| `vless-reality-vision` | 1254.6 MB/s (1208–1314) | 742.0 MB/s (640–926) | +69.1% | 1714.0 MB/s (1603–1819) | 1310.5 MB/s (1257–1345) | +30.8% |
| `trojan-tls` | 1351.4 MB/s (1281–1507) | 832.3 MB/s (777–1036) | +62.4% | 1960.7 MB/s (1909–1972) | 1515.4 MB/s (1378–1569) | +29.4% |
| `hysteria2` | 346.0 MB/s (319–384) | 250.0 MB/s (245–266) | +38.4% | 374.4 MB/s (367–383) | 307.5 MB/s (295–319) | +21.8% |
| `snell-v6` | 1123.7 MB/s (952–1333) | 787.5 MB/s (537–871) | +42.7% | 1714.2 MB/s (1638–1798) | 1339.4 MB/s (1220–1393) | +28.0% |
| `vmess` | 1064.4 MB/s (939–1118) | N/A | N/A | 1505.6 MB/s (1432–1554) | N/A | N/A |
| `anytls` | 1130.5 MB/s (785–1557) | N/A | N/A | 1491.9 MB/s (1294–1674) | N/A | N/A |
| `tuic` | 291.8 MB/s (265–297) | N/A | N/A | 330.3 MB/s (320–341) | N/A | N/A |
| `naive` | 748.0 MB/s (686–836) | N/A | N/A | 617.7 MB/s (579–747) | N/A | N/A |
| `http` | 3047.3 MB/s (2915–3067) | N/A | N/A | 3904.2 MB/s (3753–4211) | N/A | N/A |
| `socks` | 3040.8 MB/s (2902–3473) | N/A | N/A | 3840.2 MB/s (3679–4130) | N/A | N/A |
| `shadowtls` | 524.1 MB/s (511–575) | N/A | N/A | 810.3 MB/s (806–820) | N/A | N/A |
| `shadowtls-ss2022` | 534.5 MB/s (499–540) | N/A | N/A | 826.3 MB/s (762–835) | N/A | N/A |
| `shadowtls-snell-v6` | 529.3 MB/s (505–589) | N/A | N/A | 808.6 MB/s (764–811) | N/A | N/A |
| `shadowtls-vless-plain` | 458.2 MB/s (453–491) | N/A | N/A | 745.8 MB/s (731–865) | N/A | N/A |
| `shadowtls-vmess` | 564.2 MB/s (551–626) | N/A | N/A | 770.1 MB/s (744–794) | N/A | N/A |
| `shadowtls-trojan` | 511.0 MB/s (415–535) | N/A | N/A | 813.5 MB/s (809–837) | N/A | N/A |
| `trusttunnel-h2` | 809.8 MB/s (764–819) | N/A | N/A | 1294.2 MB/s (1225–1320) | N/A | N/A |
| `trusttunnel-h3` | 302.3 MB/s (287–329) | N/A | N/A | 609.9 MB/s (595–613) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 809.8 MB/s (764–819) | 320.5 MB/s (312–349) | +152.6% | 1294.2 MB/s (1225–1320) | 403.5 MB/s (400–439) | +220.7% | 4.81 / 4.92 ms | 0.875 / 4.656 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1502.0 MB/s (1204–1616) | 815.0 MB/s (766–842) | +84.3% | 1915.6 MB/s (1726–1956) | 1411.9 MB/s (1356–1444) | +35.7% | 4.99 / 5.78 ms |
| `ss-chacha20` | 1017.6 MB/s (788–1058) | 745.8 MB/s (717–796) | +36.4% | 1333.4 MB/s (1248–1347) | 1147.2 MB/s (1084–1159) | +16.2% | 4.01 / 5.34 ms |
| `ss-2022` | 1482.9 MB/s (1380–1546) | 1170.7 MB/s (1155–1221) | +26.7% | 1956.3 MB/s (1737–2053) | 1672.9 MB/s (1570–1759) | +16.9% | 4.12 / 4.82 ms |
| `ss-2022-multi` | 1539.8 MB/s (1448–1677) | 1108.0 MB/s (882–1126) | +39.0% | 1992.9 MB/s (1927–2020) | 1673.6 MB/s (1614–1734) | +19.1% | 4.65 / 5.56 ms |
| `vless-plain` | 3439.9 MB/s (3064–3462) | 1592.3 MB/s (1548–1667) | +116.0% | 3809.1 MB/s (3679–3929) | 2611.8 MB/s (2466–2679) | +45.8% | 5.08 / 4.15 ms |
| `vless-tls-vision` | 1273.4 MB/s (1229–1364) | 821.0 MB/s (737–892) | +55.1% | 1708.6 MB/s (1619–1783) | 1403.5 MB/s (1340–1453) | +21.7% | 7.60 / 8.91 ms |
| `vless-reality-vision` | 1254.6 MB/s (1208–1314) | N/A | N/A | 1714.0 MB/s (1603–1819) | N/A | N/A | 9.51 / N/A ms |
| `trojan-tls` | 1351.4 MB/s (1281–1507) | 1016.8 MB/s (801–1072) | +32.9% | 1960.7 MB/s (1909–1972) | 1596.2 MB/s (1563–1616) | +22.8% | 9.78 / 9.77 ms |
| `hysteria2` | 346.0 MB/s (319–384) | 352.2 MB/s (342–396) | -1.8% | 374.4 MB/s (367–383) | 367.5 MB/s (353–377) | +1.9% | 4.72 / 4.59 ms |
| `snell-v6` | 1123.7 MB/s (952–1333) | 900.1 MB/s (796–1010) | +24.8% | 1714.2 MB/s (1638–1798) | 1382.2 MB/s (1316–1423) | +24.0% | 4.24 / 5.43 ms |
| `vmess` | 1064.4 MB/s (939–1118) | N/A | N/A | 1505.6 MB/s (1432–1554) | N/A | N/A | 4.66 / N/A ms |
| `anytls` | 1130.5 MB/s (785–1557) | N/A | N/A | 1491.9 MB/s (1294–1674) | N/A | N/A | 4.89 / N/A ms |
| `tuic` | 291.8 MB/s (265–297) | N/A | N/A | 330.3 MB/s (320–341) | N/A | N/A | 4.51 / N/A ms |
| `naive` | 748.0 MB/s (686–836) | N/A | N/A | 617.7 MB/s (579–747) | N/A | N/A | 4.70 / N/A ms |
| `http` | 3047.3 MB/s (2915–3067) | N/A | N/A | 3904.2 MB/s (3753–4211) | N/A | N/A | 4.16 / N/A ms |
| `socks` | 3040.8 MB/s (2902–3473) | N/A | N/A | 3840.2 MB/s (3679–4130) | N/A | N/A | 4.37 / N/A ms |
| `shadowtls` | 524.1 MB/s (511–575) | N/A | N/A | 810.3 MB/s (806–820) | N/A | N/A | 30.07 / N/A ms |
| `shadowtls-ss2022` | 534.5 MB/s (499–540) | N/A | N/A | 826.3 MB/s (762–835) | N/A | N/A | 27.57 / N/A ms |
| `shadowtls-snell-v6` | 529.3 MB/s (505–589) | N/A | N/A | 808.6 MB/s (764–811) | N/A | N/A | 30.15 / N/A ms |
| `shadowtls-vless-plain` | 458.2 MB/s (453–491) | N/A | N/A | 745.8 MB/s (731–865) | N/A | N/A | 29.02 / N/A ms |
| `shadowtls-vmess` | 564.2 MB/s (551–626) | N/A | N/A | 770.1 MB/s (744–794) | N/A | N/A | 26.84 / N/A ms |
| `shadowtls-trojan` | 511.0 MB/s (415–535) | N/A | N/A | 813.5 MB/s (809–837) | N/A | N/A | 31.47 / N/A ms |
| `trusttunnel-h2` | 809.8 MB/s (764–819) | N/A | N/A | 1294.2 MB/s (1225–1320) | N/A | N/A | 4.81 / N/A ms |
| `trusttunnel-h3` | 302.3 MB/s (287–329) | N/A | N/A | 609.9 MB/s (595–613) | N/A | N/A | 4.95 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1502.0 MB/s (1204–1616) | 563.8 MB/s (540–658) | +166.4% | 1915.6 MB/s (1726–1956) | 1081.4 MB/s (1073–1145) | +77.1% | 4.99 / 6.06 ms |
| `ss-chacha20` | 1017.6 MB/s (788–1058) | 482.1 MB/s (449–587) | +111.1% | 1333.4 MB/s (1248–1347) | 868.3 MB/s (817–898) | +53.6% | 4.01 / 5.33 ms |
| `ss-2022` | 1482.9 MB/s (1380–1546) | 970.2 MB/s (877–1092) | +52.8% | 1956.3 MB/s (1737–2053) | 1509.0 MB/s (1380–1604) | +29.6% | 4.12 / 5.55 ms |
| `ss-2022-multi` | 1539.8 MB/s (1448–1677) | 893.9 MB/s (889–931) | +72.3% | 1992.9 MB/s (1927–2020) | 1556.2 MB/s (1364–1606) | +28.1% | 4.65 / 6.16 ms |
| `vless-plain` | 3439.9 MB/s (3064–3462) | 3165.3 MB/s (3073–3402) | +8.7% | 3809.1 MB/s (3679–3929) | 3651.8 MB/s (3585–4059) | +4.3% | 5.08 / 4.79 ms |
| `vless-tls-vision` | 1273.4 MB/s (1229–1364) | 553.9 MB/s (495–593) | +129.9% | 1708.6 MB/s (1619–1783) | 1071.7 MB/s (960–1215) | +59.4% | 7.60 / 10.82 ms |
| `vless-reality-vision` | 1254.6 MB/s (1208–1314) | 587.4 MB/s (503–612) | +113.6% | 1714.0 MB/s (1603–1819) | 1038.7 MB/s (1013–1127) | +65.0% | 9.51 / 17.10 ms |
| `trojan-tls` | 1351.4 MB/s (1281–1507) | 538.8 MB/s (486–582) | +150.8% | 1960.7 MB/s (1909–1972) | 1096.1 MB/s (1034–1158) | +78.9% | 9.78 / 10.57 ms |
| `hysteria2` | 346.0 MB/s (319–384) | 278.6 MB/s (263–292) | +24.2% | 374.4 MB/s (367–383) | 258.2 MB/s (253–264) | +45.0% | 4.72 / 6.40 ms |
| `snell-v6` | 1123.7 MB/s (952–1333) | 527.7 MB/s (434–603) | +112.9% | 1714.2 MB/s (1638–1798) | 956.9 MB/s (923–988) | +79.1% | 4.24 / 5.97 ms |
| `vmess` | 1064.4 MB/s (939–1118) | 474.0 MB/s (440–548) | +124.6% | 1505.6 MB/s (1432–1554) | 931.8 MB/s (806–966) | +61.6% | 4.66 / 7.37 ms |
| `anytls` | 1130.5 MB/s (785–1557) | 986.6 MB/s (895–995) | +14.6% | 1491.9 MB/s (1294–1674) | 1299.1 MB/s (1175–1367) | +14.8% | 4.89 / 7.34 ms |
| `tuic` | 291.8 MB/s (265–297) | 219.6 MB/s (213–223) | +32.8% | 330.3 MB/s (320–341) | 228.6 MB/s (220–239) | +44.5% | 4.51 / 5.58 ms |
| `naive` | 748.0 MB/s (686–836) | 499.2 MB/s (453–524) | +49.9% | 617.7 MB/s (579–747) | 422.9 MB/s (384–512) | +46.1% | 4.70 / 7.88 ms |
| `http` | 3047.3 MB/s (2915–3067) | 3379.1 MB/s (2863–3473) | -9.8% | 3904.2 MB/s (3753–4211) | 3907.7 MB/s (3604–4039) | -0.1% | 4.16 / 4.89 ms |
| `socks` | 3040.8 MB/s (2902–3473) | 3292.6 MB/s (2973–3382) | -7.6% | 3840.2 MB/s (3679–4130) | 1695.8 MB/s (1447–3115) | +126.4% | 4.37 / 5.05 ms |
| `shadowtls` | 524.1 MB/s (511–575) | 375.4 MB/s (340–380) | +39.6% | 810.3 MB/s (806–820) | 616.6 MB/s (613–630) | +31.4% | 30.07 / 26.47 ms |
| `shadowtls-ss2022` | 534.5 MB/s (499–540) | 493.3 MB/s (485–500) | +8.4% | 826.3 MB/s (762–835) | 732.0 MB/s (701–759) | +12.9% | 27.57 / 32.50 ms |
| `shadowtls-snell-v6` | 529.3 MB/s (505–589) | 345.0 MB/s (335–368) | +53.4% | 808.6 MB/s (764–811) | 573.7 MB/s (551–607) | +41.0% | 30.15 / 30.47 ms |
| `shadowtls-vless-plain` | 458.2 MB/s (453–491) | 435.8 MB/s (414–445) | +5.2% | 745.8 MB/s (731–865) | 725.0 MB/s (697–749) | +2.9% | 29.02 / 26.61 ms |
| `shadowtls-vmess` | 564.2 MB/s (551–626) | 367.2 MB/s (322–378) | +53.7% | 770.1 MB/s (744–794) | 583.1 MB/s (562–596) | +32.1% | 26.84 / 33.78 ms |
| `shadowtls-trojan` | 511.0 MB/s (415–535) | 353.1 MB/s (346–395) | +44.7% | 813.5 MB/s (809–837) | 585.4 MB/s (575–617) | +39.0% | 31.47 / 37.31 ms |
| `trusttunnel-h2` | 809.8 MB/s (764–819) | N/A | N/A | 1294.2 MB/s (1225–1320) | N/A | N/A | 4.81 / N/A ms |
| `trusttunnel-h3` | 302.3 MB/s (287–329) | N/A | N/A | 609.9 MB/s (595–613) | N/A | N/A | 4.95 / N/A ms |
