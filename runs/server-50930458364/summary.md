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
| `ss-aes256` | **2140.5 MB/s (1806–2207)** | 579.5 MB/s (568–619) | +269.4% | **2388.0 MB/s (2209–2774)** | 1069.7 MB/s (1022–1126) | +123.2% | 3.02 / 3.74 ms |
| `ss-chacha20` | **1193.4 MB/s (969–1271)** | 545.1 MB/s (517–572) | +119.0% | **1505.0 MB/s (1474–1637)** | 906.5 MB/s (887–998) | +66.0% | 3.82 / 3.84 ms |
| `ss-2022` | **2232.0 MB/s (2160–2293)** | 1190.0 MB/s (1104–1311) | +87.6% | **2768.9 MB/s (2525–2879)** | 1723.0 MB/s (1653–1791) | +60.7% | 2.86 / 4.50 ms |
| `ss-2022-multi` | **2206.9 MB/s (1862–2318)** | 1233.9 MB/s (1153–1289) | +78.9% | **2778.9 MB/s (2661–2858)** | 1709.2 MB/s (1607–1800) | +62.6% | 3.50 / 3.32 ms |
| `vless-plain` | **4187.9 MB/s (3920–4325)** | 2740.8 MB/s (2630–2802) | +52.8% | **5031.0 MB/s (4743–5329)** | 3619.9 MB/s (3207–3850) | +39.0% | 3.16 / 4.41 ms |
| `vless-tls-vision` | **1740.0 MB/s (1665–1806)** | 709.3 MB/s (695–810) | +145.3% | **2469.5 MB/s (2403–2562)** | 1120.7 MB/s (1028–1181) | +120.4% | 6.37 / 14.99 ms |
| `vless-reality-vision` | **1775.9 MB/s (1767–1830)** | 742.5 MB/s (639–755) | +139.2% | **2495.6 MB/s (2467–2513)** | 1117.5 MB/s (1106–1166) | +123.3% | 6.16 / 28.15 ms |
| `trojan-tls` | **1925.8 MB/s (1866–2009)** | 724.1 MB/s (689–830) | +166.0% | **2593.8 MB/s (2542–2675)** | 1148.0 MB/s (1126–1255) | +125.9% | 5.07 / 15.99 ms |
| `hysteria2` | **501.2 MB/s (348–533)** | 393.9 MB/s (305–418) | +27.2% | **531.1 MB/s (529–547)** | 388.2 MB/s (368–424) | +36.8% | 2.97 / 5.29 ms |
| `snell-v6` | **1576.2 MB/s (1543–1768)** | 491.0 MB/s (470–520) | +221.0% | **2233.2 MB/s (2071–2377)** | 945.9 MB/s (909–979) | +136.1% | 5.22 / 4.44 ms |
| `vmess` | **1214.5 MB/s (1169–1305)** | 615.8 MB/s (608–628) | +97.2% | **1971.4 MB/s (1864–2009)** | 1087.0 MB/s (1000–1136) | +81.4% | 3.34 / 4.81 ms |
| `anytls` | **1233.4 MB/s (969–1384)** | 792.8 MB/s (761–889) | +55.6% | **1853.4 MB/s (1705–2106)** | 1243.4 MB/s (1136–1382) | +49.1% | 2.66 / 4.45 ms |
| `tuic` | **436.8 MB/s (395–448)** | 410.4 MB/s (396–421) | +6.4% | **448.8 MB/s (437–462)** | 385.5 MB/s (385–417) | +16.4% | 3.74 / 3.60 ms |
| `naive` | **1232.9 MB/s (1076–1303)** | 466.9 MB/s (428–478) | +164.1% | **1311.8 MB/s (1229–1400)** | 570.5 MB/s (555–760) | +129.9% | 3.43 / 6.30 ms |
| `http` | **4332.2 MB/s (4003–4408)** | 4100.4 MB/s (3420–4157) | +5.7% | **4873.1 MB/s (4541–5043)** | 4726.8 MB/s (4534–5093) | +3.1% | 3.70 / 4.97 ms |
| `socks` | **4209.3 MB/s (4025–4357)** | 4196.4 MB/s (4177–4225) | +0.3% | **4871.0 MB/s (4656–5141)** | 4788.2 MB/s (4538–4847) | +1.7% | 4.00 / 3.93 ms |
| `shadowtls` | **1925.6 MB/s (1748–2138)** | 343.4 MB/s (336–368) | +460.8% | **2656.6 MB/s (2607–2730)** | 547.8 MB/s (533–587) | +385.0% | 3.35 / 25.47 ms |
| `shadowtls-ss2022` | **2084.7 MB/s (1832–2250)** | 481.0 MB/s (467–509) | +333.4% | **2829.7 MB/s (2542–2856)** | 797.8 MB/s (765–842) | +254.7% | 3.74 / 26.08 ms |
| `shadowtls-snell-v6` | **1730.5 MB/s (1523–1758)** | 373.5 MB/s (365–395) | +363.4% | **2321.8 MB/s (2237–2398)** | 687.4 MB/s (624–695) | +237.8% | 3.85 / 27.31 ms |
| `shadowtls-vless-plain` | **4311.4 MB/s (3825–4448)** | 551.2 MB/s (533–563) | +682.2% | **4847.4 MB/s (4447–5080)** | 1009.2 MB/s (940–1017) | +380.3% | 4.22 / 25.04 ms |
| `shadowtls-vmess` | **1261.0 MB/s (992–1491)** | 362.1 MB/s (347–388) | +248.3% | **1935.6 MB/s (1862–1987)** | 612.3 MB/s (597–633) | +216.1% | 3.58 / 25.43 ms |
| `shadowtls-trojan` | **1836.1 MB/s (1763–2001)** | 434.2 MB/s (416–473) | +322.9% | **2574.1 MB/s (2480–2603)** | 716.9 MB/s (704–738) | +259.0% | 5.21 / 31.35 ms |
| `trusttunnel-h2` | **1037.8 MB/s (967–1190)** | - | - | **1701.3 MB/s (1665–1758)** | - | - | 3.20 / - ms |
| `trusttunnel-h3` | **452.1 MB/s (394–457)** | - | - | **845.3 MB/s (795–886)** | - | - | 3.12 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2140.5 MB/s (1806–2207) | 1041.9 MB/s (873–1068) | +105.5% | 2388.0 MB/s (2209–2774) | 1878.8 MB/s (1822–1900) | +27.1% |
| `ss-chacha20` | 1193.4 MB/s (969–1271) | 779.5 MB/s (768–788) | +53.1% | 1505.0 MB/s (1474–1637) | 1345.1 MB/s (1290–1402) | +11.9% |
| `ss-2022` | 2232.0 MB/s (2160–2293) | 1381.6 MB/s (1194–1418) | +61.6% | 2768.9 MB/s (2525–2879) | 2369.6 MB/s (2268–2403) | +16.8% |
| `ss-2022-multi` | 2206.9 MB/s (1862–2318) | N/A | N/A | 2778.9 MB/s (2661–2858) | N/A | N/A |
| `vless-plain` | 4187.9 MB/s (3920–4325) | 2828.7 MB/s (2795–3024) | +48.1% | 5031.0 MB/s (4743–5329) | 4148.5 MB/s (3942–4224) | +21.3% |
| `vless-tls-vision` | 1740.0 MB/s (1665–1806) | 1392.6 MB/s (1270–1556) | +25.0% | 2469.5 MB/s (2403–2562) | 2220.9 MB/s (2104–2285) | +11.2% |
| `vless-reality-vision` | 1775.9 MB/s (1767–1830) | 1132.7 MB/s (1057–1283) | +56.8% | 2495.6 MB/s (2467–2513) | 1955.5 MB/s (1808–2027) | +27.6% |
| `trojan-tls` | 1925.8 MB/s (1866–2009) | 1238.3 MB/s (1229–1464) | +55.5% | 2593.8 MB/s (2542–2675) | 2350.6 MB/s (2239–2393) | +10.3% |
| `hysteria2` | 501.2 MB/s (348–533) | 434.6 MB/s (406–445) | +15.3% | 531.1 MB/s (529–547) | 493.3 MB/s (474–516) | +7.7% |
| `snell-v6` | 1576.2 MB/s (1543–1768) | 1043.3 MB/s (963–1213) | +51.1% | 2233.2 MB/s (2071–2377) | 1987.3 MB/s (1854–2020) | +12.4% |
| `vmess` | 1214.5 MB/s (1169–1305) | N/A | N/A | 1971.4 MB/s (1864–2009) | N/A | N/A |
| `anytls` | 1233.4 MB/s (969–1384) | N/A | N/A | 1853.4 MB/s (1705–2106) | N/A | N/A |
| `tuic` | 436.8 MB/s (395–448) | N/A | N/A | 448.8 MB/s (437–462) | N/A | N/A |
| `naive` | 1232.9 MB/s (1076–1303) | N/A | N/A | 1311.8 MB/s (1229–1400) | N/A | N/A |
| `http` | 4332.2 MB/s (4003–4408) | N/A | N/A | 4873.1 MB/s (4541–5043) | N/A | N/A |
| `socks` | 4209.3 MB/s (4025–4357) | N/A | N/A | 4871.0 MB/s (4656–5141) | N/A | N/A |
| `shadowtls` | 1925.6 MB/s (1748–2138) | N/A | N/A | 2656.6 MB/s (2607–2730) | N/A | N/A |
| `shadowtls-ss2022` | 2084.7 MB/s (1832–2250) | N/A | N/A | 2829.7 MB/s (2542–2856) | N/A | N/A |
| `shadowtls-snell-v6` | 1730.5 MB/s (1523–1758) | N/A | N/A | 2321.8 MB/s (2237–2398) | N/A | N/A |
| `shadowtls-vless-plain` | 4311.4 MB/s (3825–4448) | N/A | N/A | 4847.4 MB/s (4447–5080) | N/A | N/A |
| `shadowtls-vmess` | 1261.0 MB/s (992–1491) | N/A | N/A | 1935.6 MB/s (1862–1987) | N/A | N/A |
| `shadowtls-trojan` | 1836.1 MB/s (1763–2001) | N/A | N/A | 2574.1 MB/s (2480–2603) | N/A | N/A |
| `trusttunnel-h2` | 1037.8 MB/s (967–1190) | N/A | N/A | 1701.3 MB/s (1665–1758) | N/A | N/A |
| `trusttunnel-h3` | 452.1 MB/s (394–457) | N/A | N/A | 845.3 MB/s (795–886) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1037.8 MB/s (967–1190) | 481.7 MB/s (451–497) | +115.4% | 1701.3 MB/s (1665–1758) | 592.8 MB/s (590–598) | +187.0% | 3.20 / 3.82 ms | 0.625 / 3.250 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2140.5 MB/s (1806–2207) | 1273.3 MB/s (1198–1327) | +68.1% | 2388.0 MB/s (2209–2774) | 2154.7 MB/s (2094–2168) | +10.8% | 3.02 / 4.07 ms |
| `ss-chacha20` | 1193.4 MB/s (969–1271) | 957.5 MB/s (791–979) | +24.6% | 1505.0 MB/s (1474–1637) | 1395.5 MB/s (998–1488) | +7.8% | 3.82 / 4.30 ms |
| `ss-2022` | 2232.0 MB/s (2160–2293) | 1626.8 MB/s (1474–1930) | +37.2% | 2768.9 MB/s (2525–2879) | 2561.9 MB/s (2404–2668) | +8.1% | 2.86 / 3.54 ms |
| `ss-2022-multi` | 2206.9 MB/s (1862–2318) | 1795.0 MB/s (1559–1957) | +22.9% | 2778.9 MB/s (2661–2858) | 2511.3 MB/s (2283–2579) | +10.7% | 3.50 / 3.14 ms |
| `vless-plain` | 4187.9 MB/s (3920–4325) | 2133.4 MB/s (2075–2188) | +96.3% | 5031.0 MB/s (4743–5329) | 1861.1 MB/s (1595–3213) | +170.3% | 3.16 / 3.58 ms |
| `vless-tls-vision` | 1740.0 MB/s (1665–1806) | 1223.8 MB/s (1214–1265) | +42.2% | 2469.5 MB/s (2403–2562) | 1987.3 MB/s (1890–2108) | +24.3% | 6.37 / 7.76 ms |
| `vless-reality-vision` | 1775.9 MB/s (1767–1830) | N/A | N/A | 2495.6 MB/s (2467–2513) | N/A | N/A | 6.16 / N/A ms |
| `trojan-tls` | 1925.8 MB/s (1866–2009) | 1584.1 MB/s (1538–1622) | +21.6% | 2593.8 MB/s (2542–2675) | 2337.2 MB/s (2257–2365) | +11.0% | 5.07 / 6.63 ms |
| `hysteria2` | 501.2 MB/s (348–533) | 501.2 MB/s (483–548) | -0.0% | 531.1 MB/s (529–547) | 517.9 MB/s (500–535) | +2.6% | 2.97 / 3.64 ms |
| `snell-v6` | 1576.2 MB/s (1543–1768) | 1282.5 MB/s (1185–1413) | +22.9% | 2233.2 MB/s (2071–2377) | 2032.9 MB/s (1947–2050) | +9.9% | 5.22 / 4.77 ms |
| `vmess` | 1214.5 MB/s (1169–1305) | N/A | N/A | 1971.4 MB/s (1864–2009) | N/A | N/A | 3.34 / N/A ms |
| `anytls` | 1233.4 MB/s (969–1384) | N/A | N/A | 1853.4 MB/s (1705–2106) | N/A | N/A | 2.66 / N/A ms |
| `tuic` | 436.8 MB/s (395–448) | N/A | N/A | 448.8 MB/s (437–462) | N/A | N/A | 3.74 / N/A ms |
| `naive` | 1232.9 MB/s (1076–1303) | N/A | N/A | 1311.8 MB/s (1229–1400) | N/A | N/A | 3.43 / N/A ms |
| `http` | 4332.2 MB/s (4003–4408) | N/A | N/A | 4873.1 MB/s (4541–5043) | N/A | N/A | 3.70 / N/A ms |
| `socks` | 4209.3 MB/s (4025–4357) | N/A | N/A | 4871.0 MB/s (4656–5141) | N/A | N/A | 4.00 / N/A ms |
| `shadowtls` | 1925.6 MB/s (1748–2138) | N/A | N/A | 2656.6 MB/s (2607–2730) | N/A | N/A | 3.35 / N/A ms |
| `shadowtls-ss2022` | 2084.7 MB/s (1832–2250) | N/A | N/A | 2829.7 MB/s (2542–2856) | N/A | N/A | 3.74 / N/A ms |
| `shadowtls-snell-v6` | 1730.5 MB/s (1523–1758) | N/A | N/A | 2321.8 MB/s (2237–2398) | N/A | N/A | 3.85 / N/A ms |
| `shadowtls-vless-plain` | 4311.4 MB/s (3825–4448) | N/A | N/A | 4847.4 MB/s (4447–5080) | N/A | N/A | 4.22 / N/A ms |
| `shadowtls-vmess` | 1261.0 MB/s (992–1491) | N/A | N/A | 1935.6 MB/s (1862–1987) | N/A | N/A | 3.58 / N/A ms |
| `shadowtls-trojan` | 1836.1 MB/s (1763–2001) | N/A | N/A | 2574.1 MB/s (2480–2603) | N/A | N/A | 5.21 / N/A ms |
| `trusttunnel-h2` | 1037.8 MB/s (967–1190) | N/A | N/A | 1701.3 MB/s (1665–1758) | N/A | N/A | 3.20 / N/A ms |
| `trusttunnel-h3` | 452.1 MB/s (394–457) | N/A | N/A | 845.3 MB/s (795–886) | N/A | N/A | 3.12 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2140.5 MB/s (1806–2207) | 692.6 MB/s (637–753) | +209.0% | 2388.0 MB/s (2209–2774) | 1424.7 MB/s (1377–1486) | +67.6% | 3.02 / 3.74 ms |
| `ss-chacha20` | 1193.4 MB/s (969–1271) | 608.3 MB/s (588–679) | +96.2% | 1505.0 MB/s (1474–1637) | 1150.1 MB/s (1050–1214) | +30.9% | 3.82 / 3.42 ms |
| `ss-2022` | 2232.0 MB/s (2160–2293) | 1236.5 MB/s (1159–1314) | +80.5% | 2768.9 MB/s (2525–2879) | 2036.2 MB/s (1688–2109) | +36.0% | 2.86 / 4.58 ms |
| `ss-2022-multi` | 2206.9 MB/s (1862–2318) | 1276.6 MB/s (1194–1375) | +72.9% | 2778.9 MB/s (2661–2858) | 2055.3 MB/s (1942–2122) | +35.2% | 3.50 / 3.88 ms |
| `vless-plain` | 4187.9 MB/s (3920–4325) | 4194.3 MB/s (4148–4293) | -0.2% | 5031.0 MB/s (4743–5329) | 2719.2 MB/s (2602–3340) | +85.0% | 3.16 / 3.80 ms |
| `vless-tls-vision` | 1740.0 MB/s (1665–1806) | 756.8 MB/s (722–816) | +129.9% | 2469.5 MB/s (2403–2562) | 1500.2 MB/s (1430–1592) | +64.6% | 6.37 / 6.00 ms |
| `vless-reality-vision` | 1775.9 MB/s (1767–1830) | 717.1 MB/s (704–797) | +147.7% | 2495.6 MB/s (2467–2513) | 1437.3 MB/s (1422–1497) | +73.6% | 6.16 / 13.27 ms |
| `trojan-tls` | 1925.8 MB/s (1866–2009) | 750.8 MB/s (723–800) | +156.5% | 2593.8 MB/s (2542–2675) | 1326.0 MB/s (1298–1653) | +95.6% | 5.07 / 9.95 ms |
| `hysteria2` | 501.2 MB/s (348–533) | 394.4 MB/s (293–423) | +27.1% | 531.1 MB/s (529–547) | 357.5 MB/s (307–367) | +48.6% | 2.97 / 3.71 ms |
| `snell-v6` | 1576.2 MB/s (1543–1768) | 662.1 MB/s (577–711) | +138.1% | 2233.2 MB/s (2071–2377) | 1217.0 MB/s (1177–1323) | +83.5% | 5.22 / 5.66 ms |
| `vmess` | 1214.5 MB/s (1169–1305) | 662.0 MB/s (652–696) | +83.4% | 1971.4 MB/s (1864–2009) | 1264.5 MB/s (1203–1296) | +55.9% | 3.34 / 4.80 ms |
| `anytls` | 1233.4 MB/s (969–1384) | 1249.4 MB/s (1053–1257) | -1.3% | 1853.4 MB/s (1705–2106) | 1711.0 MB/s (1676–1783) | +8.3% | 2.66 / 5.31 ms |
| `tuic` | 436.8 MB/s (395–448) | 324.0 MB/s (321–330) | +34.8% | 448.8 MB/s (437–462) | 328.9 MB/s (326–342) | +36.5% | 3.74 / 3.47 ms |
| `naive` | 1232.9 MB/s (1076–1303) | **FAIL** | timed out | 1311.8 MB/s (1229–1400) | **FAIL** | — | 3.43 / FAIL |
| `http` | 4332.2 MB/s (4003–4408) | 4220.5 MB/s (4053–4372) | +2.6% | 4873.1 MB/s (4541–5043) | 4707.1 MB/s (2877–4808) | +3.5% | 3.70 / 4.82 ms |
| `socks` | 4209.3 MB/s (4025–4357) | 919.3 MB/s (807–949) | +357.9% | 4871.0 MB/s (4656–5141) | 4655.1 MB/s (4448–5152) | +4.6% | 4.00 / 3.95 ms |
| `shadowtls` | 1925.6 MB/s (1748–2138) | 470.5 MB/s (461–482) | +309.2% | 2656.6 MB/s (2607–2730) | 802.9 MB/s (739–809) | +230.9% | 3.35 / 25.04 ms |
| `shadowtls-ss2022` | 2084.7 MB/s (1832–2250) | 607.1 MB/s (598–659) | +243.4% | 2829.7 MB/s (2542–2856) | 921.3 MB/s (897–942) | +207.1% | 3.74 / 24.81 ms |
| `shadowtls-snell-v6` | 1730.5 MB/s (1523–1758) | 458.5 MB/s (452–469) | +277.4% | 2321.8 MB/s (2237–2398) | 748.8 MB/s (718–772) | +210.0% | 3.85 / 23.28 ms |
| `shadowtls-vless-plain` | 4311.4 MB/s (3825–4448) | 552.2 MB/s (542–561) | +680.7% | 4847.4 MB/s (4447–5080) | 908.5 MB/s (887–932) | +433.6% | 4.22 / 22.84 ms |
| `shadowtls-vmess` | 1261.0 MB/s (992–1491) | 462.2 MB/s (449–469) | +172.8% | 1935.6 MB/s (1862–1987) | 768.6 MB/s (751–799) | +151.8% | 3.58 / 19.65 ms |
| `shadowtls-trojan` | 1836.1 MB/s (1763–2001) | 460.7 MB/s (455–489) | +298.6% | 2574.1 MB/s (2480–2603) | 781.8 MB/s (754–788) | +229.2% | 5.21 / 32.38 ms |
| `trusttunnel-h2` | 1037.8 MB/s (967–1190) | N/A | N/A | 1701.3 MB/s (1665–1758) | N/A | N/A | 3.20 / N/A ms |
| `trusttunnel-h3` | 452.1 MB/s (394–457) | N/A | N/A | 845.3 MB/s (795–886) | N/A | N/A | 3.12 / N/A ms |
