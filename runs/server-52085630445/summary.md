## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **3034.8 MB/s (2791–3114)** | 813.1 MB/s (792–863) | +273.2% | **3044.1 MB/s (3012–3173)** | 1418.2 MB/s (1349–1554) | +114.6% | 2.61 / 3.07 ms |
| `ss-chacha20` | **1411.4 MB/s (1319–1553)** | 701.5 MB/s (696–727) | +101.2% | **1794.1 MB/s (1776–1915)** | 1239.7 MB/s (1206–1299) | +44.7% | 3.30 / 2.57 ms |
| `ss-2022` | **3153.1 MB/s (2938–3270)** | 1670.8 MB/s (1400–1759) | +88.7% | **3604.2 MB/s (3558–3711)** | 2153.8 MB/s (1998–2340) | +67.3% | 2.79 / 5.85 ms |
| `ss-2022-multi` | **3100.2 MB/s (2677–3169)** | 1548.3 MB/s (1468–1738) | +100.2% | **3342.8 MB/s (3071–3596)** | 2324.1 MB/s (2026–2348) | +43.8% | 2.75 / 3.79 ms |
| `vless-plain` | **5621.1 MB/s (4498–5796)** | 3623.0 MB/s (3188–3792) | +55.2% | **5745.4 MB/s (5337–6023)** | 4332.2 MB/s (4159–5113) | +32.6% | 2.27 / 3.88 ms |
| `vless-tls-vision` | **2755.8 MB/s (2420–2827)** | 973.5 MB/s (930–1114) | +183.1% | **3387.3 MB/s (3043–3418)** | 1562.7 MB/s (1406–1592) | +116.8% | 4.64 / 13.52 ms |
| `vless-reality-vision` | **2492.1 MB/s (2473–2558)** | 961.2 MB/s (908–985) | +159.3% | **3106.3 MB/s (2901–3220)** | 1427.0 MB/s (1343–1508) | +117.7% | 7.45 / 15.23 ms |
| `trojan-tls` | **2691.0 MB/s (2587–2782)** | 996.9 MB/s (913–1037) | +169.9% | **3337.4 MB/s (3223–3370)** | 1596.1 MB/s (1463–1733) | +109.1% | 4.12 / 12.84 ms |
| `hysteria2` | **704.2 MB/s (584–792)** | 538.6 MB/s (521–554) | +30.7% | **658.4 MB/s (646–705)** | 522.5 MB/s (413–527) | +26.0% | 2.58 / 2.72 ms |
| `snell-v6` | **2432.5 MB/s (2237–2502)** | 660.5 MB/s (571–676) | +268.3% | **3103.6 MB/s (2977–3190)** | 1173.6 MB/s (1065–1182) | +164.4% | 3.50 / 4.45 ms |
| `vmess` | **1731.7 MB/s (1402–1928)** | 854.8 MB/s (805–877) | +102.6% | **2607.1 MB/s (2492–2703)** | 1466.4 MB/s (1391–1582) | +77.8% | 2.23 / 3.21 ms |
| `anytls` | **1713.3 MB/s (1361–2216)** | 987.7 MB/s (947–1320) | +73.5% | **2667.4 MB/s (2371–2720)** | 1840.1 MB/s (1581–1979) | +45.0% | 1.91 / 4.29 ms |
| `tuic` | **593.9 MB/s (564–596)** | 559.7 MB/s (527–635) | +6.1% | **644.1 MB/s (630–661)** | 517.5 MB/s (512–552) | +24.5% | 2.37 / 2.48 ms |
| `naive` | **1764.2 MB/s (1440–1990)** | 663.7 MB/s (653–809) | +165.8% | **1887.2 MB/s (874–2107)** | 835.0 MB/s (774–1010) | +126.0% | 2.58 / 4.51 ms |
| `http` | **5378.1 MB/s (5275–5766)** | 5530.0 MB/s (4941–5626) | -2.7% | **5855.2 MB/s (5373–5902)** | 5859.2 MB/s (5458–6093) | -0.1% | 2.28 / 2.48 ms |
| `socks` | **5712.9 MB/s (4934–5895)** | 5428.8 MB/s (5086–5488) | +5.2% | **5715.1 MB/s (5401–6054)** | 5880.4 MB/s (5728–6035) | -2.8% | 2.65 / 4.12 ms |
| `shadowtls` | **846.1 MB/s (837–852)** | 452.6 MB/s (444–481) | +86.9% | **1328.5 MB/s (1291–1428)** | 744.9 MB/s (729–798) | +78.3% | 17.30 / 20.84 ms |
| `shadowtls-ss2022` | **834.1 MB/s (819–861)** | 589.0 MB/s (569–647) | +41.6% | **1298.4 MB/s (1275–1347)** | 1024.5 MB/s (1004–1052) | +26.7% | 18.35 / 18.69 ms |
| `shadowtls-snell-v6` | **814.5 MB/s (776–854)** | 479.3 MB/s (474–497) | +69.9% | **1279.8 MB/s (1215–1348)** | 850.5 MB/s (813–851) | +50.5% | 16.46 / 23.66 ms |
| `shadowtls-vless-plain` | **773.5 MB/s (725–795)** | 713.6 MB/s (674–745) | +8.4% | **1260.7 MB/s (1197–1265)** | 1263.9 MB/s (1232–1313) | -0.3% | 16.37 / 19.16 ms |
| `shadowtls-vmess` | **849.1 MB/s (817–892)** | 443.0 MB/s (442–452) | +91.7% | **1249.2 MB/s (1238–1320)** | 763.0 MB/s (652–805) | +63.7% | 15.80 / 23.90 ms |
| `shadowtls-trojan` | **793.2 MB/s (783–851)** | 541.7 MB/s (530–556) | +46.4% | **1306.7 MB/s (1286–1351)** | 898.0 MB/s (834–920) | +45.5% | 20.93 / 29.22 ms |
| `trusttunnel-h2` | **1507.4 MB/s (1439–1560)** | - | - | **2295.3 MB/s (2178–2315)** | - | - | 2.54 / - ms |
| `trusttunnel-h3` | **607.5 MB/s (555–653)** | - | - | **1038.1 MB/s (981–1095)** | - | - | 2.97 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3034.8 MB/s (2791–3114) | 1379.0 MB/s (1275–1457) | +120.1% | 3044.1 MB/s (3012–3173) | 2601.0 MB/s (2518–2837) | +17.0% |
| `ss-chacha20` | 1411.4 MB/s (1319–1553) | 904.0 MB/s (875–936) | +56.1% | 1794.1 MB/s (1776–1915) | 1787.9 MB/s (1769–1877) | +0.3% |
| `ss-2022` | 3153.1 MB/s (2938–3270) | 1755.2 MB/s (1568–1763) | +79.6% | 3604.2 MB/s (3558–3711) | 3293.3 MB/s (3063–3337) | +9.4% |
| `ss-2022-multi` | 3100.2 MB/s (2677–3169) | N/A | N/A | 3342.8 MB/s (3071–3596) | N/A | N/A |
| `vless-plain` | 5621.1 MB/s (4498–5796) | 3324.7 MB/s (3052–3570) | +69.1% | 5745.4 MB/s (5337–6023) | 4889.9 MB/s (4765–5287) | +17.5% |
| `vless-tls-vision` | 2755.8 MB/s (2420–2827) | 1807.6 MB/s (1744–2264) | +52.5% | 3387.3 MB/s (3043–3418) | 3011.3 MB/s (2879–3071) | +12.5% |
| `vless-reality-vision` | 2492.1 MB/s (2473–2558) | 1550.0 MB/s (1457–1599) | +60.8% | 3106.3 MB/s (2901–3220) | 2545.8 MB/s (2521–2614) | +22.0% |
| `trojan-tls` | 2691.0 MB/s (2587–2782) | 1837.0 MB/s (1683–2055) | +46.5% | 3337.4 MB/s (3223–3370) | 3240.0 MB/s (3122–3452) | +3.0% |
| `hysteria2` | 704.2 MB/s (584–792) | 617.3 MB/s (606–636) | +14.1% | 658.4 MB/s (646–705) | 685.4 MB/s (674–713) | -3.9% |
| `snell-v6` | 2432.5 MB/s (2237–2502) | 1491.0 MB/s (1290–1631) | +63.1% | 3103.6 MB/s (2977–3190) | 2604.9 MB/s (2467–2820) | +19.1% |
| `vmess` | 1731.7 MB/s (1402–1928) | N/A | N/A | 2607.1 MB/s (2492–2703) | N/A | N/A |
| `anytls` | 1713.3 MB/s (1361–2216) | N/A | N/A | 2667.4 MB/s (2371–2720) | N/A | N/A |
| `tuic` | 593.9 MB/s (564–596) | N/A | N/A | 644.1 MB/s (630–661) | N/A | N/A |
| `naive` | 1764.2 MB/s (1440–1990) | N/A | N/A | 1887.2 MB/s (874–2107) | N/A | N/A |
| `http` | 5378.1 MB/s (5275–5766) | N/A | N/A | 5855.2 MB/s (5373–5902) | N/A | N/A |
| `socks` | 5712.9 MB/s (4934–5895) | N/A | N/A | 5715.1 MB/s (5401–6054) | N/A | N/A |
| `shadowtls` | 846.1 MB/s (837–852) | N/A | N/A | 1328.5 MB/s (1291–1428) | N/A | N/A |
| `shadowtls-ss2022` | 834.1 MB/s (819–861) | N/A | N/A | 1298.4 MB/s (1275–1347) | N/A | N/A |
| `shadowtls-snell-v6` | 814.5 MB/s (776–854) | N/A | N/A | 1279.8 MB/s (1215–1348) | N/A | N/A |
| `shadowtls-vless-plain` | 773.5 MB/s (725–795) | N/A | N/A | 1260.7 MB/s (1197–1265) | N/A | N/A |
| `shadowtls-vmess` | 849.1 MB/s (817–892) | N/A | N/A | 1249.2 MB/s (1238–1320) | N/A | N/A |
| `shadowtls-trojan` | 793.2 MB/s (783–851) | N/A | N/A | 1306.7 MB/s (1286–1351) | N/A | N/A |
| `trusttunnel-h2` | 1507.4 MB/s (1439–1560) | N/A | N/A | 2295.3 MB/s (2178–2315) | N/A | N/A |
| `trusttunnel-h3` | 607.5 MB/s (555–653) | N/A | N/A | 1038.1 MB/s (981–1095) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1507.4 MB/s (1439–1560) | 620.3 MB/s (580–648) | +143.0% | 2295.3 MB/s (2178–2315) | 816.6 MB/s (776–835) | +181.1% | 2.54 / 3.34 ms | 0.469 / 2.406 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3034.8 MB/s (2791–3114) | 1794.2 MB/s (1756–1807) | +69.1% | 3044.1 MB/s (3012–3173) | 2942.4 MB/s (2840–2995) | +3.5% | 2.61 / 2.65 ms |
| `ss-chacha20` | 1411.4 MB/s (1319–1553) | 1243.8 MB/s (1164–1255) | +13.5% | 1794.1 MB/s (1776–1915) | 1904.7 MB/s (1864–2013) | -5.8% | 3.30 / 2.26 ms |
| `ss-2022` | 3153.1 MB/s (2938–3270) | 2367.3 MB/s (2208–2804) | +33.2% | 3604.2 MB/s (3558–3711) | 3557.1 MB/s (3310–3870) | +1.3% | 2.79 / 2.47 ms |
| `ss-2022-multi` | 3100.2 MB/s (2677–3169) | 2503.6 MB/s (2502–2630) | +23.8% | 3342.8 MB/s (3071–3596) | 3491.4 MB/s (3358–3647) | -4.3% | 2.75 / 2.70 ms |
| `vless-plain` | 5621.1 MB/s (4498–5796) | 2284.1 MB/s (2239–2308) | +146.1% | 5745.4 MB/s (5337–6023) | 4214.7 MB/s (4105–4394) | +36.3% | 2.27 / 2.40 ms |
| `vless-tls-vision` | 2755.8 MB/s (2420–2827) | 1886.2 MB/s (1663–1914) | +46.1% | 3387.3 MB/s (3043–3418) | 2825.8 MB/s (2710–3029) | +19.9% | 4.64 / 3.30 ms |
| `vless-reality-vision` | 2492.1 MB/s (2473–2558) | N/A | N/A | 3106.3 MB/s (2901–3220) | N/A | N/A | 7.45 / N/A ms |
| `trojan-tls` | 2691.0 MB/s (2587–2782) | 2324.8 MB/s (2300–2347) | +15.8% | 3337.4 MB/s (3223–3370) | 3234.1 MB/s (2990–3424) | +3.2% | 4.12 / 4.16 ms |
| `hysteria2` | 704.2 MB/s (584–792) | 717.8 MB/s (649–782) | -1.9% | 658.4 MB/s (646–705) | 675.7 MB/s (663–703) | -2.5% | 2.58 / 2.22 ms |
| `snell-v6` | 2432.5 MB/s (2237–2502) | 1963.7 MB/s (1745–2025) | +23.9% | 3103.6 MB/s (2977–3190) | 2778.2 MB/s (2680–2861) | +11.7% | 3.50 / 3.12 ms |
| `vmess` | 1731.7 MB/s (1402–1928) | N/A | N/A | 2607.1 MB/s (2492–2703) | N/A | N/A | 2.23 / N/A ms |
| `anytls` | 1713.3 MB/s (1361–2216) | N/A | N/A | 2667.4 MB/s (2371–2720) | N/A | N/A | 1.91 / N/A ms |
| `tuic` | 593.9 MB/s (564–596) | N/A | N/A | 644.1 MB/s (630–661) | N/A | N/A | 2.37 / N/A ms |
| `naive` | 1764.2 MB/s (1440–1990) | N/A | N/A | 1887.2 MB/s (874–2107) | N/A | N/A | 2.58 / N/A ms |
| `http` | 5378.1 MB/s (5275–5766) | N/A | N/A | 5855.2 MB/s (5373–5902) | N/A | N/A | 2.28 / N/A ms |
| `socks` | 5712.9 MB/s (4934–5895) | N/A | N/A | 5715.1 MB/s (5401–6054) | N/A | N/A | 2.65 / N/A ms |
| `shadowtls` | 846.1 MB/s (837–852) | N/A | N/A | 1328.5 MB/s (1291–1428) | N/A | N/A | 17.30 / N/A ms |
| `shadowtls-ss2022` | 834.1 MB/s (819–861) | N/A | N/A | 1298.4 MB/s (1275–1347) | N/A | N/A | 18.35 / N/A ms |
| `shadowtls-snell-v6` | 814.5 MB/s (776–854) | N/A | N/A | 1279.8 MB/s (1215–1348) | N/A | N/A | 16.46 / N/A ms |
| `shadowtls-vless-plain` | 773.5 MB/s (725–795) | N/A | N/A | 1260.7 MB/s (1197–1265) | N/A | N/A | 16.37 / N/A ms |
| `shadowtls-vmess` | 849.1 MB/s (817–892) | N/A | N/A | 1249.2 MB/s (1238–1320) | N/A | N/A | 15.80 / N/A ms |
| `shadowtls-trojan` | 793.2 MB/s (783–851) | N/A | N/A | 1306.7 MB/s (1286–1351) | N/A | N/A | 20.93 / N/A ms |
| `trusttunnel-h2` | 1507.4 MB/s (1439–1560) | N/A | N/A | 2295.3 MB/s (2178–2315) | N/A | N/A | 2.54 / N/A ms |
| `trusttunnel-h3` | 607.5 MB/s (555–653) | N/A | N/A | 1038.1 MB/s (981–1095) | N/A | N/A | 2.97 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3034.8 MB/s (2791–3114) | 922.9 MB/s (800–968) | +228.8% | 3044.1 MB/s (3012–3173) | 1833.7 MB/s (1653–1951) | +66.0% | 2.61 / 3.35 ms |
| `ss-chacha20` | 1411.4 MB/s (1319–1553) | 759.9 MB/s (754–791) | +85.7% | 1794.1 MB/s (1776–1915) | 1531.1 MB/s (1368–1573) | +17.2% | 3.30 / 3.33 ms |
| `ss-2022` | 3153.1 MB/s (2938–3270) | 1737.4 MB/s (1689–1764) | +81.5% | 3604.2 MB/s (3558–3711) | 2757.9 MB/s (2318–3021) | +30.7% | 2.79 / 3.10 ms |
| `ss-2022-multi` | 3100.2 MB/s (2677–3169) | 1781.7 MB/s (1586–1838) | +74.0% | 3342.8 MB/s (3071–3596) | 2790.4 MB/s (2204–2810) | +19.8% | 2.75 / 2.46 ms |
| `vless-plain` | 5621.1 MB/s (4498–5796) | 5607.3 MB/s (5481–5669) | +0.2% | 5745.4 MB/s (5337–6023) | 5938.0 MB/s (5469–6177) | -3.2% | 2.27 / 2.55 ms |
| `vless-tls-vision` | 2755.8 MB/s (2420–2827) | 1007.1 MB/s (962–1075) | +173.6% | 3387.3 MB/s (3043–3418) | 1759.1 MB/s (1646–1988) | +92.6% | 4.64 / 8.16 ms |
| `vless-reality-vision` | 2492.1 MB/s (2473–2558) | 982.5 MB/s (960–1091) | +153.6% | 3106.3 MB/s (2901–3220) | 1841.5 MB/s (1621–1941) | +68.7% | 7.45 / 8.36 ms |
| `trojan-tls` | 2691.0 MB/s (2587–2782) | 1035.8 MB/s (1012–1064) | +159.8% | 3337.4 MB/s (3223–3370) | 1885.3 MB/s (1586–2013) | +77.0% | 4.12 / 7.44 ms |
| `hysteria2` | 704.2 MB/s (584–792) | 547.7 MB/s (528–561) | +28.6% | 658.4 MB/s (646–705) | 474.6 MB/s (461–488) | +38.7% | 2.58 / 2.59 ms |
| `snell-v6` | 2432.5 MB/s (2237–2502) | 874.2 MB/s (749–936) | +178.3% | 3103.6 MB/s (2977–3190) | 1650.3 MB/s (1518–1663) | +88.1% | 3.50 / 3.70 ms |
| `vmess` | 1731.7 MB/s (1402–1928) | 853.5 MB/s (782–913) | +102.9% | 2607.1 MB/s (2492–2703) | 1543.5 MB/s (1437–1812) | +68.9% | 2.23 / 3.06 ms |
| `anytls` | 1713.3 MB/s (1361–2216) | 1627.0 MB/s (1551–1802) | +5.3% | 2667.4 MB/s (2371–2720) | 2320.2 MB/s (2168–2457) | +15.0% | 1.91 / 4.74 ms |
| `tuic` | 593.9 MB/s (564–596) | 453.2 MB/s (437–456) | +31.0% | 644.1 MB/s (630–661) | 479.0 MB/s (459–503) | +34.5% | 2.37 / 2.71 ms |
| `naive` | 1764.2 MB/s (1440–1990) | 1030.0 MB/s (927–1118) | +71.3% | 1887.2 MB/s (874–2107) | 1073.1 MB/s (835–1283) | +75.9% | 2.58 / 4.82 ms |
| `http` | 5378.1 MB/s (5275–5766) | 5458.9 MB/s (5256–5778) | -1.5% | 5855.2 MB/s (5373–5902) | 3459.9 MB/s (2903–5796) | +69.2% | 2.28 / 2.88 ms |
| `socks` | 5712.9 MB/s (4934–5895) | 5410.7 MB/s (4996–5634) | +5.6% | 5715.1 MB/s (5401–6054) | 5134.6 MB/s (4895–5712) | +11.3% | 2.65 / 2.72 ms |
| `shadowtls` | 846.1 MB/s (837–852) | 619.4 MB/s (582–662) | +36.6% | 1328.5 MB/s (1291–1428) | 1039.8 MB/s (1030–1043) | +27.8% | 17.30 / 17.12 ms |
| `shadowtls-ss2022` | 834.1 MB/s (819–861) | 790.6 MB/s (776–825) | +5.5% | 1298.4 MB/s (1275–1347) | 1193.8 MB/s (1152–1214) | +8.8% | 18.35 / 16.18 ms |
| `shadowtls-snell-v6` | 814.5 MB/s (776–854) | 586.7 MB/s (564–590) | +38.8% | 1279.8 MB/s (1215–1348) | 980.4 MB/s (915–1010) | +30.5% | 16.46 / 19.76 ms |
| `shadowtls-vless-plain` | 773.5 MB/s (725–795) | 702.9 MB/s (688–744) | +10.0% | 1260.7 MB/s (1197–1265) | 1162.6 MB/s (1110–1212) | +8.4% | 16.37 / 18.00 ms |
| `shadowtls-vmess` | 849.1 MB/s (817–892) | 592.2 MB/s (579–627) | +43.4% | 1249.2 MB/s (1238–1320) | 989.4 MB/s (925–1022) | +26.3% | 15.80 / 13.57 ms |
| `shadowtls-trojan` | 793.2 MB/s (783–851) | 617.4 MB/s (581–639) | +28.5% | 1306.7 MB/s (1286–1351) | 1020.7 MB/s (992–1079) | +28.0% | 20.93 / 23.25 ms |
| `trusttunnel-h2` | 1507.4 MB/s (1439–1560) | N/A | N/A | 2295.3 MB/s (2178–2315) | N/A | N/A | 2.54 / N/A ms |
| `trusttunnel-h3` | 607.5 MB/s (555–653) | N/A | N/A | 1038.1 MB/s (981–1095) | N/A | N/A | 2.97 / N/A ms |
