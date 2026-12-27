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
| `ss-aes256` | **1999.5 MB/s (1771–2122)** | 600.8 MB/s (551–641) | +232.8% | **2475.9 MB/s (2223–2517)** | 1081.4 MB/s (969–1101) | +129.0% | 3.44 / 4.73 ms |
| `ss-chacha20` | **1274.3 MB/s (1089–1291)** | 564.9 MB/s (531–589) | +125.6% | **1421.6 MB/s (1371–1499)** | 786.7 MB/s (769–922) | +80.7% | 2.88 / 5.22 ms |
| `ss-2022` | **2160.8 MB/s (1933–2359)** | 1238.0 MB/s (1102–1337) | +74.5% | **2757.4 MB/s (2723–2876)** | 1616.7 MB/s (1558–1725) | +70.6% | 4.25 / 4.23 ms |
| `ss-2022-multi` | **2273.7 MB/s (1904–2353)** | 1145.9 MB/s (1114–1303) | +98.4% | **2649.4 MB/s (2261–2830)** | 1736.8 MB/s (1464–1818) | +52.5% | 4.00 / 4.55 ms |
| `vless-plain` | **4244.7 MB/s (4108–4294)** | 2740.0 MB/s (2707–2830) | +54.9% | **5150.2 MB/s (4759–5293)** | 3402.7 MB/s (2930–3557) | +51.4% | 3.85 / 3.91 ms |
| `vless-tls-vision` | **1966.6 MB/s (1896–2217)** | 699.4 MB/s (687–718) | +181.2% | **2660.1 MB/s (2588–2747)** | 1136.5 MB/s (1044–1173) | +134.0% | 5.57 / 19.14 ms |
| `vless-reality-vision` | **1809.6 MB/s (1708–1847)** | 686.0 MB/s (635–723) | +163.8% | **2432.1 MB/s (2359–2487)** | 1058.9 MB/s (1013–1181) | +129.7% | 6.75 / 20.24 ms |
| `trojan-tls` | **2016.5 MB/s (1894–2100)** | 750.7 MB/s (701–763) | +168.6% | **2693.2 MB/s (2478–2820)** | 1191.2 MB/s (1150–1256) | +126.1% | 6.66 / 14.42 ms |
| `hysteria2` | **493.6 MB/s (446–529)** | 401.8 MB/s (353–414) | +22.9% | **495.9 MB/s (480–504)** | 384.8 MB/s (369–394) | +28.9% | 3.26 / 4.79 ms |
| `snell-v6` | **1552.9 MB/s (1540–1563)** | 459.6 MB/s (446–503) | +237.9% | **2454.8 MB/s (2370–2512)** | 947.0 MB/s (880–986) | +159.2% | 5.15 / 3.89 ms |
| `vmess` | **1349.4 MB/s (1302–1367)** | 611.0 MB/s (563–641) | +120.8% | **2030.0 MB/s (1783–2077)** | 1085.9 MB/s (1077–1225) | +86.9% | 3.60 / 5.37 ms |
| `anytls` | **1468.1 MB/s (998–1763)** | 744.4 MB/s (696–784) | +97.2% | **2130.7 MB/s (1919–2177)** | 1289.0 MB/s (1269–1382) | +65.3% | 4.13 / 9.16 ms |
| `tuic` | **430.5 MB/s (399–453)** | 390.9 MB/s (389–403) | +10.1% | **469.8 MB/s (452–474)** | 404.1 MB/s (379–428) | +16.2% | 3.59 / 3.75 ms |
| `naive` | **1133.5 MB/s (1065–1375)** | 443.7 MB/s (431–454) | +155.5% | **1422.5 MB/s (1354–1459)** | 560.4 MB/s (546–566) | +153.8% | 3.27 / 8.80 ms |
| `http` | **4488.8 MB/s (4089–4549)** | 4198.3 MB/s (2524–4414) | +6.9% | **5105.6 MB/s (4637–5238)** | 4328.0 MB/s (3875–4786) | +18.0% | 3.45 / 4.94 ms |
| `socks` | **4399.4 MB/s (4179–4468)** | 4161.9 MB/s (4032–4277) | +5.7% | **5318.3 MB/s (4745–5487)** | 4923.6 MB/s (4808–5130) | +8.0% | 4.68 / 5.38 ms |
| `shadowtls` | **681.2 MB/s (679–820)** | 335.4 MB/s (323–368) | +103.1% | **1060.7 MB/s (994–1110)** | 539.6 MB/s (533–580) | +96.6% | 20.55 / 24.29 ms |
| `shadowtls-ss2022` | **665.5 MB/s (647–746)** | 464.1 MB/s (457–496) | +43.4% | **1060.4 MB/s (1041–1092)** | 805.8 MB/s (784–811) | +31.6% | 20.00 / 24.46 ms |
| `shadowtls-snell-v6` | **641.8 MB/s (635–656)** | 372.0 MB/s (363–376) | +72.5% | **1022.0 MB/s (1009–1087)** | 668.4 MB/s (628–696) | +52.9% | 21.42 / 19.50 ms |
| `shadowtls-vless-plain` | **584.8 MB/s (571–604)** | 575.2 MB/s (557–589) | +1.7% | **1012.5 MB/s (949–1042)** | 1034.1 MB/s (1012–1070) | -2.1% | 17.06 / 27.07 ms |
| `shadowtls-vmess` | **669.1 MB/s (619–679)** | 363.9 MB/s (343–387) | +83.9% | **1009.9 MB/s (991–1027)** | 617.4 MB/s (596–636) | +63.6% | 21.11 / 26.94 ms |
| `shadowtls-trojan` | **642.7 MB/s (635–656)** | 413.9 MB/s (410–433) | +55.3% | **1054.8 MB/s (1023–1098)** | 694.6 MB/s (677–733) | +51.9% | 19.91 / 31.89 ms |
| `trusttunnel-h2` | **1064.8 MB/s (1043–1096)** | - | - | **1721.0 MB/s (1678–1815)** | - | - | 3.78 / - ms |
| `trusttunnel-h3` | **463.6 MB/s (439–506)** | - | - | **859.7 MB/s (843–876)** | - | - | 3.42 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1999.5 MB/s (1771–2122) | 966.3 MB/s (768–1071) | +106.9% | 2475.9 MB/s (2223–2517) | 1892.4 MB/s (1844–2058) | +30.8% |
| `ss-chacha20` | 1274.3 MB/s (1089–1291) | 782.8 MB/s (653–801) | +62.8% | 1421.6 MB/s (1371–1499) | 1347.4 MB/s (1292–1412) | +5.5% |
| `ss-2022` | 2160.8 MB/s (1933–2359) | 1260.0 MB/s (1167–1439) | +71.5% | 2757.4 MB/s (2723–2876) | 2289.0 MB/s (2261–2424) | +20.5% |
| `ss-2022-multi` | 2273.7 MB/s (1904–2353) | N/A | N/A | 2649.4 MB/s (2261–2830) | N/A | N/A |
| `vless-plain` | 4244.7 MB/s (4108–4294) | 2848.9 MB/s (2689–3013) | +49.0% | 5150.2 MB/s (4759–5293) | 4262.8 MB/s (4048–4512) | +20.8% |
| `vless-tls-vision` | 1966.6 MB/s (1896–2217) | 1393.3 MB/s (1200–1564) | +41.2% | 2660.1 MB/s (2588–2747) | 2334.8 MB/s (2283–2401) | +13.9% |
| `vless-reality-vision` | 1809.6 MB/s (1708–1847) | 1177.7 MB/s (1068–1384) | +53.6% | 2432.1 MB/s (2359–2487) | 1942.7 MB/s (1864–2091) | +25.2% |
| `trojan-tls` | 2016.5 MB/s (1894–2100) | 1351.7 MB/s (1291–1492) | +49.2% | 2693.2 MB/s (2478–2820) | 2259.1 MB/s (2198–2412) | +19.2% |
| `hysteria2` | 493.6 MB/s (446–529) | 435.4 MB/s (394–449) | +13.4% | 495.9 MB/s (480–504) | 497.4 MB/s (496–501) | -0.3% |
| `snell-v6` | 1552.9 MB/s (1540–1563) | 1162.9 MB/s (973–1243) | +33.5% | 2454.8 MB/s (2370–2512) | 1956.8 MB/s (1790–1976) | +25.5% |
| `vmess` | 1349.4 MB/s (1302–1367) | N/A | N/A | 2030.0 MB/s (1783–2077) | N/A | N/A |
| `anytls` | 1468.1 MB/s (998–1763) | N/A | N/A | 2130.7 MB/s (1919–2177) | N/A | N/A |
| `tuic` | 430.5 MB/s (399–453) | N/A | N/A | 469.8 MB/s (452–474) | N/A | N/A |
| `naive` | 1133.5 MB/s (1065–1375) | N/A | N/A | 1422.5 MB/s (1354–1459) | N/A | N/A |
| `http` | 4488.8 MB/s (4089–4549) | N/A | N/A | 5105.6 MB/s (4637–5238) | N/A | N/A |
| `socks` | 4399.4 MB/s (4179–4468) | N/A | N/A | 5318.3 MB/s (4745–5487) | N/A | N/A |
| `shadowtls` | 681.2 MB/s (679–820) | N/A | N/A | 1060.7 MB/s (994–1110) | N/A | N/A |
| `shadowtls-ss2022` | 665.5 MB/s (647–746) | N/A | N/A | 1060.4 MB/s (1041–1092) | N/A | N/A |
| `shadowtls-snell-v6` | 641.8 MB/s (635–656) | N/A | N/A | 1022.0 MB/s (1009–1087) | N/A | N/A |
| `shadowtls-vless-plain` | 584.8 MB/s (571–604) | N/A | N/A | 1012.5 MB/s (949–1042) | N/A | N/A |
| `shadowtls-vmess` | 669.1 MB/s (619–679) | N/A | N/A | 1009.9 MB/s (991–1027) | N/A | N/A |
| `shadowtls-trojan` | 642.7 MB/s (635–656) | N/A | N/A | 1054.8 MB/s (1023–1098) | N/A | N/A |
| `trusttunnel-h2` | 1064.8 MB/s (1043–1096) | N/A | N/A | 1721.0 MB/s (1678–1815) | N/A | N/A |
| `trusttunnel-h3` | 463.6 MB/s (439–506) | N/A | N/A | 859.7 MB/s (843–876) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1064.8 MB/s (1043–1096) | 484.0 MB/s (418–508) | +120.0% | 1721.0 MB/s (1678–1815) | 584.5 MB/s (569–616) | +194.4% | 3.78 / 4.82 ms | 0.594 / 3.188 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1999.5 MB/s (1771–2122) | 1306.8 MB/s (1240–1383) | +53.0% | 2475.9 MB/s (2223–2517) | 2142.9 MB/s (2066–2195) | +15.5% | 3.44 / 3.75 ms |
| `ss-chacha20` | 1274.3 MB/s (1089–1291) | 966.2 MB/s (926–999) | +31.9% | 1421.6 MB/s (1371–1499) | 1361.7 MB/s (1355–1465) | +4.4% | 2.88 / 3.27 ms |
| `ss-2022` | 2160.8 MB/s (1933–2359) | 1693.1 MB/s (1650–1952) | +27.6% | 2757.4 MB/s (2723–2876) | 2597.3 MB/s (2557–2620) | +6.2% | 4.25 / 3.62 ms |
| `ss-2022-multi` | 2273.7 MB/s (1904–2353) | 1638.5 MB/s (1607–1919) | +38.8% | 2649.4 MB/s (2261–2830) | 2612.4 MB/s (2545–2671) | +1.4% | 4.00 / 5.35 ms |
| `vless-plain` | 4244.7 MB/s (4108–4294) | 2144.8 MB/s (2115–2188) | +97.9% | 5150.2 MB/s (4759–5293) | 2951.8 MB/s (1536–3132) | +74.5% | 3.85 / 3.59 ms |
| `vless-tls-vision` | 1966.6 MB/s (1896–2217) | 1264.1 MB/s (1166–1327) | +55.6% | 2660.1 MB/s (2588–2747) | 2071.1 MB/s (2012–2151) | +28.4% | 5.57 / 7.67 ms |
| `vless-reality-vision` | 1809.6 MB/s (1708–1847) | N/A | N/A | 2432.1 MB/s (2359–2487) | N/A | N/A | 6.75 / N/A ms |
| `trojan-tls` | 2016.5 MB/s (1894–2100) | 1644.0 MB/s (1596–1704) | +22.7% | 2693.2 MB/s (2478–2820) | 2400.2 MB/s (2277–2455) | +12.2% | 6.66 / 8.49 ms |
| `hysteria2` | 493.6 MB/s (446–529) | 488.1 MB/s (448–498) | +1.1% | 495.9 MB/s (480–504) | 470.5 MB/s (455–479) | +5.4% | 3.26 / 3.96 ms |
| `snell-v6` | 1552.9 MB/s (1540–1563) | 1337.2 MB/s (1214–1389) | +16.1% | 2454.8 MB/s (2370–2512) | 1991.2 MB/s (1920–2036) | +23.3% | 5.15 / 4.13 ms |
| `vmess` | 1349.4 MB/s (1302–1367) | N/A | N/A | 2030.0 MB/s (1783–2077) | N/A | N/A | 3.60 / N/A ms |
| `anytls` | 1468.1 MB/s (998–1763) | N/A | N/A | 2130.7 MB/s (1919–2177) | N/A | N/A | 4.13 / N/A ms |
| `tuic` | 430.5 MB/s (399–453) | N/A | N/A | 469.8 MB/s (452–474) | N/A | N/A | 3.59 / N/A ms |
| `naive` | 1133.5 MB/s (1065–1375) | N/A | N/A | 1422.5 MB/s (1354–1459) | N/A | N/A | 3.27 / N/A ms |
| `http` | 4488.8 MB/s (4089–4549) | N/A | N/A | 5105.6 MB/s (4637–5238) | N/A | N/A | 3.45 / N/A ms |
| `socks` | 4399.4 MB/s (4179–4468) | N/A | N/A | 5318.3 MB/s (4745–5487) | N/A | N/A | 4.68 / N/A ms |
| `shadowtls` | 681.2 MB/s (679–820) | N/A | N/A | 1060.7 MB/s (994–1110) | N/A | N/A | 20.55 / N/A ms |
| `shadowtls-ss2022` | 665.5 MB/s (647–746) | N/A | N/A | 1060.4 MB/s (1041–1092) | N/A | N/A | 20.00 / N/A ms |
| `shadowtls-snell-v6` | 641.8 MB/s (635–656) | N/A | N/A | 1022.0 MB/s (1009–1087) | N/A | N/A | 21.42 / N/A ms |
| `shadowtls-vless-plain` | 584.8 MB/s (571–604) | N/A | N/A | 1012.5 MB/s (949–1042) | N/A | N/A | 17.06 / N/A ms |
| `shadowtls-vmess` | 669.1 MB/s (619–679) | N/A | N/A | 1009.9 MB/s (991–1027) | N/A | N/A | 21.11 / N/A ms |
| `shadowtls-trojan` | 642.7 MB/s (635–656) | N/A | N/A | 1054.8 MB/s (1023–1098) | N/A | N/A | 19.91 / N/A ms |
| `trusttunnel-h2` | 1064.8 MB/s (1043–1096) | N/A | N/A | 1721.0 MB/s (1678–1815) | N/A | N/A | 3.78 / N/A ms |
| `trusttunnel-h3` | 463.6 MB/s (439–506) | N/A | N/A | 859.7 MB/s (843–876) | N/A | N/A | 3.42 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1999.5 MB/s (1771–2122) | 710.6 MB/s (641–754) | +181.4% | 2475.9 MB/s (2223–2517) | 1450.4 MB/s (1423–1506) | +70.7% | 3.44 / 4.53 ms |
| `ss-chacha20` | 1274.3 MB/s (1089–1291) | 605.9 MB/s (577–632) | +110.3% | 1421.6 MB/s (1371–1499) | 1114.5 MB/s (1057–1164) | +27.6% | 2.88 / 3.88 ms |
| `ss-2022` | 2160.8 MB/s (1933–2359) | 1283.7 MB/s (1266–1303) | +68.3% | 2757.4 MB/s (2723–2876) | 2095.7 MB/s (1805–2166) | +31.6% | 4.25 / 4.53 ms |
| `ss-2022-multi` | 2273.7 MB/s (1904–2353) | 1227.8 MB/s (1119–1310) | +85.2% | 2649.4 MB/s (2261–2830) | 2099.8 MB/s (2011–2135) | +26.2% | 4.00 / 3.79 ms |
| `vless-plain` | 4244.7 MB/s (4108–4294) | 4154.5 MB/s (3911–4187) | +2.2% | 5150.2 MB/s (4759–5293) | 2874.1 MB/s (2587–3132) | +79.2% | 3.85 / 3.77 ms |
| `vless-tls-vision` | 1966.6 MB/s (1896–2217) | 740.9 MB/s (691–758) | +165.4% | 2660.1 MB/s (2588–2747) | 1415.8 MB/s (1297–1583) | +87.9% | 5.57 / 6.21 ms |
| `vless-reality-vision` | 1809.6 MB/s (1708–1847) | 743.9 MB/s (697–758) | +143.3% | 2432.1 MB/s (2359–2487) | 1493.5 MB/s (1376–1583) | +62.8% | 6.75 / 7.32 ms |
| `trojan-tls` | 2016.5 MB/s (1894–2100) | 725.9 MB/s (708–790) | +177.8% | 2693.2 MB/s (2478–2820) | 1562.5 MB/s (1341–1629) | +72.4% | 6.66 / 12.00 ms |
| `hysteria2` | 493.6 MB/s (446–529) | 381.7 MB/s (360–388) | +29.3% | 495.9 MB/s (480–504) | 340.8 MB/s (334–359) | +45.5% | 3.26 / 3.78 ms |
| `snell-v6` | 1552.9 MB/s (1540–1563) | 651.4 MB/s (617–681) | +138.4% | 2454.8 MB/s (2370–2512) | 1310.8 MB/s (1262–1398) | +87.3% | 5.15 / 4.78 ms |
| `vmess` | 1349.4 MB/s (1302–1367) | 616.3 MB/s (572–734) | +118.9% | 2030.0 MB/s (1783–2077) | 1322.7 MB/s (1165–1369) | +53.5% | 3.60 / 4.44 ms |
| `anytls` | 1468.1 MB/s (998–1763) | 1249.9 MB/s (1031–1304) | +17.5% | 2130.7 MB/s (1919–2177) | 1710.6 MB/s (1620–1763) | +24.6% | 4.13 / 4.34 ms |
| `tuic` | 430.5 MB/s (399–453) | 317.0 MB/s (310–318) | +35.8% | 469.8 MB/s (452–474) | 330.8 MB/s (323–335) | +42.0% | 3.59 / 3.28 ms |
| `naive` | 1133.5 MB/s (1065–1375) | 716.7 MB/s (695–763) | +58.2% | 1422.5 MB/s (1354–1459) | 732.0 MB/s (646–815) | +94.3% | 3.27 / 4.59 ms |
| `http` | 4488.8 MB/s (4089–4549) | 4393.0 MB/s (4170–4450) | +2.2% | 5105.6 MB/s (4637–5238) | 4703.4 MB/s (2670–4993) | +8.6% | 3.45 / 3.52 ms |
| `socks` | 4399.4 MB/s (4179–4468) | 4132.4 MB/s (2396–4369) | +6.5% | 5318.3 MB/s (4745–5487) | 4730.9 MB/s (2744–5125) | +12.4% | 4.68 / 3.91 ms |
| `shadowtls` | 681.2 MB/s (679–820) | 481.9 MB/s (463–489) | +41.4% | 1060.7 MB/s (994–1110) | 792.3 MB/s (743–826) | +33.9% | 20.55 / 24.47 ms |
| `shadowtls-ss2022` | 665.5 MB/s (647–746) | 603.3 MB/s (578–618) | +10.3% | 1060.4 MB/s (1041–1092) | 943.2 MB/s (905–957) | +12.4% | 20.00 / 21.78 ms |
| `shadowtls-snell-v6` | 641.8 MB/s (635–656) | 454.6 MB/s (450–470) | +41.2% | 1022.0 MB/s (1009–1087) | 766.3 MB/s (740–776) | +33.4% | 21.42 / 25.78 ms |
| `shadowtls-vless-plain` | 584.8 MB/s (571–604) | 552.6 MB/s (527–566) | +5.8% | 1012.5 MB/s (949–1042) | 903.8 MB/s (889–920) | +12.0% | 17.06 / 24.85 ms |
| `shadowtls-vmess` | 669.1 MB/s (619–679) | 467.4 MB/s (449–487) | +43.1% | 1009.9 MB/s (991–1027) | 747.9 MB/s (740–782) | +35.0% | 21.11 / 23.03 ms |
| `shadowtls-trojan` | 642.7 MB/s (635–656) | 470.4 MB/s (456–481) | +36.7% | 1054.8 MB/s (1023–1098) | 776.5 MB/s (755–802) | +35.8% | 19.91 / 27.71 ms |
| `trusttunnel-h2` | 1064.8 MB/s (1043–1096) | N/A | N/A | 1721.0 MB/s (1678–1815) | N/A | N/A | 3.78 / N/A ms |
| `trusttunnel-h3` | 463.6 MB/s (439–506) | N/A | N/A | 859.7 MB/s (843–876) | N/A | N/A | 3.42 / N/A ms |
