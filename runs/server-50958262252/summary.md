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
| `ss-aes256` | **2056.7 MB/s (1954–2222)** | 574.8 MB/s (568–587) | +257.8% | **2533.3 MB/s (2384–2586)** | 1023.5 MB/s (982–1115) | +147.5% | 3.35 / 4.78 ms |
| `ss-chacha20` | **1203.0 MB/s (968–1277)** | 557.9 MB/s (535–612) | +115.6% | **1476.4 MB/s (1267–1588)** | 922.7 MB/s (854–979) | +60.0% | 3.38 / 4.37 ms |
| `ss-2022` | **2169.5 MB/s (1863–2291)** | 1289.0 MB/s (1045–1318) | +68.3% | **2644.4 MB/s (2568–2654)** | 1391.6 MB/s (1338–1609) | +90.0% | 3.07 / 5.77 ms |
| `ss-2022-multi` | **1851.8 MB/s (1791–2229)** | 1095.2 MB/s (1033–1235) | +69.1% | **2698.5 MB/s (2565–2849)** | 1604.7 MB/s (1487–1781) | +68.2% | 3.26 / 5.18 ms |
| `vless-plain` | **4245.0 MB/s (4043–4369)** | 2686.2 MB/s (2647–2761) | +58.0% | **5039.6 MB/s (4988–5134)** | 3648.2 MB/s (3420–3689) | +38.1% | 3.15 / 3.80 ms |
| `vless-tls-vision` | **1790.1 MB/s (1721–1868)** | 701.4 MB/s (693–724) | +155.2% | **2538.4 MB/s (2347–2578)** | 1131.0 MB/s (1124–1224) | +124.4% | 5.60 / 18.53 ms |
| `vless-reality-vision` | **1778.6 MB/s (1764–1816)** | 697.5 MB/s (661–764) | +155.0% | **2465.8 MB/s (2367–2557)** | 1035.3 MB/s (1020–1051) | +138.2% | 4.66 / 27.09 ms |
| `trojan-tls` | **2055.0 MB/s (2004–2073)** | 742.5 MB/s (712–765) | +176.8% | **2643.5 MB/s (2594–2724)** | 1229.7 MB/s (1083–1325) | +115.0% | 5.46 / 13.63 ms |
| `hysteria2` | **552.9 MB/s (469–598)** | 393.1 MB/s (389–425) | +40.7% | **528.3 MB/s (519–539)** | 371.0 MB/s (368–376) | +42.4% | 3.43 / 4.14 ms |
| `snell-v6` | **1545.7 MB/s (1523–1722)** | 495.0 MB/s (473–504) | +212.3% | **2368.0 MB/s (2304–2472)** | 869.5 MB/s (851–956) | +172.4% | 4.10 / 4.57 ms |
| `vmess` | **1178.4 MB/s (1104–1436)** | 576.8 MB/s (544–633) | +104.3% | **1954.1 MB/s (1812–1994)** | 1071.2 MB/s (936–1110) | +82.4% | 3.66 / 8.69 ms |
| `anytls` | **1428.7 MB/s (955–1459)** | 883.8 MB/s (787–1100) | +61.7% | **1997.0 MB/s (1510–2130)** | 1338.7 MB/s (1304–1484) | +49.2% | 3.66 / 6.50 ms |
| `tuic` | **438.9 MB/s (401–449)** | 405.1 MB/s (395–426) | +8.3% | **459.3 MB/s (455–473)** | 380.0 MB/s (359–415) | +20.9% | 3.10 / 5.65 ms |
| `naive` | **1191.8 MB/s (1115–1313)** | 448.1 MB/s (443–458) | +165.9% | **1054.0 MB/s (994–1147)** | 552.7 MB/s (548–564) | +90.7% | 4.01 / 7.90 ms |
| `http` | **3955.4 MB/s (3606–4396)** | 4067.3 MB/s (3867–4241) | -2.8% | **4920.0 MB/s (4646–5143)** | 4709.4 MB/s (4610–4913) | +4.5% | 3.69 / 5.19 ms |
| `socks` | **3134.7 MB/s (1613–4236)** | 4149.6 MB/s (3510–4239) | -24.5% | **4615.0 MB/s (4502–4878)** | 4664.4 MB/s (4222–4858) | -1.1% | 3.68 / 4.21 ms |
| `shadowtls` | **666.0 MB/s (639–767)** | 342.3 MB/s (318–346) | +94.6% | **1073.2 MB/s (1006–1077)** | 557.8 MB/s (476–580) | +92.4% | 20.68 / 25.00 ms |
| `shadowtls-ss2022` | **649.2 MB/s (633–686)** | 464.3 MB/s (458–473) | +39.8% | **1071.6 MB/s (1039–1101)** | 762.2 MB/s (749–786) | +40.6% | 22.35 / 25.70 ms |
| `shadowtls-snell-v6` | **636.4 MB/s (628–671)** | 384.4 MB/s (354–399) | +65.5% | **989.6 MB/s (976–1024)** | 645.6 MB/s (606–671) | +53.3% | 22.57 / 27.60 ms |
| `shadowtls-vless-plain` | **598.4 MB/s (589–617)** | 567.9 MB/s (553–576) | +5.4% | **969.3 MB/s (944–1106)** | 952.2 MB/s (945–1037) | +1.8% | 22.09 / 24.99 ms |
| `shadowtls-vmess` | **685.6 MB/s (662–756)** | 350.6 MB/s (344–383) | +95.6% | **992.6 MB/s (987–1023)** | 598.3 MB/s (584–611) | +65.9% | 22.29 / 29.57 ms |
| `shadowtls-trojan` | **626.1 MB/s (616–647)** | 414.5 MB/s (403–438) | +51.1% | **1058.7 MB/s (1012–1063)** | 696.1 MB/s (686–711) | +52.1% | 26.94 / 31.30 ms |
| `trusttunnel-h2` | **1065.1 MB/s (1040–1120)** | - | - | **1698.3 MB/s (1649–1743)** | - | - | 3.81 / - ms |
| `trusttunnel-h3` | **460.8 MB/s (428–470)** | - | - | **835.9 MB/s (784–863)** | - | - | 3.38 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2056.7 MB/s (1954–2222) | 950.4 MB/s (841–966) | +116.4% | 2533.3 MB/s (2384–2586) | 1909.0 MB/s (1869–2028) | +32.7% |
| `ss-chacha20` | 1203.0 MB/s (968–1277) | 773.1 MB/s (679–793) | +55.6% | 1476.4 MB/s (1267–1588) | 1322.0 MB/s (1215–1418) | +11.7% |
| `ss-2022` | 2169.5 MB/s (1863–2291) | 1305.9 MB/s (1282–1337) | +66.1% | 2644.4 MB/s (2568–2654) | 2342.8 MB/s (2203–2478) | +12.9% |
| `ss-2022-multi` | 1851.8 MB/s (1791–2229) | N/A | N/A | 2698.5 MB/s (2565–2849) | N/A | N/A |
| `vless-plain` | 4245.0 MB/s (4043–4369) | 2827.7 MB/s (2434–2890) | +50.1% | 5039.6 MB/s (4988–5134) | 3937.3 MB/s (3895–4177) | +28.0% |
| `vless-tls-vision` | 1790.1 MB/s (1721–1868) | 1399.1 MB/s (1321–1438) | +27.9% | 2538.4 MB/s (2347–2578) | 2188.1 MB/s (2165–2298) | +16.0% |
| `vless-reality-vision` | 1778.6 MB/s (1764–1816) | 1261.2 MB/s (1232–1297) | +41.0% | 2465.8 MB/s (2367–2557) | 1942.9 MB/s (1847–1961) | +26.9% |
| `trojan-tls` | 2055.0 MB/s (2004–2073) | 1355.1 MB/s (1317–1393) | +51.7% | 2643.5 MB/s (2594–2724) | 2363.7 MB/s (2259–2461) | +11.8% |
| `hysteria2` | 552.9 MB/s (469–598) | 430.7 MB/s (402–438) | +28.4% | 528.3 MB/s (519–539) | 477.5 MB/s (473–494) | +10.7% |
| `snell-v6` | 1545.7 MB/s (1523–1722) | 974.2 MB/s (583–1128) | +58.7% | 2368.0 MB/s (2304–2472) | 1857.9 MB/s (1721–1999) | +27.5% |
| `vmess` | 1178.4 MB/s (1104–1436) | N/A | N/A | 1954.1 MB/s (1812–1994) | N/A | N/A |
| `anytls` | 1428.7 MB/s (955–1459) | N/A | N/A | 1997.0 MB/s (1510–2130) | N/A | N/A |
| `tuic` | 438.9 MB/s (401–449) | N/A | N/A | 459.3 MB/s (455–473) | N/A | N/A |
| `naive` | 1191.8 MB/s (1115–1313) | N/A | N/A | 1054.0 MB/s (994–1147) | N/A | N/A |
| `http` | 3955.4 MB/s (3606–4396) | N/A | N/A | 4920.0 MB/s (4646–5143) | N/A | N/A |
| `socks` | 3134.7 MB/s (1613–4236) | N/A | N/A | 4615.0 MB/s (4502–4878) | N/A | N/A |
| `shadowtls` | 666.0 MB/s (639–767) | N/A | N/A | 1073.2 MB/s (1006–1077) | N/A | N/A |
| `shadowtls-ss2022` | 649.2 MB/s (633–686) | N/A | N/A | 1071.6 MB/s (1039–1101) | N/A | N/A |
| `shadowtls-snell-v6` | 636.4 MB/s (628–671) | N/A | N/A | 989.6 MB/s (976–1024) | N/A | N/A |
| `shadowtls-vless-plain` | 598.4 MB/s (589–617) | N/A | N/A | 969.3 MB/s (944–1106) | N/A | N/A |
| `shadowtls-vmess` | 685.6 MB/s (662–756) | N/A | N/A | 992.6 MB/s (987–1023) | N/A | N/A |
| `shadowtls-trojan` | 626.1 MB/s (616–647) | N/A | N/A | 1058.7 MB/s (1012–1063) | N/A | N/A |
| `trusttunnel-h2` | 1065.1 MB/s (1040–1120) | N/A | N/A | 1698.3 MB/s (1649–1743) | N/A | N/A |
| `trusttunnel-h3` | 460.8 MB/s (428–470) | N/A | N/A | 835.9 MB/s (784–863) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1065.1 MB/s (1040–1120) | 464.0 MB/s (440–471) | +129.5% | 1698.3 MB/s (1649–1743) | 601.9 MB/s (582–648) | +182.1% | 3.81 / 4.17 ms | 0.625 / 3.219 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2056.7 MB/s (1954–2222) | 1305.3 MB/s (1276–1333) | +57.6% | 2533.3 MB/s (2384–2586) | 2060.8 MB/s (1964–2155) | +22.9% | 3.35 / 4.06 ms |
| `ss-chacha20` | 1203.0 MB/s (968–1277) | 972.3 MB/s (915–976) | +23.7% | 1476.4 MB/s (1267–1588) | 1372.4 MB/s (1304–1465) | +7.6% | 3.38 / 3.50 ms |
| `ss-2022` | 2169.5 MB/s (1863–2291) | 1901.2 MB/s (1657–1928) | +14.1% | 2644.4 MB/s (2568–2654) | 2551.1 MB/s (2235–2582) | +3.7% | 3.07 / 3.72 ms |
| `ss-2022-multi` | 1851.8 MB/s (1791–2229) | 1619.3 MB/s (1565–1849) | +14.4% | 2698.5 MB/s (2565–2849) | 2431.5 MB/s (2391–2552) | +11.0% | 3.26 / 4.54 ms |
| `vless-plain` | 4245.0 MB/s (4043–4369) | 2104.6 MB/s (1935–2126) | +101.7% | 5039.6 MB/s (4988–5134) | 2917.2 MB/s (2816–3226) | +72.8% | 3.15 / 3.97 ms |
| `vless-tls-vision` | 1790.1 MB/s (1721–1868) | 1156.2 MB/s (1117–1273) | +54.8% | 2538.4 MB/s (2347–2578) | 1956.2 MB/s (1923–2061) | +29.8% | 5.60 / 8.32 ms |
| `vless-reality-vision` | 1778.6 MB/s (1764–1816) | N/A | N/A | 2465.8 MB/s (2367–2557) | N/A | N/A | 4.66 / N/A ms |
| `trojan-tls` | 2055.0 MB/s (2004–2073) | 1612.4 MB/s (1607–1658) | +27.4% | 2643.5 MB/s (2594–2724) | 2190.1 MB/s (2113–2315) | +20.7% | 5.46 / 8.60 ms |
| `hysteria2` | 552.9 MB/s (469–598) | 547.0 MB/s (492–569) | +1.1% | 528.3 MB/s (519–539) | 521.7 MB/s (500–526) | +1.3% | 3.43 / 3.49 ms |
| `snell-v6` | 1545.7 MB/s (1523–1722) | 1324.8 MB/s (1182–1372) | +16.7% | 2368.0 MB/s (2304–2472) | 1926.7 MB/s (1793–2059) | +22.9% | 4.10 / 3.92 ms |
| `vmess` | 1178.4 MB/s (1104–1436) | N/A | N/A | 1954.1 MB/s (1812–1994) | N/A | N/A | 3.66 / N/A ms |
| `anytls` | 1428.7 MB/s (955–1459) | N/A | N/A | 1997.0 MB/s (1510–2130) | N/A | N/A | 3.66 / N/A ms |
| `tuic` | 438.9 MB/s (401–449) | N/A | N/A | 459.3 MB/s (455–473) | N/A | N/A | 3.10 / N/A ms |
| `naive` | 1191.8 MB/s (1115–1313) | N/A | N/A | 1054.0 MB/s (994–1147) | N/A | N/A | 4.01 / N/A ms |
| `http` | 3955.4 MB/s (3606–4396) | N/A | N/A | 4920.0 MB/s (4646–5143) | N/A | N/A | 3.69 / N/A ms |
| `socks` | 3134.7 MB/s (1613–4236) | N/A | N/A | 4615.0 MB/s (4502–4878) | N/A | N/A | 3.68 / N/A ms |
| `shadowtls` | 666.0 MB/s (639–767) | N/A | N/A | 1073.2 MB/s (1006–1077) | N/A | N/A | 20.68 / N/A ms |
| `shadowtls-ss2022` | 649.2 MB/s (633–686) | N/A | N/A | 1071.6 MB/s (1039–1101) | N/A | N/A | 22.35 / N/A ms |
| `shadowtls-snell-v6` | 636.4 MB/s (628–671) | N/A | N/A | 989.6 MB/s (976–1024) | N/A | N/A | 22.57 / N/A ms |
| `shadowtls-vless-plain` | 598.4 MB/s (589–617) | N/A | N/A | 969.3 MB/s (944–1106) | N/A | N/A | 22.09 / N/A ms |
| `shadowtls-vmess` | 685.6 MB/s (662–756) | N/A | N/A | 992.6 MB/s (987–1023) | N/A | N/A | 22.29 / N/A ms |
| `shadowtls-trojan` | 626.1 MB/s (616–647) | N/A | N/A | 1058.7 MB/s (1012–1063) | N/A | N/A | 26.94 / N/A ms |
| `trusttunnel-h2` | 1065.1 MB/s (1040–1120) | N/A | N/A | 1698.3 MB/s (1649–1743) | N/A | N/A | 3.81 / N/A ms |
| `trusttunnel-h3` | 460.8 MB/s (428–470) | N/A | N/A | 835.9 MB/s (784–863) | N/A | N/A | 3.38 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2056.7 MB/s (1954–2222) | 719.1 MB/s (637–730) | +186.0% | 2533.3 MB/s (2384–2586) | 1379.2 MB/s (1231–1449) | +83.7% | 3.35 / 3.34 ms |
| `ss-chacha20` | 1203.0 MB/s (968–1277) | 615.8 MB/s (591–656) | +95.4% | 1476.4 MB/s (1267–1588) | 1122.6 MB/s (1051–1141) | +31.5% | 3.38 / 3.53 ms |
| `ss-2022` | 2169.5 MB/s (1863–2291) | 1260.6 MB/s (1182–1313) | +72.1% | 2644.4 MB/s (2568–2654) | 2057.1 MB/s (1696–2178) | +28.5% | 3.07 / 3.82 ms |
| `ss-2022-multi` | 1851.8 MB/s (1791–2229) | 1228.9 MB/s (1169–1321) | +50.7% | 2698.5 MB/s (2565–2849) | 2002.1 MB/s (1981–2175) | +34.8% | 3.26 / 3.59 ms |
| `vless-plain` | 4245.0 MB/s (4043–4369) | 962.7 MB/s (848–1004) | +341.0% | 5039.6 MB/s (4988–5134) | 2685.1 MB/s (2321–3165) | +87.7% | 3.15 / 3.92 ms |
| `vless-tls-vision` | 1790.1 MB/s (1721–1868) | 735.9 MB/s (679–784) | +143.3% | 2538.4 MB/s (2347–2578) | 1428.7 MB/s (1340–1534) | +77.7% | 5.60 / 11.62 ms |
| `vless-reality-vision` | 1778.6 MB/s (1764–1816) | 766.7 MB/s (729–786) | +132.0% | 2465.8 MB/s (2367–2557) | 1406.9 MB/s (1333–1492) | +75.3% | 4.66 / 16.91 ms |
| `trojan-tls` | 2055.0 MB/s (2004–2073) | 746.3 MB/s (720–766) | +175.4% | 2643.5 MB/s (2594–2724) | 1435.5 MB/s (1314–1454) | +84.2% | 5.46 / 8.60 ms |
| `hysteria2` | 552.9 MB/s (469–598) | 399.4 MB/s (391–406) | +38.4% | 528.3 MB/s (519–539) | 363.7 MB/s (361–370) | +45.2% | 3.43 / 3.16 ms |
| `snell-v6` | 1545.7 MB/s (1523–1722) | 641.0 MB/s (558–723) | +141.1% | 2368.0 MB/s (2304–2472) | 1239.2 MB/s (1147–1333) | +91.1% | 4.10 / 4.34 ms |
| `vmess` | 1178.4 MB/s (1104–1436) | 636.2 MB/s (559–689) | +85.2% | 1954.1 MB/s (1812–1994) | 1282.8 MB/s (1162–1292) | +52.3% | 3.66 / 4.79 ms |
| `anytls` | 1428.7 MB/s (955–1459) | 1253.2 MB/s (1214–1306) | +14.0% | 1997.0 MB/s (1510–2130) | 1700.7 MB/s (1623–1717) | +17.4% | 3.66 / 2.81 ms |
| `tuic` | 438.9 MB/s (401–449) | 326.6 MB/s (322–349) | +34.4% | 459.3 MB/s (455–473) | 337.6 MB/s (322–353) | +36.1% | 3.10 / 3.62 ms |
| `naive` | 1191.8 MB/s (1115–1313) | 727.3 MB/s (667–736) | +63.9% | 1054.0 MB/s (994–1147) | 552.1 MB/s (326–779) | +90.9% | 4.01 / 5.98 ms |
| `http` | 3955.4 MB/s (3606–4396) | 925.3 MB/s (727–963) | +327.5% | 4920.0 MB/s (4646–5143) | 4913.8 MB/s (4657–5164) | +0.1% | 3.69 / 3.81 ms |
| `socks` | 3134.7 MB/s (1613–4236) | 718.2 MB/s (644–949) | +336.5% | 4615.0 MB/s (4502–4878) | 2234.1 MB/s (1563–2886) | +106.6% | 3.68 / 3.38 ms |
| `shadowtls` | 666.0 MB/s (639–767) | 480.8 MB/s (461–483) | +38.5% | 1073.2 MB/s (1006–1077) | 784.5 MB/s (702–812) | +36.8% | 20.68 / 21.72 ms |
| `shadowtls-ss2022` | 649.2 MB/s (633–686) | 597.6 MB/s (574–652) | +8.6% | 1071.6 MB/s (1039–1101) | 895.4 MB/s (875–929) | +19.7% | 22.35 / 24.70 ms |
| `shadowtls-snell-v6` | 636.4 MB/s (628–671) | 450.6 MB/s (443–466) | +41.2% | 989.6 MB/s (976–1024) | 761.9 MB/s (724–764) | +29.9% | 22.57 / 25.66 ms |
| `shadowtls-vless-plain` | 598.4 MB/s (589–617) | 530.5 MB/s (530–551) | +12.8% | 969.3 MB/s (944–1106) | 926.0 MB/s (900–939) | +4.7% | 22.09 / 22.39 ms |
| `shadowtls-vmess` | 685.6 MB/s (662–756) | 468.8 MB/s (440–477) | +46.2% | 992.6 MB/s (987–1023) | 760.6 MB/s (721–777) | +30.5% | 22.29 / 25.56 ms |
| `shadowtls-trojan` | 626.1 MB/s (616–647) | 464.1 MB/s (456–472) | +34.9% | 1058.7 MB/s (1012–1063) | 771.5 MB/s (742–783) | +37.2% | 26.94 / 28.60 ms |
| `trusttunnel-h2` | 1065.1 MB/s (1040–1120) | N/A | N/A | 1698.3 MB/s (1649–1743) | N/A | N/A | 3.81 / N/A ms |
| `trusttunnel-h3` | 460.8 MB/s (428–470) | N/A | N/A | 835.9 MB/s (784–863) | N/A | N/A | 3.38 / N/A ms |
