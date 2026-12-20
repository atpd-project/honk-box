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
| `ss-aes256` | **2197.9 MB/s (1939–2211)** | 561.1 MB/s (535–629) | +291.7% | **2616.9 MB/s (2338–2749)** | 1108.2 MB/s (1043–1145) | +136.1% | 3.42 / 5.21 ms |
| `ss-chacha20` | **1202.5 MB/s (985–1293)** | 527.9 MB/s (512–552) | +127.8% | **1419.6 MB/s (1387–1579)** | 945.8 MB/s (908–950) | +50.1% | 3.20 / 4.05 ms |
| `ss-2022` | **2240.5 MB/s (2094–2323)** | 1181.9 MB/s (1042–1294) | +89.6% | **2702.1 MB/s (2636–2793)** | 1623.9 MB/s (1559–1755) | +66.4% | 3.33 / 4.85 ms |
| `ss-2022-multi` | **2220.7 MB/s (1812–2285)** | 1201.3 MB/s (1065–1266) | +84.9% | **2849.3 MB/s (2693–2916)** | 1702.8 MB/s (1579–1725) | +67.3% | 3.28 / 4.33 ms |
| `vless-plain` | **4416.6 MB/s (4157–4507)** | 2704.2 MB/s (2456–2841) | +63.3% | **4963.6 MB/s (4814–5106)** | 3621.9 MB/s (3398–3816) | +37.0% | 3.26 / 4.08 ms |
| `vless-tls-vision` | **1808.6 MB/s (1729–1852)** | 709.2 MB/s (672–852) | +155.0% | **2470.3 MB/s (2404–2533)** | 1131.9 MB/s (1034–1238) | +118.2% | 5.81 / 13.43 ms |
| `vless-reality-vision` | **1135.8 MB/s (1125–1295)** | 690.6 MB/s (648–777) | +64.5% | **2198.0 MB/s (1912–2336)** | 1085.9 MB/s (1084–1160) | +102.4% | 9.16 / 31.88 ms |
| `trojan-tls` | **2028.1 MB/s (1994–2130)** | 734.5 MB/s (700–750) | +176.1% | **2624.5 MB/s (2553–2749)** | 1195.1 MB/s (1179–1238) | +119.6% | 6.05 / 12.75 ms |
| `hysteria2` | **527.2 MB/s (424–571)** | 402.2 MB/s (349–414) | +31.1% | **525.1 MB/s (507–539)** | 375.3 MB/s (374–389) | +39.9% | 3.47 / 4.11 ms |
| `snell-v6` | **1570.0 MB/s (1554–1828)** | 492.2 MB/s (462–502) | +219.0% | **2370.5 MB/s (2316–2464)** | 919.0 MB/s (892–973) | +157.9% | 3.90 / 6.51 ms |
| `vmess` | **1368.4 MB/s (1000–1542)** | 629.0 MB/s (559–640) | +117.6% | **1999.9 MB/s (1995–2036)** | 1090.6 MB/s (1021–1156) | +83.4% | 3.48 / 6.30 ms |
| `anytls` | **1355.6 MB/s (936–1774)** | 810.1 MB/s (769–1053) | +67.3% | **2133.1 MB/s (1871–2227)** | 1341.3 MB/s (1224–1396) | +59.0% | 2.77 / 8.69 ms |
| `tuic` | **437.0 MB/s (409–453)** | 397.3 MB/s (366–417) | +10.0% | **452.7 MB/s (449–468)** | 384.5 MB/s (375–416) | +17.7% | 3.48 / 4.02 ms |
| `naive` | **1246.1 MB/s (1160–1308)** | 452.5 MB/s (423–458) | +175.4% | **1338.8 MB/s (1318–1402)** | 558.0 MB/s (549–581) | +139.9% | 3.36 / 5.30 ms |
| `http` | **4164.2 MB/s (4117–4413)** | 4073.8 MB/s (4053–4157) | +2.2% | **4943.2 MB/s (4841–5112)** | 4704.4 MB/s (4667–4792) | +5.1% | 3.35 / 4.42 ms |
| `socks` | **4362.8 MB/s (4203–4432)** | 4146.2 MB/s (4093–4289) | +5.2% | **5058.1 MB/s (4895–5275)** | 4705.7 MB/s (4517–4847) | +7.5% | 3.51 / 4.35 ms |
| `shadowtls` | **1912.8 MB/s (1784–1969)** | 332.6 MB/s (319–344) | +475.1% | **2736.5 MB/s (2143–2833)** | 545.3 MB/s (537–564) | +401.8% | 3.54 / 41.55 ms |
| `shadowtls-ss2022` | **2231.8 MB/s (1894–2340)** | 456.1 MB/s (416–473) | +389.3% | **2777.8 MB/s (2692–2962)** | 751.4 MB/s (740–778) | +269.7% | 3.77 / 41.54 ms |
| `shadowtls-snell-v6` | **1751.6 MB/s (1704–1783)** | 371.2 MB/s (351–378) | +371.9% | **2452.3 MB/s (2251–2474)** | 650.9 MB/s (639–673) | +276.7% | 3.70 / 36.81 ms |
| `shadowtls-vless-plain` | **4293.9 MB/s (3994–4326)** | 575.8 MB/s (551–579) | +645.8% | **5127.3 MB/s (4978–5283)** | 934.5 MB/s (898–967) | +448.7% | 3.38 / 44.38 ms |
| `shadowtls-vmess` | **1460.4 MB/s (1122–1512)** | 357.3 MB/s (334–379) | +308.8% | **2107.9 MB/s (2006–2146)** | 588.5 MB/s (550–614) | +258.2% | 3.65 / 41.22 ms |
| `shadowtls-trojan` | **1879.0 MB/s (1811–2085)** | 407.7 MB/s (392–418) | +360.8% | **2723.5 MB/s (2708–2794)** | 688.3 MB/s (675–701) | +295.7% | 7.05 / 38.84 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2197.9 MB/s (1939–2211) | 922.4 MB/s (836–1075) | +138.3% | 2616.9 MB/s (2338–2749) | 1949.8 MB/s (1796–1996) | +34.2% |
| `ss-chacha20` | 1202.5 MB/s (985–1293) | 788.5 MB/s (626–797) | +52.5% | 1419.6 MB/s (1387–1579) | 1339.7 MB/s (1258–1376) | +6.0% |
| `ss-2022` | 2240.5 MB/s (2094–2323) | 1404.2 MB/s (1312–1440) | +59.6% | 2702.1 MB/s (2636–2793) | 2416.2 MB/s (2369–2522) | +11.8% |
| `ss-2022-multi` | 2220.7 MB/s (1812–2285) | N/A | N/A | 2849.3 MB/s (2693–2916) | N/A | N/A |
| `vless-plain` | 4416.6 MB/s (4157–4507) | 2948.7 MB/s (2574–3114) | +49.8% | 4963.6 MB/s (4814–5106) | 3889.6 MB/s (3858–4144) | +27.6% |
| `vless-tls-vision` | 1808.6 MB/s (1729–1852) | 1431.3 MB/s (1198–1533) | +26.4% | 2470.3 MB/s (2404–2533) | 2106.5 MB/s (2055–2185) | +17.3% |
| `vless-reality-vision` | 1135.8 MB/s (1125–1295) | N/A | N/A | 2198.0 MB/s (1912–2336) | N/A | N/A |
| `trojan-tls` | 2028.1 MB/s (1994–2130) | 1285.0 MB/s (1274–1340) | +57.8% | 2624.5 MB/s (2553–2749) | 2316.8 MB/s (2235–2378) | +13.3% |
| `hysteria2` | 527.2 MB/s (424–571) | 421.3 MB/s (393–428) | +25.2% | 525.1 MB/s (507–539) | 470.8 MB/s (468–476) | +11.5% |
| `snell-v6` | 1570.0 MB/s (1554–1828) | 1137.2 MB/s (944–1192) | +38.1% | 2370.5 MB/s (2316–2464) | 1913.4 MB/s (1810–2032) | +23.9% |
| `vmess` | 1368.4 MB/s (1000–1542) | N/A | N/A | 1999.9 MB/s (1995–2036) | N/A | N/A |
| `anytls` | 1355.6 MB/s (936–1774) | N/A | N/A | 2133.1 MB/s (1871–2227) | N/A | N/A |
| `tuic` | 437.0 MB/s (409–453) | N/A | N/A | 452.7 MB/s (449–468) | N/A | N/A |
| `naive` | 1246.1 MB/s (1160–1308) | N/A | N/A | 1338.8 MB/s (1318–1402) | N/A | N/A |
| `http` | 4164.2 MB/s (4117–4413) | N/A | N/A | 4943.2 MB/s (4841–5112) | N/A | N/A |
| `socks` | 4362.8 MB/s (4203–4432) | N/A | N/A | 5058.1 MB/s (4895–5275) | N/A | N/A |
| `shadowtls` | 1912.8 MB/s (1784–1969) | N/A | N/A | 2736.5 MB/s (2143–2833) | N/A | N/A |
| `shadowtls-ss2022` | 2231.8 MB/s (1894–2340) | N/A | N/A | 2777.8 MB/s (2692–2962) | N/A | N/A |
| `shadowtls-snell-v6` | 1751.6 MB/s (1704–1783) | N/A | N/A | 2452.3 MB/s (2251–2474) | N/A | N/A |
| `shadowtls-vless-plain` | 4293.9 MB/s (3994–4326) | N/A | N/A | 5127.3 MB/s (4978–5283) | N/A | N/A |
| `shadowtls-vmess` | 1460.4 MB/s (1122–1512) | N/A | N/A | 2107.9 MB/s (2006–2146) | N/A | N/A |
| `shadowtls-trojan` | 1879.0 MB/s (1811–2085) | N/A | N/A | 2723.5 MB/s (2708–2794) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2197.9 MB/s (1939–2211) | 1329.8 MB/s (1109–1428) | +65.3% | 2616.9 MB/s (2338–2749) | 2115.5 MB/s (2080–2177) | +23.7% | 3.42 / 3.64 ms |
| `ss-chacha20` | 1202.5 MB/s (985–1293) | 893.3 MB/s (755–931) | +34.6% | 1419.6 MB/s (1387–1579) | 1391.4 MB/s (1358–1519) | +2.0% | 3.20 / 3.38 ms |
| `ss-2022` | 2240.5 MB/s (2094–2323) | 1484.3 MB/s (1371–1668) | +50.9% | 2702.1 MB/s (2636–2793) | 2534.6 MB/s (2529–2608) | +6.6% | 3.33 / 3.35 ms |
| `ss-2022-multi` | 2220.7 MB/s (1812–2285) | 1867.2 MB/s (1589–1921) | +18.9% | 2849.3 MB/s (2693–2916) | 2551.8 MB/s (2492–2591) | +11.7% | 3.28 / 3.74 ms |
| `vless-plain` | 4416.6 MB/s (4157–4507) | 1974.4 MB/s (1761–2112) | +123.7% | 4963.6 MB/s (4814–5106) | 3452.1 MB/s (3249–3493) | +43.8% | 3.26 / 3.65 ms |
| `vless-tls-vision` | 1808.6 MB/s (1729–1852) | 1261.3 MB/s (1153–1325) | +43.4% | 2470.3 MB/s (2404–2533) | 2048.7 MB/s (1899–2072) | +20.6% | 5.81 / 9.14 ms |
| `vless-reality-vision` | 1135.8 MB/s (1125–1295) | N/A | N/A | 2198.0 MB/s (1912–2336) | N/A | N/A | 9.16 / N/A ms |
| `trojan-tls` | 2028.1 MB/s (1994–2130) | 1568.0 MB/s (1534–1581) | +29.3% | 2624.5 MB/s (2553–2749) | 2277.9 MB/s (2251–2326) | +15.2% | 6.05 / 8.16 ms |
| `hysteria2` | 527.2 MB/s (424–571) | 525.2 MB/s (497–549) | +0.4% | 525.1 MB/s (507–539) | 521.2 MB/s (502–528) | +0.7% | 3.47 / 3.51 ms |
| `snell-v6` | 1570.0 MB/s (1554–1828) | 1340.6 MB/s (1313–1391) | +17.1% | 2370.5 MB/s (2316–2464) | 2005.0 MB/s (1979–2061) | +18.2% | 3.90 / 3.98 ms |
| `vmess` | 1368.4 MB/s (1000–1542) | N/A | N/A | 1999.9 MB/s (1995–2036) | N/A | N/A | 3.48 / N/A ms |
| `anytls` | 1355.6 MB/s (936–1774) | N/A | N/A | 2133.1 MB/s (1871–2227) | N/A | N/A | 2.77 / N/A ms |
| `tuic` | 437.0 MB/s (409–453) | N/A | N/A | 452.7 MB/s (449–468) | N/A | N/A | 3.48 / N/A ms |
| `naive` | 1246.1 MB/s (1160–1308) | N/A | N/A | 1338.8 MB/s (1318–1402) | N/A | N/A | 3.36 / N/A ms |
| `http` | 4164.2 MB/s (4117–4413) | N/A | N/A | 4943.2 MB/s (4841–5112) | N/A | N/A | 3.35 / N/A ms |
| `socks` | 4362.8 MB/s (4203–4432) | N/A | N/A | 5058.1 MB/s (4895–5275) | N/A | N/A | 3.51 / N/A ms |
| `shadowtls` | 1912.8 MB/s (1784–1969) | N/A | N/A | 2736.5 MB/s (2143–2833) | N/A | N/A | 3.54 / N/A ms |
| `shadowtls-ss2022` | 2231.8 MB/s (1894–2340) | N/A | N/A | 2777.8 MB/s (2692–2962) | N/A | N/A | 3.77 / N/A ms |
| `shadowtls-snell-v6` | 1751.6 MB/s (1704–1783) | N/A | N/A | 2452.3 MB/s (2251–2474) | N/A | N/A | 3.70 / N/A ms |
| `shadowtls-vless-plain` | 4293.9 MB/s (3994–4326) | N/A | N/A | 5127.3 MB/s (4978–5283) | N/A | N/A | 3.38 / N/A ms |
| `shadowtls-vmess` | 1460.4 MB/s (1122–1512) | N/A | N/A | 2107.9 MB/s (2006–2146) | N/A | N/A | 3.65 / N/A ms |
| `shadowtls-trojan` | 1879.0 MB/s (1811–2085) | N/A | N/A | 2723.5 MB/s (2708–2794) | N/A | N/A | 7.05 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2197.9 MB/s (1939–2211) | 637.7 MB/s (629–744) | +244.7% | 2616.9 MB/s (2338–2749) | 1419.1 MB/s (1344–1459) | +84.4% | 3.42 / 4.26 ms |
| `ss-chacha20` | 1202.5 MB/s (985–1293) | 554.3 MB/s (436–658) | +117.0% | 1419.6 MB/s (1387–1579) | 1129.7 MB/s (1042–1153) | +25.7% | 3.20 / 3.34 ms |
| `ss-2022` | 2240.5 MB/s (2094–2323) | 1283.7 MB/s (1142–1325) | +74.5% | 2702.1 MB/s (2636–2793) | 1986.0 MB/s (1874–2128) | +36.1% | 3.33 / 3.93 ms |
| `ss-2022-multi` | 2220.7 MB/s (1812–2285) | 1212.6 MB/s (1198–1262) | +83.1% | 2849.3 MB/s (2693–2916) | 2113.7 MB/s (1961–2202) | +34.8% | 3.28 / 3.65 ms |
| `vless-plain` | 4416.6 MB/s (4157–4507) | 4218.2 MB/s (3921–4432) | +4.7% | 4963.6 MB/s (4814–5106) | 4814.1 MB/s (4371–4891) | +3.1% | 3.26 / 3.35 ms |
| `vless-tls-vision` | 1808.6 MB/s (1729–1852) | 750.7 MB/s (684–790) | +140.9% | 2470.3 MB/s (2404–2533) | 1465.9 MB/s (1320–1539) | +68.5% | 5.81 / 14.85 ms |
| `vless-reality-vision` | 1135.8 MB/s (1125–1295) | N/A | N/A | 2198.0 MB/s (1912–2336) | N/A | N/A | 9.16 / N/A ms |
| `trojan-tls` | 2028.1 MB/s (1994–2130) | 741.0 MB/s (704–778) | +173.7% | 2624.5 MB/s (2553–2749) | 1451.0 MB/s (1417–1478) | +80.9% | 6.05 / 10.79 ms |
| `hysteria2` | 527.2 MB/s (424–571) | 398.9 MB/s (392–417) | +32.2% | 525.1 MB/s (507–539) | 356.7 MB/s (355–372) | +47.2% | 3.47 / 4.15 ms |
| `snell-v6` | 1570.0 MB/s (1554–1828) | 694.1 MB/s (592–704) | +126.2% | 2370.5 MB/s (2316–2464) | 1259.3 MB/s (1211–1315) | +88.2% | 3.90 / 4.04 ms |
| `vmess` | 1368.4 MB/s (1000–1542) | 649.1 MB/s (611–662) | +110.8% | 1999.9 MB/s (1995–2036) | 1260.0 MB/s (1147–1344) | +58.7% | 3.48 / 3.28 ms |
| `anytls` | 1355.6 MB/s (936–1774) | 1267.7 MB/s (1164–1323) | +6.9% | 2133.1 MB/s (1871–2227) | 1712.6 MB/s (1654–1767) | +24.6% | 2.77 / 5.03 ms |
| `tuic` | 437.0 MB/s (409–453) | 316.1 MB/s (313–319) | +38.2% | 452.7 MB/s (449–468) | 332.8 MB/s (317–343) | +36.0% | 3.48 / 3.63 ms |
| `naive` | 1246.1 MB/s (1160–1308) | N/A | N/A | 1338.8 MB/s (1318–1402) | N/A | N/A | 3.36 / N/A ms |
| `http` | 4164.2 MB/s (4117–4413) | 4294.7 MB/s (4259–4443) | -3.0% | 4943.2 MB/s (4841–5112) | 4733.7 MB/s (2758–4951) | +4.4% | 3.35 / 3.95 ms |
| `socks` | 4362.8 MB/s (4203–4432) | 3984.4 MB/s (3622–4418) | +9.5% | 5058.1 MB/s (4895–5275) | 4789.8 MB/s (2530–5087) | +5.6% | 3.51 / 3.71 ms |
| `shadowtls` | 1912.8 MB/s (1784–1969) | 469.6 MB/s (453–488) | +307.4% | 2736.5 MB/s (2143–2833) | 752.9 MB/s (736–791) | +263.5% | 3.54 / 37.59 ms |
| `shadowtls-ss2022` | 2231.8 MB/s (1894–2340) | 589.0 MB/s (493–618) | +278.9% | 2777.8 MB/s (2692–2962) | 900.6 MB/s (866–932) | +208.4% | 3.77 / 37.81 ms |
| `shadowtls-snell-v6` | 1751.6 MB/s (1704–1783) | 453.1 MB/s (385–464) | +286.6% | 2452.3 MB/s (2251–2474) | 713.7 MB/s (676–731) | +243.6% | 3.70 / 39.48 ms |
| `shadowtls-vless-plain` | 4293.9 MB/s (3994–4326) | 533.7 MB/s (439–547) | +704.5% | 5127.3 MB/s (4978–5283) | 849.5 MB/s (832–910) | +503.6% | 3.38 / 34.77 ms |
| `shadowtls-vmess` | 1460.4 MB/s (1122–1512) | 453.2 MB/s (404–471) | +222.2% | 2107.9 MB/s (2006–2146) | 741.2 MB/s (710–781) | +184.4% | 3.65 / 41.73 ms |
| `shadowtls-trojan` | 1879.0 MB/s (1811–2085) | 471.9 MB/s (460–478) | +298.2% | 2723.5 MB/s (2708–2794) | 767.9 MB/s (725–784) | +254.7% | 7.05 / 47.28 ms |
