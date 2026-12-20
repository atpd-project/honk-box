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
| `ss-aes256` | **1899.1 MB/s (1742–1922)** | 742.6 MB/s (695–779) | +155.7% | **2262.9 MB/s (2152–2296)** | 1256.5 MB/s (1188–1359) | +80.1% | 3.74 / 4.75 ms |
| `ss-chacha20` | **1015.6 MB/s (797–1033)** | 544.6 MB/s (530–609) | +86.5% | **1138.7 MB/s (994–1181)** | 920.9 MB/s (894–935) | +23.6% | 3.41 / 4.20 ms |
| `ss-2022` | **1851.3 MB/s (1789–1938)** | 1269.2 MB/s (1228–1325) | +45.9% | **2412.3 MB/s (2245–2455)** | 1790.4 MB/s (1707–1931) | +34.7% | 3.73 / 4.89 ms |
| `ss-2022-multi` | **1849.4 MB/s (1747–1975)** | 1345.0 MB/s (1174–1444) | +37.5% | **2393.6 MB/s (2212–2514)** | 1745.9 MB/s (1590–1815) | +37.1% | 3.32 / 4.18 ms |
| `vless-plain` | **3501.9 MB/s (3135–3728)** | 2409.1 MB/s (2165–2664) | +45.4% | **4560.3 MB/s (4259–4699)** | 3275.2 MB/s (3128–3623) | +39.2% | 3.15 / 4.21 ms |
| `vless-tls-vision` | **1771.1 MB/s (1533–1782)** | 834.7 MB/s (777–847) | +112.2% | **2071.2 MB/s (2015–2143)** | 1251.8 MB/s (1239–1346) | +65.5% | 5.21 / 11.08 ms |
| `vless-reality-vision` | **1418.0 MB/s (1303–1663)** | 758.7 MB/s (736–853) | +86.9% | **1927.5 MB/s (1866–2060)** | 1156.1 MB/s (1140–1200) | +66.7% | 6.81 / 32.13 ms |
| `trojan-tls` | **1800.1 MB/s (1631–1938)** | 826.7 MB/s (812–869) | +117.8% | **2226.6 MB/s (2223–2312)** | 1248.9 MB/s (1237–1311) | +78.3% | 5.00 / 16.53 ms |
| `hysteria2` | **554.2 MB/s (494–595)** | 379.9 MB/s (361–423) | +45.9% | **565.6 MB/s (563–588)** | 344.0 MB/s (337–365) | +64.4% | 3.40 / 5.24 ms |
| `snell-v6` | **1570.7 MB/s (1473–1658)** | 629.7 MB/s (592–684) | +149.4% | **2008.8 MB/s (1995–2092)** | 1039.6 MB/s (1027–1125) | +93.2% | 4.08 / 5.35 ms |
| `vmess` | **1326.5 MB/s (1191–1399)** | 759.5 MB/s (716–840) | +74.7% | **1791.3 MB/s (1677–1831)** | 1260.1 MB/s (1101–1378) | +42.2% | 3.30 / 5.84 ms |
| `anytls` | **1315.4 MB/s (911–1639)** | 953.8 MB/s (881–1059) | +37.9% | **1762.3 MB/s (1344–1911)** | 1465.8 MB/s (1387–1575) | +20.2% | 3.79 / 7.50 ms |
| `tuic` | **429.4 MB/s (412–447)** | 407.5 MB/s (389–421) | +5.4% | **466.3 MB/s (450–471)** | 370.4 MB/s (362–387) | +25.9% | 3.41 / 4.59 ms |
| `naive` | **1256.1 MB/s (1125–1271)** | 523.2 MB/s (485–560) | +140.1% | **1252.7 MB/s (1215–1283)** | 607.0 MB/s (576–674) | +106.4% | 3.68 / 5.67 ms |
| `http` | **3742.6 MB/s (3354–3789)** | 3124.4 MB/s (2927–3300) | +19.8% | **4542.7 MB/s (4053–4654)** | 4348.8 MB/s (4268–4655) | +4.5% | 3.97 / 4.73 ms |
| `socks` | **3245.8 MB/s (3086–3539)** | 3145.3 MB/s (3135–3291) | +3.2% | **4366.2 MB/s (3701–4633)** | 4302.3 MB/s (4169–4378) | +1.5% | 3.80 / 4.39 ms |
| `shadowtls` | **1858.1 MB/s (1748–1940)** | 381.7 MB/s (328–394) | +386.8% | **2374.3 MB/s (2288–2415)** | 561.2 MB/s (551–589) | +323.1% | 3.51 / 50.64 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1899.1 MB/s (1742–1922) | 1017.4 MB/s (977–1140) | +86.7% | 2262.9 MB/s (2152–2296) | 1855.8 MB/s (1798–1962) | +21.9% |
| `ss-chacha20` | 1015.6 MB/s (797–1033) | 650.1 MB/s (605–765) | +56.2% | 1138.7 MB/s (994–1181) | 1121.3 MB/s (1095–1141) | +1.6% |
| `ss-2022` | 1851.3 MB/s (1789–1938) | 1146.3 MB/s (1118–1281) | +61.5% | 2412.3 MB/s (2245–2455) | 1961.2 MB/s (1905–2109) | +23.0% |
| `ss-2022-multi` | 1849.4 MB/s (1747–1975) | N/A | N/A | 2393.6 MB/s (2212–2514) | N/A | N/A |
| `vless-plain` | 3501.9 MB/s (3135–3728) | 2725.6 MB/s (2504–3053) | +28.5% | 4560.3 MB/s (4259–4699) | 3993.5 MB/s (3695–4337) | +14.2% |
| `vless-tls-vision` | 1771.1 MB/s (1533–1782) | 1286.3 MB/s (1193–1414) | +37.7% | 2071.2 MB/s (2015–2143) | 1920.3 MB/s (1833–1992) | +7.9% |
| `vless-reality-vision` | 1418.0 MB/s (1303–1663) | N/A | N/A | 1927.5 MB/s (1866–2060) | N/A | N/A |
| `trojan-tls` | 1800.1 MB/s (1631–1938) | 1170.5 MB/s (1120–1430) | +53.8% | 2226.6 MB/s (2223–2312) | 1950.8 MB/s (1874–2065) | +14.1% |
| `hysteria2` | 554.2 MB/s (494–595) | 413.8 MB/s (369–415) | +33.9% | 565.6 MB/s (563–588) | 462.3 MB/s (456–476) | +22.4% |
| `snell-v6` | 1570.7 MB/s (1473–1658) | 875.9 MB/s (852–886) | +79.3% | 2008.8 MB/s (1995–2092) | 1637.3 MB/s (1555–1663) | +22.7% |
| `vmess` | 1326.5 MB/s (1191–1399) | N/A | N/A | 1791.3 MB/s (1677–1831) | N/A | N/A |
| `anytls` | 1315.4 MB/s (911–1639) | N/A | N/A | 1762.3 MB/s (1344–1911) | N/A | N/A |
| `tuic` | 429.4 MB/s (412–447) | N/A | N/A | 466.3 MB/s (450–471) | N/A | N/A |
| `naive` | 1256.1 MB/s (1125–1271) | N/A | N/A | 1252.7 MB/s (1215–1283) | N/A | N/A |
| `http` | 3742.6 MB/s (3354–3789) | N/A | N/A | 4542.7 MB/s (4053–4654) | N/A | N/A |
| `socks` | 3245.8 MB/s (3086–3539) | N/A | N/A | 4366.2 MB/s (3701–4633) | N/A | N/A |
| `shadowtls` | 1858.1 MB/s (1748–1940) | N/A | N/A | 2374.3 MB/s (2288–2415) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1899.1 MB/s (1742–1922) | 1600.2 MB/s (1236–1637) | +18.7% | 2262.9 MB/s (2152–2296) | 1941.7 MB/s (1875–2011) | +16.5% | 3.74 / 3.53 ms |
| `ss-chacha20` | 1015.6 MB/s (797–1033) | 873.7 MB/s (833–909) | +16.2% | 1138.7 MB/s (994–1181) | 1108.4 MB/s (1078–1198) | +2.7% | 3.41 / 3.68 ms |
| `ss-2022` | 1851.3 MB/s (1789–1938) | 1550.6 MB/s (1465–1654) | +19.4% | 2412.3 MB/s (2245–2455) | 2262.0 MB/s (2173–2311) | +6.6% | 3.73 / 3.59 ms |
| `ss-2022-multi` | 1849.4 MB/s (1747–1975) | 1878.5 MB/s (1602–1934) | -1.5% | 2393.6 MB/s (2212–2514) | 2190.1 MB/s (2163–2384) | +9.3% | 3.32 / 3.83 ms |
| `vless-plain` | 3501.9 MB/s (3135–3728) | 2001.5 MB/s (1962–2038) | +75.0% | 4560.3 MB/s (4259–4699) | 3053.3 MB/s (2866–3083) | +49.4% | 3.15 / 3.66 ms |
| `vless-tls-vision` | 1771.1 MB/s (1533–1782) | 1248.5 MB/s (1154–1393) | +41.9% | 2071.2 MB/s (2015–2143) | 1865.5 MB/s (1815–1942) | +11.0% | 5.21 / 6.95 ms |
| `vless-reality-vision` | 1418.0 MB/s (1303–1663) | N/A | N/A | 1927.5 MB/s (1866–2060) | N/A | N/A | 6.81 / N/A ms |
| `trojan-tls` | 1800.1 MB/s (1631–1938) | 1514.3 MB/s (1454–1709) | +18.9% | 2226.6 MB/s (2223–2312) | 1981.9 MB/s (1926–2019) | +12.3% | 5.00 / 8.74 ms |
| `hysteria2` | 554.2 MB/s (494–595) | 542.6 MB/s (474–556) | +2.1% | 565.6 MB/s (563–588) | 539.3 MB/s (526–555) | +4.9% | 3.40 / 3.94 ms |
| `snell-v6` | 1570.7 MB/s (1473–1658) | 1506.5 MB/s (1159–1550) | +4.3% | 2008.8 MB/s (1995–2092) | 1782.6 MB/s (1744–1797) | +12.7% | 4.08 / 3.88 ms |
| `vmess` | 1326.5 MB/s (1191–1399) | N/A | N/A | 1791.3 MB/s (1677–1831) | N/A | N/A | 3.30 / N/A ms |
| `anytls` | 1315.4 MB/s (911–1639) | N/A | N/A | 1762.3 MB/s (1344–1911) | N/A | N/A | 3.79 / N/A ms |
| `tuic` | 429.4 MB/s (412–447) | N/A | N/A | 466.3 MB/s (450–471) | N/A | N/A | 3.41 / N/A ms |
| `naive` | 1256.1 MB/s (1125–1271) | N/A | N/A | 1252.7 MB/s (1215–1283) | N/A | N/A | 3.68 / N/A ms |
| `http` | 3742.6 MB/s (3354–3789) | N/A | N/A | 4542.7 MB/s (4053–4654) | N/A | N/A | 3.97 / N/A ms |
| `socks` | 3245.8 MB/s (3086–3539) | N/A | N/A | 4366.2 MB/s (3701–4633) | N/A | N/A | 3.80 / N/A ms |
| `shadowtls` | 1858.1 MB/s (1748–1940) | N/A | N/A | 2374.3 MB/s (2288–2415) | N/A | N/A | 3.51 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1899.1 MB/s (1742–1922) | 809.7 MB/s (777–843) | +134.5% | 2262.9 MB/s (2152–2296) | 1501.3 MB/s (1359–1567) | +50.7% | 3.74 / 3.87 ms |
| `ss-chacha20` | 1015.6 MB/s (797–1033) | 634.9 MB/s (536–667) | +60.0% | 1138.7 MB/s (994–1181) | 979.8 MB/s (948–1037) | +16.2% | 3.41 / 3.86 ms |
| `ss-2022` | 1851.3 MB/s (1789–1938) | 1309.4 MB/s (1253–1388) | +41.4% | 2412.3 MB/s (2245–2455) | 1963.3 MB/s (1928–2016) | +22.9% | 3.73 / 3.85 ms |
| `ss-2022-multi` | 1849.4 MB/s (1747–1975) | 1257.4 MB/s (1182–1553) | +47.1% | 2393.6 MB/s (2212–2514) | 1940.4 MB/s (1901–2107) | +23.4% | 3.32 / 3.86 ms |
| `vless-plain` | 3501.9 MB/s (3135–3728) | 3193.3 MB/s (3159–3454) | +9.7% | 4560.3 MB/s (4259–4699) | 3055.1 MB/s (3007–3291) | +49.3% | 3.15 / 3.87 ms |
| `vless-tls-vision` | 1771.1 MB/s (1533–1782) | 835.4 MB/s (713–898) | +112.0% | 2071.2 MB/s (2015–2143) | 1148.0 MB/s (950–1167) | +80.4% | 5.21 / 15.09 ms |
| `vless-reality-vision` | 1418.0 MB/s (1303–1663) | N/A | N/A | 1927.5 MB/s (1866–2060) | N/A | N/A | 6.81 / N/A ms |
| `trojan-tls` | 1800.1 MB/s (1631–1938) | 879.6 MB/s (793–971) | +104.6% | 2226.6 MB/s (2223–2312) | 1312.7 MB/s (1301–1546) | +69.6% | 5.00 / 9.61 ms |
| `hysteria2` | 554.2 MB/s (494–595) | 417.2 MB/s (369–430) | +32.8% | 565.6 MB/s (563–588) | 382.6 MB/s (367–387) | +47.8% | 3.40 / 3.83 ms |
| `snell-v6` | 1570.7 MB/s (1473–1658) | 730.6 MB/s (592–791) | +115.0% | 2008.8 MB/s (1995–2092) | 1372.6 MB/s (1336–1411) | +46.4% | 4.08 / 5.38 ms |
| `vmess` | 1326.5 MB/s (1191–1399) | 735.7 MB/s (676–806) | +80.3% | 1791.3 MB/s (1677–1831) | 1425.1 MB/s (1396–1463) | +25.7% | 3.30 / 5.62 ms |
| `anytls` | 1315.4 MB/s (911–1639) | 1207.5 MB/s (937–1238) | +8.9% | 1762.3 MB/s (1344–1911) | 1507.7 MB/s (1412–1584) | +16.9% | 3.79 / 4.76 ms |
| `tuic` | 429.4 MB/s (412–447) | 324.2 MB/s (305–328) | +32.4% | 466.3 MB/s (450–471) | 331.0 MB/s (327–339) | +40.9% | 3.41 / 3.79 ms |
| `naive` | 1256.1 MB/s (1125–1271) | N/A | N/A | 1252.7 MB/s (1215–1283) | N/A | N/A | 3.68 / N/A ms |
| `http` | 3742.6 MB/s (3354–3789) | 3302.9 MB/s (3038–3376) | +13.3% | 4542.7 MB/s (4053–4654) | 3943.0 MB/s (3000–4335) | +15.2% | 3.97 / 4.27 ms |
| `socks` | 3245.8 MB/s (3086–3539) | 3166.9 MB/s (3099–3311) | +2.5% | 4366.2 MB/s (3701–4633) | 4157.3 MB/s (4119–4259) | +5.0% | 3.80 / 3.95 ms |
| `shadowtls` | 1858.1 MB/s (1748–1940) | 459.7 MB/s (445–470) | +304.2% | 2374.3 MB/s (2288–2415) | 653.3 MB/s (651–684) | +263.4% | 3.51 / 46.34 ms |
