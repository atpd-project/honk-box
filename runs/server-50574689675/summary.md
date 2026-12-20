## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2025.0 MB/s (1868–2154)** | 755.7 MB/s (687–801) | +168.0% | **2345.8 MB/s (2277–2416)** | 1333.1 MB/s (1250–1378) | +76.0% | 3.40 / 5.69 ms |
| `ss-chacha20` | **1035.2 MB/s (796–1048)** | 568.0 MB/s (551–597) | +82.3% | **1203.9 MB/s (1109–1263)** | 931.5 MB/s (876–951) | +29.2% | 3.22 / 4.81 ms |
| `ss-2022` | **1991.2 MB/s (1877–2091)** | 1240.4 MB/s (1160–1367) | +60.5% | **2115.0 MB/s (1852–2261)** | 1739.9 MB/s (1556–1823) | +21.6% | 2.88 / 4.35 ms |
| `ss-2022-multi` | **1956.8 MB/s (1871–2033)** | 1216.2 MB/s (1168–1346) | +60.9% | **2354.4 MB/s (2335–2535)** | 1771.8 MB/s (1691–1780) | +32.9% | 3.17 / 4.43 ms |
| `vless-plain` | **3542.1 MB/s (3107–3652)** | 2613.9 MB/s (2204–2704) | +35.5% | **4328.0 MB/s (3824–4404)** | 3178.4 MB/s (2727–3305) | +36.2% | 3.57 / 4.05 ms |
| `vless-tls-vision` | **1731.8 MB/s (1637–1985)** | 802.9 MB/s (719–853) | +115.7% | **2184.1 MB/s (2004–2191)** | 1269.7 MB/s (1216–1300) | +72.0% | 6.67 / 17.45 ms |
| `vless-reality-vision` | **1476.9 MB/s (1301–1536)** | 787.1 MB/s (733–824) | +87.6% | **2068.1 MB/s (1843–2120)** | 1156.0 MB/s (1110–1207) | +78.9% | 5.56 / 32.41 ms |
| `trojan-tls` | **1829.2 MB/s (1744–1856)** | 843.0 MB/s (792–920) | +117.0% | **2328.4 MB/s (2201–2404)** | 1330.1 MB/s (1207–1364) | +75.0% | 7.71 / 15.50 ms |
| `hysteria2` | **593.6 MB/s (506–617)** | 385.5 MB/s (365–409) | +54.0% | **559.9 MB/s (554–577)** | 375.1 MB/s (351–378) | +49.2% | 3.33 / 4.51 ms |
| `snell-v6` | **1680.5 MB/s (1613–1762)** | 619.4 MB/s (560–629) | +171.3% | **2067.1 MB/s (1919–2096)** | 1105.4 MB/s (1073–1146) | +87.0% | 4.47 / 7.51 ms |
| `vmess` | **1393.7 MB/s (1185–1556)** | 732.3 MB/s (649–794) | +90.3% | **1902.6 MB/s (1883–1918)** | 1253.7 MB/s (1207–1322) | +51.8% | 3.39 / 5.21 ms |
| `anytls` | **1261.7 MB/s (918–1787)** | 1032.6 MB/s (916–1112) | +22.2% | **1741.0 MB/s (1600–1860)** | 1496.2 MB/s (1332–1587) | +16.4% | 3.30 / 5.73 ms |
| `tuic` | **461.1 MB/s (425–498)** | 412.3 MB/s (382–414) | +11.8% | **486.0 MB/s (473–497)** | 378.4 MB/s (369–391) | +28.4% | 3.30 / 4.34 ms |
| `naive` | **1340.0 MB/s (1127–1392)** | 575.0 MB/s (532–594) | +133.1% | **1310.7 MB/s (1279–1389)** | 674.8 MB/s (655–868) | +94.2% | 3.33 / 6.16 ms |
| `http` | **3451.2 MB/s (150–4013)** | 3444.3 MB/s (3050–3646) | +0.2% | **4508.1 MB/s (4481–4719)** | 4085.2 MB/s (3925–4249) | +10.4% | 3.32 / 3.86 ms |
| `socks` | **3545.0 MB/s (3031–3578)** | 3304.6 MB/s (3120–3526) | +7.3% | **4321.6 MB/s (4248–4641)** | 3933.3 MB/s (3895–4290) | +9.9% | 3.47 / 4.38 ms |
| `shadowtls` | **1865.8 MB/s (1799–2119)** | 392.6 MB/s (359–400) | +375.2% | **2439.4 MB/s (2198–2521)** | 594.7 MB/s (587–608) | +310.2% | 3.15 / 41.04 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2025.0 MB/s (1868–2154) | 1202.6 MB/s (1046–1244) | +68.4% | 2345.8 MB/s (2277–2416) | 1907.2 MB/s (1805–1968) | +23.0% |
| `ss-chacha20` | 1035.2 MB/s (796–1048) | 616.7 MB/s (521–756) | +67.9% | 1203.9 MB/s (1109–1263) | 1170.4 MB/s (1123–1190) | +2.9% |
| `ss-2022` | 1991.2 MB/s (1877–2091) | 1280.9 MB/s (1189–1333) | +55.4% | 2115.0 MB/s (1852–2261) | 2185.3 MB/s (2009–2213) | -3.2% |
| `ss-2022-multi` | 1956.8 MB/s (1871–2033) | N/A | N/A | 2354.4 MB/s (2335–2535) | N/A | N/A |
| `vless-plain` | 3542.1 MB/s (3107–3652) | 2886.9 MB/s (2858–2973) | +22.7% | 4328.0 MB/s (3824–4404) | 4122.3 MB/s (3883–4179) | +5.0% |
| `vless-tls-vision` | 1731.8 MB/s (1637–1985) | 1315.7 MB/s (1160–1475) | +31.6% | 2184.1 MB/s (2004–2191) | 1941.0 MB/s (1908–1998) | +12.5% |
| `vless-reality-vision` | 1476.9 MB/s (1301–1536) | N/A | N/A | 2068.1 MB/s (1843–2120) | N/A | N/A |
| `trojan-tls` | 1829.2 MB/s (1744–1856) | 1171.3 MB/s (1100–1370) | +56.2% | 2328.4 MB/s (2201–2404) | 2034.7 MB/s (1953–2073) | +14.4% |
| `hysteria2` | 593.6 MB/s (506–617) | 404.7 MB/s (357–413) | +46.7% | 559.9 MB/s (554–577) | 467.8 MB/s (460–478) | +19.7% |
| `snell-v6` | 1680.5 MB/s (1613–1762) | 1007.0 MB/s (894–1041) | +66.9% | 2067.1 MB/s (1919–2096) | 1633.9 MB/s (1581–1742) | +26.5% |
| `vmess` | 1393.7 MB/s (1185–1556) | N/A | N/A | 1902.6 MB/s (1883–1918) | N/A | N/A |
| `anytls` | 1261.7 MB/s (918–1787) | N/A | N/A | 1741.0 MB/s (1600–1860) | N/A | N/A |
| `tuic` | 461.1 MB/s (425–498) | N/A | N/A | 486.0 MB/s (473–497) | N/A | N/A |
| `naive` | 1340.0 MB/s (1127–1392) | N/A | N/A | 1310.7 MB/s (1279–1389) | N/A | N/A |
| `http` | 3451.2 MB/s (150–4013) | N/A | N/A | 4508.1 MB/s (4481–4719) | N/A | N/A |
| `socks` | 3545.0 MB/s (3031–3578) | N/A | N/A | 4321.6 MB/s (4248–4641) | N/A | N/A |
| `shadowtls` | 1865.8 MB/s (1799–2119) | N/A | N/A | 2439.4 MB/s (2198–2521) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2025.0 MB/s (1868–2154) | 1484.0 MB/s (1446–1559) | +36.5% | 2345.8 MB/s (2277–2416) | 2090.3 MB/s (2023–2141) | +12.2% | 3.40 / 3.87 ms |
| `ss-chacha20` | 1035.2 MB/s (796–1048) | 912.8 MB/s (710–918) | +13.4% | 1203.9 MB/s (1109–1263) | 1191.5 MB/s (1100–1201) | +1.0% | 3.22 / 3.71 ms |
| `ss-2022` | 1991.2 MB/s (1877–2091) | 1887.6 MB/s (1846–1937) | +5.5% | 2115.0 MB/s (1852–2261) | 2279.3 MB/s (2233–2353) | -7.2% | 2.88 / 3.66 ms |
| `ss-2022-multi` | 1956.8 MB/s (1871–2033) | 1687.9 MB/s (1615–1996) | +15.9% | 2354.4 MB/s (2335–2535) | 2336.7 MB/s (2202–2445) | +0.8% | 3.17 / 3.21 ms |
| `vless-plain` | 3542.1 MB/s (3107–3652) | 2079.8 MB/s (2036–2146) | +70.3% | 4328.0 MB/s (3824–4404) | 3091.3 MB/s (3052–3169) | +40.0% | 3.57 / 4.32 ms |
| `vless-tls-vision` | 1731.8 MB/s (1637–1985) | 1343.9 MB/s (1224–1392) | +28.9% | 2184.1 MB/s (2004–2191) | 1827.8 MB/s (1786–1980) | +19.5% | 6.67 / 7.64 ms |
| `vless-reality-vision` | 1476.9 MB/s (1301–1536) | N/A | N/A | 2068.1 MB/s (1843–2120) | N/A | N/A | 5.56 / N/A ms |
| `trojan-tls` | 1829.2 MB/s (1744–1856) | 1577.3 MB/s (1463–1585) | +16.0% | 2328.4 MB/s (2201–2404) | 2112.1 MB/s (1916–2155) | +10.2% | 7.71 / 8.16 ms |
| `hysteria2` | 593.6 MB/s (506–617) | 520.8 MB/s (464–561) | +14.0% | 559.9 MB/s (554–577) | 553.1 MB/s (541–564) | +1.2% | 3.33 / 3.53 ms |
| `snell-v6` | 1680.5 MB/s (1613–1762) | 1520.3 MB/s (1445–1581) | +10.5% | 2067.1 MB/s (1919–2096) | 1841.7 MB/s (1802–1889) | +12.2% | 4.47 / 4.06 ms |
| `vmess` | 1393.7 MB/s (1185–1556) | N/A | N/A | 1902.6 MB/s (1883–1918) | N/A | N/A | 3.39 / N/A ms |
| `anytls` | 1261.7 MB/s (918–1787) | N/A | N/A | 1741.0 MB/s (1600–1860) | N/A | N/A | 3.30 / N/A ms |
| `tuic` | 461.1 MB/s (425–498) | N/A | N/A | 486.0 MB/s (473–497) | N/A | N/A | 3.30 / N/A ms |
| `naive` | 1340.0 MB/s (1127–1392) | N/A | N/A | 1310.7 MB/s (1279–1389) | N/A | N/A | 3.33 / N/A ms |
| `http` | 3451.2 MB/s (150–4013) | N/A | N/A | 4508.1 MB/s (4481–4719) | N/A | N/A | 3.32 / N/A ms |
| `socks` | 3545.0 MB/s (3031–3578) | N/A | N/A | 4321.6 MB/s (4248–4641) | N/A | N/A | 3.47 / N/A ms |
| `shadowtls` | 1865.8 MB/s (1799–2119) | N/A | N/A | 2439.4 MB/s (2198–2521) | N/A | N/A | 3.15 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2025.0 MB/s (1868–2154) | 854.1 MB/s (639–866) | +137.1% | 2345.8 MB/s (2277–2416) | 1513.4 MB/s (1403–1641) | +55.0% | 3.40 / 3.74 ms |
| `ss-chacha20` | 1035.2 MB/s (796–1048) | 625.9 MB/s (573–677) | +65.4% | 1203.9 MB/s (1109–1263) | 1011.3 MB/s (906–1088) | +19.0% | 3.22 / 3.51 ms |
| `ss-2022` | 1991.2 MB/s (1877–2091) | 1430.1 MB/s (1353–1462) | +39.2% | 2115.0 MB/s (1852–2261) | 1968.7 MB/s (1879–2134) | +7.4% | 2.88 / 3.82 ms |
| `ss-2022-multi` | 1956.8 MB/s (1871–2033) | 1382.9 MB/s (1240–1436) | +41.5% | 2354.4 MB/s (2335–2535) | 1962.7 MB/s (1801–1982) | +20.0% | 3.17 / 4.44 ms |
| `vless-plain` | 3542.1 MB/s (3107–3652) | 3314.9 MB/s (3171–3645) | +6.9% | 4328.0 MB/s (3824–4404) | 4426.1 MB/s (4220–4543) | -2.2% | 3.57 / 3.92 ms |
| `vless-tls-vision` | 1731.8 MB/s (1637–1985) | 862.6 MB/s (843–913) | +100.8% | 2184.1 MB/s (2004–2191) | 1410.8 MB/s (1355–1478) | +54.8% | 6.67 / 11.78 ms |
| `vless-reality-vision` | 1476.9 MB/s (1301–1536) | N/A | N/A | 2068.1 MB/s (1843–2120) | N/A | N/A | 5.56 / N/A ms |
| `trojan-tls` | 1829.2 MB/s (1744–1856) | 846.9 MB/s (781–907) | +116.0% | 2328.4 MB/s (2201–2404) | 1438.8 MB/s (1414–1533) | +61.8% | 7.71 / 11.73 ms |
| `hysteria2` | 593.6 MB/s (506–617) | 406.2 MB/s (387–414) | +46.1% | 559.9 MB/s (554–577) | 378.4 MB/s (372–384) | +48.0% | 3.33 / 4.49 ms |
| `snell-v6` | 1680.5 MB/s (1613–1762) | 814.0 MB/s (634–850) | +106.4% | 2067.1 MB/s (1919–2096) | 1393.4 MB/s (1301–1436) | +48.4% | 4.47 / 4.35 ms |
| `vmess` | 1393.7 MB/s (1185–1556) | 781.8 MB/s (676–814) | +78.3% | 1902.6 MB/s (1883–1918) | 1397.8 MB/s (1326–1500) | +36.1% | 3.39 / 4.19 ms |
| `anytls` | 1261.7 MB/s (918–1787) | 1240.7 MB/s (1085–1317) | +1.7% | 1741.0 MB/s (1600–1860) | 1578.3 MB/s (1400–1663) | +10.3% | 3.30 / 6.49 ms |
| `tuic` | 461.1 MB/s (425–498) | 323.9 MB/s (312–333) | +42.4% | 486.0 MB/s (473–497) | 338.2 MB/s (334–341) | +43.7% | 3.30 / 4.77 ms |
| `naive` | 1340.0 MB/s (1127–1392) | N/A | N/A | 1310.7 MB/s (1279–1389) | N/A | N/A | 3.33 / N/A ms |
| `http` | 3451.2 MB/s (150–4013) | 3398.3 MB/s (3095–3563) | +1.6% | 4508.1 MB/s (4481–4719) | 4373.4 MB/s (4152–4502) | +3.1% | 3.32 / 4.54 ms |
| `socks` | 3545.0 MB/s (3031–3578) | 3459.0 MB/s (2931–3619) | +2.5% | 4321.6 MB/s (4248–4641) | 3388.6 MB/s (3009–4445) | +27.5% | 3.47 / 4.41 ms |
| `shadowtls` | 1865.8 MB/s (1799–2119) | 480.6 MB/s (427–503) | +288.2% | 2439.4 MB/s (2198–2521) | 697.1 MB/s (682–716) | +249.9% | 3.15 / 40.03 ms |
