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
| `ss-aes256` | **1389.0 MB/s (1242–1526)** | 457.7 MB/s (380–484) | +203.5% | **1796.1 MB/s (1675–1951)** | 819.5 MB/s (786–836) | +119.2% | 4.86 / 4.59 ms |
| `ss-chacha20` | **983.5 MB/s (790–1018)** | 399.1 MB/s (388–481) | +146.4% | **1196.8 MB/s (1092–1358)** | 708.3 MB/s (685–761) | +69.0% | 4.78 / 5.39 ms |
| `ss-2022` | **1513.1 MB/s (1340–1657)** | 919.3 MB/s (887–1050) | +64.6% | **2019.2 MB/s (1797–2129)** | 1315.9 MB/s (1215–1454) | +53.4% | 5.20 / 7.42 ms |
| `ss-2022-multi` | **1589.3 MB/s (1551–1720)** | 900.6 MB/s (865–961) | +76.5% | **1987.4 MB/s (1947–2107)** | 1388.9 MB/s (1304–1416) | +43.1% | 5.49 / 6.27 ms |
| `vless-plain` | **3407.9 MB/s (2899–3547)** | 2019.5 MB/s (1950–2241) | +68.7% | **3717.0 MB/s (3435–3969)** | 2721.4 MB/s (2617–2793) | +36.6% | 4.93 / 5.01 ms |
| `vless-tls-vision` | **1579.4 MB/s (1357–1613)** | 509.3 MB/s (446–608) | +210.1% | **1961.2 MB/s (1902–2067)** | 896.1 MB/s (790–904) | +118.9% | 11.45 / 20.21 ms |
| `vless-reality-vision` | **1284.2 MB/s (1119–1329)** | 514.0 MB/s (499–639) | +149.9% | **1758.4 MB/s (1736–1800)** | 835.8 MB/s (809–913) | +110.4% | 11.70 / 24.18 ms |
| `trojan-tls` | **1446.1 MB/s (1342–1566)** | 523.6 MB/s (516–542) | +176.2% | **1990.0 MB/s (1904–2046)** | 898.6 MB/s (821–930) | +121.5% | 8.27 / 16.59 ms |
| `hysteria2` | **323.8 MB/s (303–360)** | 277.3 MB/s (254–281) | +16.8% | **332.8 MB/s (329–344)** | 223.4 MB/s (209–269) | +49.0% | 4.58 / 7.56 ms |
| `snell-v6` | **1167.0 MB/s (1112–1354)** | 360.0 MB/s (349–411) | +224.2% | **1731.9 MB/s (1595–1792)** | 697.2 MB/s (690–729) | +148.4% | 4.98 / 8.80 ms |
| `vmess` | **953.4 MB/s (808–1027)** | 460.8 MB/s (443–500) | +106.9% | **1432.1 MB/s (1374–1457)** | 845.6 MB/s (815–863) | +69.4% | 4.29 / 8.13 ms |
| `anytls` | **977.9 MB/s (742–1196)** | 638.5 MB/s (559–649) | +53.2% | **1452.9 MB/s (1418–1679)** | 980.8 MB/s (949–1019) | +48.1% | 4.45 / 10.37 ms |
| `tuic` | **275.8 MB/s (260–287)** | 272.6 MB/s (259–302) | +1.2% | **326.6 MB/s (322–339)** | 288.2 MB/s (280–294) | +13.3% | 5.16 / 4.60 ms |
| `naive` | **884.7 MB/s (814–904)** | 298.9 MB/s (293–323) | +196.0% | **687.9 MB/s (647–698)** | 395.3 MB/s (383–452) | +74.0% | 4.49 / 8.07 ms |
| `http` | **3262.1 MB/s (2951–3629)** | 3390.6 MB/s (2925–3469) | -3.8% | **3641.2 MB/s (3425–4124)** | 3739.0 MB/s (3618–3877) | -2.6% | 5.07 / 5.66 ms |
| `socks` | **3499.9 MB/s (3112–3657)** | 2795.1 MB/s (2186–3179) | +25.2% | **3934.8 MB/s (3772–4046)** | 3537.7 MB/s (3529–3706) | +11.2% | 5.00 / 6.77 ms |
| `shadowtls` | **540.6 MB/s (511–597)** | 268.5 MB/s (242–302) | +101.3% | **840.4 MB/s (823–851)** | 438.6 MB/s (424–454) | +91.6% | 27.82 / 33.61 ms |
| `shadowtls-ss2022` | **540.0 MB/s (505–551)** | 385.6 MB/s (356–422) | +40.0% | **837.1 MB/s (812–847)** | 622.9 MB/s (607–645) | +34.4% | 22.04 / 31.62 ms |
| `shadowtls-snell-v6` | **482.4 MB/s (472–548)** | 289.2 MB/s (273–305) | +66.8% | **804.3 MB/s (783–818)** | 522.0 MB/s (485–526) | +54.1% | 28.87 / 36.45 ms |
| `shadowtls-vless-plain` | **454.3 MB/s (437–475)** | 429.2 MB/s (405–461) | +5.9% | **799.9 MB/s (748–826)** | 790.0 MB/s (760–856) | +1.3% | 27.08 / 34.84 ms |
| `shadowtls-vmess` | **553.3 MB/s (543–596)** | 278.2 MB/s (257–302) | +98.9% | **779.7 MB/s (746–794)** | 404.3 MB/s (391–424) | +92.8% | 26.26 / 43.10 ms |
| `shadowtls-trojan` | **522.8 MB/s (484–541)** | 297.5 MB/s (276–322) | +75.8% | **836.4 MB/s (821–855)** | 465.0 MB/s (444–510) | +79.9% | 36.78 / 44.06 ms |
| `trusttunnel-h2` | **839.1 MB/s (735–877)** | - | - | **1306.5 MB/s (1267–1327)** | - | - | 4.18 / - ms |
| `trusttunnel-h3` | **315.2 MB/s (290–339)** | - | - | **595.3 MB/s (533–638)** | - | - | 4.96 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1389.0 MB/s (1242–1526) | 685.9 MB/s (548–764) | +102.5% | 1796.1 MB/s (1675–1951) | 1274.8 MB/s (1159–1315) | +40.9% |
| `ss-chacha20` | 983.5 MB/s (790–1018) | 515.7 MB/s (512–633) | +90.7% | 1196.8 MB/s (1092–1358) | 1087.5 MB/s (1057–1103) | +10.0% |
| `ss-2022` | 1513.1 MB/s (1340–1657) | 970.6 MB/s (878–1063) | +55.9% | 2019.2 MB/s (1797–2129) | 1627.5 MB/s (1455–1640) | +24.1% |
| `ss-2022-multi` | 1589.3 MB/s (1551–1720) | N/A | N/A | 1987.4 MB/s (1947–2107) | N/A | N/A |
| `vless-plain` | 3407.9 MB/s (2899–3547) | 2157.3 MB/s (2122–2745) | +58.0% | 3717.0 MB/s (3435–3969) | 3225.4 MB/s (2953–3274) | +15.2% |
| `vless-tls-vision` | 1579.4 MB/s (1357–1613) | 758.8 MB/s (643–966) | +108.1% | 1961.2 MB/s (1902–2067) | 1512.2 MB/s (1455–1579) | +29.7% |
| `vless-reality-vision` | 1284.2 MB/s (1119–1329) | 710.9 MB/s (628–893) | +80.7% | 1758.4 MB/s (1736–1800) | 1258.0 MB/s (1240–1277) | +39.8% |
| `trojan-tls` | 1446.1 MB/s (1342–1566) | 1019.9 MB/s (895–1085) | +41.8% | 1990.0 MB/s (1904–2046) | 1513.2 MB/s (1440–1585) | +31.5% |
| `hysteria2` | 323.8 MB/s (303–360) | 250.5 MB/s (224–262) | +29.2% | 332.8 MB/s (329–344) | 297.7 MB/s (294–304) | +11.8% |
| `snell-v6` | 1167.0 MB/s (1112–1354) | 663.3 MB/s (585–840) | +75.9% | 1731.9 MB/s (1595–1792) | 1331.8 MB/s (1277–1464) | +30.0% |
| `vmess` | 953.4 MB/s (808–1027) | N/A | N/A | 1432.1 MB/s (1374–1457) | N/A | N/A |
| `anytls` | 977.9 MB/s (742–1196) | N/A | N/A | 1452.9 MB/s (1418–1679) | N/A | N/A |
| `tuic` | 275.8 MB/s (260–287) | N/A | N/A | 326.6 MB/s (322–339) | N/A | N/A |
| `naive` | 884.7 MB/s (814–904) | N/A | N/A | 687.9 MB/s (647–698) | N/A | N/A |
| `http` | 3262.1 MB/s (2951–3629) | N/A | N/A | 3641.2 MB/s (3425–4124) | N/A | N/A |
| `socks` | 3499.9 MB/s (3112–3657) | N/A | N/A | 3934.8 MB/s (3772–4046) | N/A | N/A |
| `shadowtls` | 540.6 MB/s (511–597) | N/A | N/A | 840.4 MB/s (823–851) | N/A | N/A |
| `shadowtls-ss2022` | 540.0 MB/s (505–551) | N/A | N/A | 837.1 MB/s (812–847) | N/A | N/A |
| `shadowtls-snell-v6` | 482.4 MB/s (472–548) | N/A | N/A | 804.3 MB/s (783–818) | N/A | N/A |
| `shadowtls-vless-plain` | 454.3 MB/s (437–475) | N/A | N/A | 799.9 MB/s (748–826) | N/A | N/A |
| `shadowtls-vmess` | 553.3 MB/s (543–596) | N/A | N/A | 779.7 MB/s (746–794) | N/A | N/A |
| `shadowtls-trojan` | 522.8 MB/s (484–541) | N/A | N/A | 836.4 MB/s (821–855) | N/A | N/A |
| `trusttunnel-h2` | 839.1 MB/s (735–877) | N/A | N/A | 1306.5 MB/s (1267–1327) | N/A | N/A |
| `trusttunnel-h3` | 315.2 MB/s (290–339) | N/A | N/A | 595.3 MB/s (533–638) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 839.1 MB/s (735–877) | 312.9 MB/s (309–370) | +168.1% | 1306.5 MB/s (1267–1327) | 408.8 MB/s (396–419) | +219.6% | 4.18 / 4.71 ms | 0.875 / 4.750 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1389.0 MB/s (1242–1526) | 784.4 MB/s (747–883) | +77.1% | 1796.1 MB/s (1675–1951) | 1408.7 MB/s (1393–1446) | +27.5% | 4.86 / 4.43 ms |
| `ss-chacha20` | 983.5 MB/s (790–1018) | 744.5 MB/s (729–789) | +32.1% | 1196.8 MB/s (1092–1358) | 1126.5 MB/s (1099–1202) | +6.2% | 4.78 / 5.05 ms |
| `ss-2022` | 1513.1 MB/s (1340–1657) | 1122.1 MB/s (1056–1176) | +34.8% | 2019.2 MB/s (1797–2129) | 1674.7 MB/s (1581–1694) | +20.6% | 5.20 / 5.72 ms |
| `ss-2022-multi` | 1589.3 MB/s (1551–1720) | 1052.6 MB/s (1013–1125) | +51.0% | 1987.4 MB/s (1947–2107) | 1692.1 MB/s (1668–1754) | +17.5% | 5.49 / 4.27 ms |
| `vless-plain` | 3407.9 MB/s (2899–3547) | 795.5 MB/s (682–825) | +328.4% | 3717.0 MB/s (3435–3969) | 1999.9 MB/s (1635–2132) | +85.9% | 4.93 / 4.96 ms |
| `vless-tls-vision` | 1579.4 MB/s (1357–1613) | 816.5 MB/s (772–873) | +93.4% | 1961.2 MB/s (1902–2067) | 1409.6 MB/s (1353–1418) | +39.1% | 11.45 / 9.73 ms |
| `vless-reality-vision` | 1284.2 MB/s (1119–1329) | N/A | N/A | 1758.4 MB/s (1736–1800) | N/A | N/A | 11.70 / N/A ms |
| `trojan-tls` | 1446.1 MB/s (1342–1566) | 1019.4 MB/s (982–1030) | +41.9% | 1990.0 MB/s (1904–2046) | 1544.5 MB/s (1471–1587) | +28.8% | 8.27 / 9.71 ms |
| `hysteria2` | 323.8 MB/s (303–360) | 339.1 MB/s (292–357) | -4.5% | 332.8 MB/s (329–344) | 332.3 MB/s (323–344) | +0.2% | 4.58 / 4.11 ms |
| `snell-v6` | 1167.0 MB/s (1112–1354) | 799.8 MB/s (784–856) | +45.9% | 1731.9 MB/s (1595–1792) | 1365.7 MB/s (1335–1369) | +26.8% | 4.98 / 6.13 ms |
| `vmess` | 953.4 MB/s (808–1027) | N/A | N/A | 1432.1 MB/s (1374–1457) | N/A | N/A | 4.29 / N/A ms |
| `anytls` | 977.9 MB/s (742–1196) | N/A | N/A | 1452.9 MB/s (1418–1679) | N/A | N/A | 4.45 / N/A ms |
| `tuic` | 275.8 MB/s (260–287) | N/A | N/A | 326.6 MB/s (322–339) | N/A | N/A | 5.16 / N/A ms |
| `naive` | 884.7 MB/s (814–904) | N/A | N/A | 687.9 MB/s (647–698) | N/A | N/A | 4.49 / N/A ms |
| `http` | 3262.1 MB/s (2951–3629) | N/A | N/A | 3641.2 MB/s (3425–4124) | N/A | N/A | 5.07 / N/A ms |
| `socks` | 3499.9 MB/s (3112–3657) | N/A | N/A | 3934.8 MB/s (3772–4046) | N/A | N/A | 5.00 / N/A ms |
| `shadowtls` | 540.6 MB/s (511–597) | N/A | N/A | 840.4 MB/s (823–851) | N/A | N/A | 27.82 / N/A ms |
| `shadowtls-ss2022` | 540.0 MB/s (505–551) | N/A | N/A | 837.1 MB/s (812–847) | N/A | N/A | 22.04 / N/A ms |
| `shadowtls-snell-v6` | 482.4 MB/s (472–548) | N/A | N/A | 804.3 MB/s (783–818) | N/A | N/A | 28.87 / N/A ms |
| `shadowtls-vless-plain` | 454.3 MB/s (437–475) | N/A | N/A | 799.9 MB/s (748–826) | N/A | N/A | 27.08 / N/A ms |
| `shadowtls-vmess` | 553.3 MB/s (543–596) | N/A | N/A | 779.7 MB/s (746–794) | N/A | N/A | 26.26 / N/A ms |
| `shadowtls-trojan` | 522.8 MB/s (484–541) | N/A | N/A | 836.4 MB/s (821–855) | N/A | N/A | 36.78 / N/A ms |
| `trusttunnel-h2` | 839.1 MB/s (735–877) | N/A | N/A | 1306.5 MB/s (1267–1327) | N/A | N/A | 4.18 / N/A ms |
| `trusttunnel-h3` | 315.2 MB/s (290–339) | N/A | N/A | 595.3 MB/s (533–638) | N/A | N/A | 4.96 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1389.0 MB/s (1242–1526) | 490.9 MB/s (433–575) | +183.0% | 1796.1 MB/s (1675–1951) | 1048.8 MB/s (990–1203) | +71.3% | 4.86 / 4.76 ms |
| `ss-chacha20` | 983.5 MB/s (790–1018) | 476.8 MB/s (415–570) | +106.3% | 1196.8 MB/s (1092–1358) | 916.8 MB/s (862–945) | +30.5% | 4.78 / 4.87 ms |
| `ss-2022` | 1513.1 MB/s (1340–1657) | 926.4 MB/s (868–1027) | +63.3% | 2019.2 MB/s (1797–2129) | 1584.6 MB/s (1530–1621) | +27.4% | 5.20 / 4.83 ms |
| `ss-2022-multi` | 1589.3 MB/s (1551–1720) | 927.3 MB/s (855–1015) | +71.4% | 1987.4 MB/s (1947–2107) | 1495.7 MB/s (1359–1567) | +32.9% | 5.49 / 5.87 ms |
| `vless-plain` | 3407.9 MB/s (2899–3547) | 666.8 MB/s (617–800) | +411.1% | 3717.0 MB/s (3435–3969) | 1883.6 MB/s (1151–2068) | +97.3% | 4.93 / 5.28 ms |
| `vless-tls-vision` | 1579.4 MB/s (1357–1613) | 553.6 MB/s (429–588) | +185.3% | 1961.2 MB/s (1902–2067) | 1129.8 MB/s (1111–1156) | +73.6% | 11.45 / 15.82 ms |
| `vless-reality-vision` | 1284.2 MB/s (1119–1329) | 564.5 MB/s (536–603) | +127.5% | 1758.4 MB/s (1736–1800) | 1109.5 MB/s (1065–1122) | +58.5% | 11.70 / 15.59 ms |
| `trojan-tls` | 1446.1 MB/s (1342–1566) | 542.4 MB/s (523–584) | +166.6% | 1990.0 MB/s (1904–2046) | 1073.6 MB/s (1014–1134) | +85.4% | 8.27 / 11.48 ms |
| `hysteria2` | 323.8 MB/s (303–360) | 261.5 MB/s (251–283) | +23.8% | 332.8 MB/s (329–344) | 239.1 MB/s (232–242) | +39.2% | 4.58 / 4.78 ms |
| `snell-v6` | 1167.0 MB/s (1112–1354) | 419.8 MB/s (383–493) | +178.0% | 1731.9 MB/s (1595–1792) | 969.9 MB/s (943–1025) | +78.6% | 4.98 / 5.12 ms |
| `vmess` | 953.4 MB/s (808–1027) | 573.8 MB/s (482–605) | +66.2% | 1432.1 MB/s (1374–1457) | 971.8 MB/s (887–991) | +47.4% | 4.29 / 6.14 ms |
| `anytls` | 977.9 MB/s (742–1196) | 981.3 MB/s (921–1002) | -0.3% | 1452.9 MB/s (1418–1679) | 1312.2 MB/s (1251–1370) | +10.7% | 4.45 / 9.77 ms |
| `tuic` | 275.8 MB/s (260–287) | 210.5 MB/s (210–226) | +31.0% | 326.6 MB/s (322–339) | 230.3 MB/s (223–235) | +41.8% | 5.16 / 5.48 ms |
| `naive` | 884.7 MB/s (814–904) | 520.4 MB/s (477–551) | +70.0% | 687.9 MB/s (647–698) | 444.2 MB/s (410–562) | +54.9% | 4.49 / 5.72 ms |
| `http` | 3262.1 MB/s (2951–3629) | 721.7 MB/s (485–821) | +352.0% | 3641.2 MB/s (3425–4124) | 3684.3 MB/s (3351–4017) | -1.2% | 5.07 / 4.92 ms |
| `socks` | 3499.9 MB/s (3112–3657) | 1726.8 MB/s (1621–1987) | +102.7% | 3934.8 MB/s (3772–4046) | 3595.7 MB/s (3433–3776) | +9.4% | 5.00 / 5.63 ms |
| `shadowtls` | 540.6 MB/s (511–597) | 367.7 MB/s (352–384) | +47.0% | 840.4 MB/s (823–851) | 629.6 MB/s (617–646) | +33.5% | 27.82 / 23.48 ms |
| `shadowtls-ss2022` | 540.0 MB/s (505–551) | 492.4 MB/s (483–499) | +9.7% | 837.1 MB/s (812–847) | 750.6 MB/s (722–759) | +11.5% | 22.04 / 28.27 ms |
| `shadowtls-snell-v6` | 482.4 MB/s (472–548) | 343.1 MB/s (328–367) | +40.6% | 804.3 MB/s (783–818) | 587.7 MB/s (551–606) | +36.8% | 28.87 / 34.70 ms |
| `shadowtls-vless-plain` | 454.3 MB/s (437–475) | 412.8 MB/s (405–436) | +10.1% | 799.9 MB/s (748–826) | 703.6 MB/s (678–716) | +13.7% | 27.08 / 28.73 ms |
| `shadowtls-vmess` | 553.3 MB/s (543–596) | 357.3 MB/s (340–366) | +54.8% | 779.7 MB/s (746–794) | 572.3 MB/s (535–579) | +36.3% | 26.26 / 33.73 ms |
| `shadowtls-trojan` | 522.8 MB/s (484–541) | 346.8 MB/s (323–373) | +50.7% | 836.4 MB/s (821–855) | 592.3 MB/s (577–616) | +41.2% | 36.78 / 37.96 ms |
| `trusttunnel-h2` | 839.1 MB/s (735–877) | N/A | N/A | 1306.5 MB/s (1267–1327) | N/A | N/A | 4.18 / N/A ms |
| `trusttunnel-h3` | 315.2 MB/s (290–339) | N/A | N/A | 595.3 MB/s (533–638) | N/A | N/A | 4.96 / N/A ms |
