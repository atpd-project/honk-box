## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `Intel(R) Xeon(R) 6975P-C` (4 vCPU, 15.3 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2362.0 MB/s (2233–2491)** | 1311.3 MB/s (1087–1382) | +80.1% | **3080.7 MB/s (2802–3212)** | 1781.4 MB/s (1724–1884) | +72.9% | 2.41 / 3.31 ms |
| `ss-chacha20` | **1155.4 MB/s (955–1335)** | 742.0 MB/s (730–946) | +55.7% | **1557.9 MB/s (1322–1661)** | 1258.3 MB/s (1205–1356) | +23.8% | 2.17 / 3.06 ms |
| `ss-2022` | **1809.1 MB/s (1722–1931)** | 1603.5 MB/s (1471–1985) | +12.8% | **2670.4 MB/s (2620–2775)** | 2367.7 MB/s (2295–2449) | +12.8% | 2.24 / 3.43 ms |
| `ss-2022-multi` | **2138.9 MB/s (1787–2195)** | 1579.8 MB/s (1521–1925) | +35.4% | **2639.6 MB/s (2377–2839)** | 2370.4 MB/s (2297–2442) | +11.4% | 2.32 / 3.20 ms |
| `vless-plain` | **4833.8 MB/s (4364–5003)** | 2835.0 MB/s (2483–3498) | +70.5% | **5611.0 MB/s (5466–6243)** | 4043.0 MB/s (3892–4777) | +38.8% | 2.17 / 3.18 ms |
| `vless-tls-vision` | **2359.1 MB/s (1973–2521)** | 1342.4 MB/s (1250–1434) | +75.7% | **2658.4 MB/s (2589–2743)** | 1814.5 MB/s (1667–1828) | +46.5% | 6.30 / 10.38 ms |
| `vless-reality-vision` | **1919.9 MB/s (1839–2253)** | 1225.5 MB/s (1067–1278) | +56.7% | **2731.1 MB/s (2557–2777)** | 1661.3 MB/s (1643–1703) | +64.4% | 7.17 / 21.70 ms |
| `trojan-tls` | **2585.0 MB/s (2146–2704)** | 1303.3 MB/s (1190–1493) | +98.3% | **2920.1 MB/s (2843–3190)** | 1839.1 MB/s (1773–1896) | +58.8% | 4.82 / 6.91 ms |
| `hysteria2` | **864.0 MB/s (763–909)** | 560.2 MB/s (532–578) | +54.2% | **834.9 MB/s (831–853)** | 496.1 MB/s (478–523) | +68.3% | 2.16 / 3.23 ms |
| `snell-v6` | **1991.8 MB/s (1942–2011)** | 1011.2 MB/s (912–1050) | +97.0% | **2654.1 MB/s (2506–2820)** | 1467.5 MB/s (1433–1578) | +80.9% | 2.75 / 4.32 ms |
| `vmess` | **1767.5 MB/s (1548–1788)** | 1183.1 MB/s (1094–1270) | +49.4% | **2486.0 MB/s (2384–2568)** | 1792.2 MB/s (1732–1917) | +38.7% | 2.36 / 2.98 ms |
| `anytls` | **2054.9 MB/s (1412–2183)** | 1307.7 MB/s (1219–1535) | +57.1% | **2203.5 MB/s (1858–2420)** | 2099.9 MB/s (1989–2126) | +4.9% | 2.09 / 4.81 ms |
| `tuic` | **695.5 MB/s (632–712)** | 545.3 MB/s (540–593) | +27.5% | **672.8 MB/s (665–685)** | 489.3 MB/s (484–518) | +37.5% | 2.44 / 3.21 ms |
| `naive` | **1661.0 MB/s (1370–1862)** | 872.1 MB/s (849–895) | +90.5% | **1760.3 MB/s (1710–1882)** | 957.6 MB/s (933–1019) | +83.8% | 2.83 / 4.43 ms |
| `http` | **5181.9 MB/s (4790–5865)** | 4651.5 MB/s (4555–5227) | +11.4% | **5905.8 MB/s (5520–6102)** | 5768.3 MB/s (5191–5992) | +2.4% | 2.37 / 2.52 ms |
| `socks` | **4601.2 MB/s (4401–5216)** | 4553.0 MB/s (3860–5209) | +1.1% | **5779.8 MB/s (5578–6082)** | 5701.9 MB/s (5596–5766) | +1.4% | 2.36 / 2.79 ms |
| `shadowtls` | **2520.4 MB/s (2265–2674)** | 577.7 MB/s (502–613) | +336.3% | **3155.0 MB/s (2968–3235)** | 805.7 MB/s (784–848) | +291.6% | 2.35 / 21.72 ms |
| `shadowtls-ss2022` | **2181.0 MB/s (1673–2238)** | 717.6 MB/s (669–755) | +203.9% | **2668.8 MB/s (2580–2744)** | 958.6 MB/s (890–1001) | +178.4% | 2.38 / 19.48 ms |
| `shadowtls-snell-v6` | **2076.1 MB/s (1950–2250)** | 607.8 MB/s (545–649) | +241.6% | **2806.9 MB/s (2471–2881)** | 846.4 MB/s (801–866) | +231.6% | 2.46 / 21.01 ms |
| `shadowtls-vless-plain` | **4942.7 MB/s (4175–5350)** | 868.0 MB/s (700–888) | +469.4% | **5850.6 MB/s (5416–6040)** | 1159.3 MB/s (1110–1249) | +404.7% | 2.20 / 21.27 ms |
| `shadowtls-vmess` | **1845.1 MB/s (1701–2083)** | 563.4 MB/s (492–620) | +227.5% | **2527.1 MB/s (2444–2584)** | 835.7 MB/s (767–841) | +202.4% | 2.47 / 22.29 ms |
| `shadowtls-trojan` | **2607.0 MB/s (2342–2703)** | 679.1 MB/s (539–706) | +283.9% | **3050.3 MB/s (2959–3225)** | 912.7 MB/s (886–972) | +234.2% | 5.71 / 30.25 ms |
| `trusttunnel-h2` | **1711.4 MB/s (1587–1760)** | - | - | **2313.2 MB/s (2232–2360)** | - | - | 2.43 / - ms |
| `trusttunnel-h3` | **688.5 MB/s (612–775)** | - | - | **1139.2 MB/s (1091–1146)** | - | - | 2.60 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2362.0 MB/s (2233–2491) | 1583.8 MB/s (1403–1594) | +49.1% | 3080.7 MB/s (2802–3212) | 2543.6 MB/s (2427–2584) | +21.1% |
| `ss-chacha20` | 1155.4 MB/s (955–1335) | 929.8 MB/s (861–1034) | +24.3% | 1557.9 MB/s (1322–1661) | 1514.9 MB/s (1459–1541) | +2.8% |
| `ss-2022` | 1809.1 MB/s (1722–1931) | 1863.9 MB/s (1745–2025) | -2.9% | 2670.4 MB/s (2620–2775) | 2611.1 MB/s (2440–2738) | +2.3% |
| `ss-2022-multi` | 2138.9 MB/s (1787–2195) | N/A | N/A | 2639.6 MB/s (2377–2839) | N/A | N/A |
| `vless-plain` | 4833.8 MB/s (4364–5003) | 3884.8 MB/s (3645–4244) | +24.4% | 5611.0 MB/s (5466–6243) | 5499.5 MB/s (5149–5740) | +2.0% |
| `vless-tls-vision` | 2359.1 MB/s (1973–2521) | 1940.8 MB/s (1836–2233) | +21.6% | 2658.4 MB/s (2589–2743) | 2591.0 MB/s (2522–2764) | +2.6% |
| `vless-reality-vision` | 1919.9 MB/s (1839–2253) | 1476.8 MB/s (1367–1757) | +30.0% | 2731.1 MB/s (2557–2777) | 2198.3 MB/s (2145–2278) | +24.2% |
| `trojan-tls` | 2585.0 MB/s (2146–2704) | 1775.8 MB/s (1666–2019) | +45.6% | 2920.1 MB/s (2843–3190) | 2873.5 MB/s (2631–2922) | +1.6% |
| `hysteria2` | 864.0 MB/s (763–909) | 645.0 MB/s (575–653) | +34.0% | 834.9 MB/s (831–853) | 682.0 MB/s (669–702) | +22.4% |
| `snell-v6` | 1991.8 MB/s (1942–2011) | 1308.3 MB/s (1302–1325) | +52.2% | 2654.1 MB/s (2506–2820) | 2198.5 MB/s (2059–2237) | +20.7% |
| `vmess` | 1767.5 MB/s (1548–1788) | N/A | N/A | 2486.0 MB/s (2384–2568) | N/A | N/A |
| `anytls` | 2054.9 MB/s (1412–2183) | N/A | N/A | 2203.5 MB/s (1858–2420) | N/A | N/A |
| `tuic` | 695.5 MB/s (632–712) | N/A | N/A | 672.8 MB/s (665–685) | N/A | N/A |
| `naive` | 1661.0 MB/s (1370–1862) | N/A | N/A | 1760.3 MB/s (1710–1882) | N/A | N/A |
| `http` | 5181.9 MB/s (4790–5865) | N/A | N/A | 5905.8 MB/s (5520–6102) | N/A | N/A |
| `socks` | 4601.2 MB/s (4401–5216) | N/A | N/A | 5779.8 MB/s (5578–6082) | N/A | N/A |
| `shadowtls` | 2520.4 MB/s (2265–2674) | N/A | N/A | 3155.0 MB/s (2968–3235) | N/A | N/A |
| `shadowtls-ss2022` | 2181.0 MB/s (1673–2238) | N/A | N/A | 2668.8 MB/s (2580–2744) | N/A | N/A |
| `shadowtls-snell-v6` | 2076.1 MB/s (1950–2250) | N/A | N/A | 2806.9 MB/s (2471–2881) | N/A | N/A |
| `shadowtls-vless-plain` | 4942.7 MB/s (4175–5350) | N/A | N/A | 5850.6 MB/s (5416–6040) | N/A | N/A |
| `shadowtls-vmess` | 1845.1 MB/s (1701–2083) | N/A | N/A | 2527.1 MB/s (2444–2584) | N/A | N/A |
| `shadowtls-trojan` | 2607.0 MB/s (2342–2703) | N/A | N/A | 3050.3 MB/s (2959–3225) | N/A | N/A |
| `trusttunnel-h2` | 1711.4 MB/s (1587–1760) | N/A | N/A | 2313.2 MB/s (2232–2360) | N/A | N/A |
| `trusttunnel-h3` | 688.5 MB/s (612–775) | N/A | N/A | 1139.2 MB/s (1091–1146) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1711.4 MB/s (1587–1760) | 813.8 MB/s (790–854) | +110.3% | 2313.2 MB/s (2232–2360) | 979.9 MB/s (972–998) | +136.1% | 2.43 / 2.76 ms | 0.531 / 1.969 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2362.0 MB/s (2233–2491) | 1862.3 MB/s (1716–2240) | +26.8% | 3080.7 MB/s (2802–3212) | 2918.5 MB/s (2723–2982) | +5.6% | 2.41 / 2.89 ms |
| `ss-chacha20` | 1155.4 MB/s (955–1335) | 1165.4 MB/s (1082–1241) | -0.9% | 1557.9 MB/s (1322–1661) | 1455.6 MB/s (1408–1565) | +7.0% | 2.17 / 2.24 ms |
| `ss-2022` | 1809.1 MB/s (1722–1931) | 2123.3 MB/s (2077–2402) | -14.8% | 2670.4 MB/s (2620–2775) | 3060.9 MB/s (2948–3083) | -12.8% | 2.24 / 2.11 ms |
| `ss-2022-multi` | 2138.9 MB/s (1787–2195) | 2344.3 MB/s (2117–2428) | -8.8% | 2639.6 MB/s (2377–2839) | 3091.9 MB/s (2936–3203) | -14.6% | 2.32 / 2.45 ms |
| `vless-plain` | 4833.8 MB/s (4364–5003) | 3144.6 MB/s (2729–3193) | +53.7% | 5611.0 MB/s (5466–6243) | 3669.2 MB/s (3605–3967) | +52.9% | 2.17 / 2.34 ms |
| `vless-tls-vision` | 2359.1 MB/s (1973–2521) | 1721.0 MB/s (1599–2179) | +37.1% | 2658.4 MB/s (2589–2743) | 2522.7 MB/s (2464–2665) | +5.4% | 6.30 / 3.74 ms |
| `vless-reality-vision` | 1919.9 MB/s (1839–2253) | N/A | N/A | 2731.1 MB/s (2557–2777) | N/A | N/A | 7.17 / N/A ms |
| `trojan-tls` | 2585.0 MB/s (2146–2704) | 2204.9 MB/s (2024–2300) | +17.2% | 2920.1 MB/s (2843–3190) | 2714.4 MB/s (2660–2825) | +7.6% | 4.82 / 4.04 ms |
| `hysteria2` | 864.0 MB/s (763–909) | 796.7 MB/s (729–909) | +8.4% | 834.9 MB/s (831–853) | 807.5 MB/s (789–839) | +3.4% | 2.16 / 2.89 ms |
| `snell-v6` | 1991.8 MB/s (1942–2011) | 1474.8 MB/s (1448–1564) | +35.1% | 2654.1 MB/s (2506–2820) | 2338.6 MB/s (2302–2395) | +13.5% | 2.75 / 2.67 ms |
| `vmess` | 1767.5 MB/s (1548–1788) | N/A | N/A | 2486.0 MB/s (2384–2568) | N/A | N/A | 2.36 / N/A ms |
| `anytls` | 2054.9 MB/s (1412–2183) | N/A | N/A | 2203.5 MB/s (1858–2420) | N/A | N/A | 2.09 / N/A ms |
| `tuic` | 695.5 MB/s (632–712) | N/A | N/A | 672.8 MB/s (665–685) | N/A | N/A | 2.44 / N/A ms |
| `naive` | 1661.0 MB/s (1370–1862) | N/A | N/A | 1760.3 MB/s (1710–1882) | N/A | N/A | 2.83 / N/A ms |
| `http` | 5181.9 MB/s (4790–5865) | N/A | N/A | 5905.8 MB/s (5520–6102) | N/A | N/A | 2.37 / N/A ms |
| `socks` | 4601.2 MB/s (4401–5216) | N/A | N/A | 5779.8 MB/s (5578–6082) | N/A | N/A | 2.36 / N/A ms |
| `shadowtls` | 2520.4 MB/s (2265–2674) | N/A | N/A | 3155.0 MB/s (2968–3235) | N/A | N/A | 2.35 / N/A ms |
| `shadowtls-ss2022` | 2181.0 MB/s (1673–2238) | N/A | N/A | 2668.8 MB/s (2580–2744) | N/A | N/A | 2.38 / N/A ms |
| `shadowtls-snell-v6` | 2076.1 MB/s (1950–2250) | N/A | N/A | 2806.9 MB/s (2471–2881) | N/A | N/A | 2.46 / N/A ms |
| `shadowtls-vless-plain` | 4942.7 MB/s (4175–5350) | N/A | N/A | 5850.6 MB/s (5416–6040) | N/A | N/A | 2.20 / N/A ms |
| `shadowtls-vmess` | 1845.1 MB/s (1701–2083) | N/A | N/A | 2527.1 MB/s (2444–2584) | N/A | N/A | 2.47 / N/A ms |
| `shadowtls-trojan` | 2607.0 MB/s (2342–2703) | N/A | N/A | 3050.3 MB/s (2959–3225) | N/A | N/A | 5.71 / N/A ms |
| `trusttunnel-h2` | 1711.4 MB/s (1587–1760) | N/A | N/A | 2313.2 MB/s (2232–2360) | N/A | N/A | 2.43 / N/A ms |
| `trusttunnel-h3` | 688.5 MB/s (612–775) | N/A | N/A | 1139.2 MB/s (1091–1146) | N/A | N/A | 2.60 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2362.0 MB/s (2233–2491) | 1222.7 MB/s (1143–1387) | +93.2% | 3080.7 MB/s (2802–3212) | 2118.5 MB/s (1701–2196) | +45.4% | 2.41 / 2.79 ms |
| `ss-chacha20` | 1155.4 MB/s (955–1335) | 984.3 MB/s (832–1037) | +17.4% | 1557.9 MB/s (1322–1661) | 1405.9 MB/s (1387–1496) | +10.8% | 2.17 / 2.74 ms |
| `ss-2022` | 1809.1 MB/s (1722–1931) | 1744.3 MB/s (1676–2062) | +3.7% | 2670.4 MB/s (2620–2775) | 2623.1 MB/s (2476–2682) | +1.8% | 2.24 / 2.73 ms |
| `ss-2022-multi` | 2138.9 MB/s (1787–2195) | 1834.9 MB/s (1794–2202) | +16.6% | 2639.6 MB/s (2377–2839) | 2752.7 MB/s (2638–2815) | -4.1% | 2.32 / 2.47 ms |
| `vless-plain` | 4833.8 MB/s (4364–5003) | 4476.3 MB/s (4237–4823) | +8.0% | 5611.0 MB/s (5466–6243) | 5083.7 MB/s (4297–5368) | +10.4% | 2.17 / 2.84 ms |
| `vless-tls-vision` | 2359.1 MB/s (1973–2521) | 1369.7 MB/s (1307–1450) | +72.2% | 2658.4 MB/s (2589–2743) | 2140.7 MB/s (2012–2281) | +24.2% | 6.30 / 7.50 ms |
| `vless-reality-vision` | 1919.9 MB/s (1839–2253) | N/A | N/A | 2731.1 MB/s (2557–2777) | N/A | N/A | 7.17 / N/A ms |
| `trojan-tls` | 2585.0 MB/s (2146–2704) | 1352.6 MB/s (1341–1415) | +91.1% | 2920.1 MB/s (2843–3190) | 2131.8 MB/s (1780–2252) | +37.0% | 4.82 / 5.72 ms |
| `hysteria2` | 864.0 MB/s (763–909) | 589.6 MB/s (564–621) | +46.5% | 834.9 MB/s (831–853) | 527.4 MB/s (525–544) | +58.3% | 2.16 / 2.57 ms |
| `snell-v6` | 1991.8 MB/s (1942–2011) | 1186.9 MB/s (1130–1372) | +67.8% | 2654.1 MB/s (2506–2820) | 1915.4 MB/s (1854–1977) | +38.6% | 2.75 / 4.43 ms |
| `vmess` | 1767.5 MB/s (1548–1788) | 1207.1 MB/s (1172–1284) | +46.4% | 2486.0 MB/s (2384–2568) | 2058.7 MB/s (1860–2191) | +20.8% | 2.36 / 3.62 ms |
| `anytls` | 2054.9 MB/s (1412–2183) | 1641.5 MB/s (1500–1769) | +25.2% | 2203.5 MB/s (1858–2420) | 2052.0 MB/s (1863–2085) | +7.4% | 2.09 / 5.08 ms |
| `tuic` | 695.5 MB/s (632–712) | 492.6 MB/s (473–508) | +41.2% | 672.8 MB/s (665–685) | 471.9 MB/s (470–486) | +42.6% | 2.44 / 3.02 ms |
| `naive` | 1661.0 MB/s (1370–1862) | N/A | N/A | 1760.3 MB/s (1710–1882) | N/A | N/A | 2.83 / N/A ms |
| `http` | 5181.9 MB/s (4790–5865) | 4909.1 MB/s (4209–5207) | +5.6% | 5905.8 MB/s (5520–6102) | 5682.6 MB/s (4610–5807) | +3.9% | 2.37 / 2.77 ms |
| `socks` | 4601.2 MB/s (4401–5216) | 4294.5 MB/s (3978–4911) | +7.1% | 5779.8 MB/s (5578–6082) | 4666.3 MB/s (4438–5810) | +23.9% | 2.36 / 2.75 ms |
| `shadowtls` | 2520.4 MB/s (2265–2674) | 660.4 MB/s (627–687) | +281.6% | 3155.0 MB/s (2968–3235) | 932.4 MB/s (913–937) | +238.4% | 2.35 / 19.35 ms |
| `shadowtls-ss2022` | 2181.0 MB/s (1673–2238) | 814.6 MB/s (783–855) | +167.7% | 2668.8 MB/s (2580–2744) | 1031.0 MB/s (988–1053) | +158.9% | 2.38 / 14.92 ms |
| `shadowtls-snell-v6` | 2076.1 MB/s (1950–2250) | 644.3 MB/s (625–707) | +222.2% | 2806.9 MB/s (2471–2881) | 892.6 MB/s (866–920) | +214.4% | 2.46 / 21.58 ms |
| `shadowtls-vless-plain` | 4942.7 MB/s (4175–5350) | 795.0 MB/s (722–849) | +521.8% | 5850.6 MB/s (5416–6040) | 1094.2 MB/s (1052–1159) | +434.7% | 2.20 / 18.92 ms |
| `shadowtls-vmess` | 1845.1 MB/s (1701–2083) | 685.4 MB/s (664–718) | +169.2% | 2527.1 MB/s (2444–2584) | 923.9 MB/s (900–957) | +173.5% | 2.47 / 20.61 ms |
| `shadowtls-trojan` | 2607.0 MB/s (2342–2703) | 658.2 MB/s (629–700) | +296.1% | 3050.3 MB/s (2959–3225) | 941.2 MB/s (918–950) | +224.1% | 5.71 / 25.44 ms |
| `trusttunnel-h2` | 1711.4 MB/s (1587–1760) | N/A | N/A | 2313.2 MB/s (2232–2360) | N/A | N/A | 2.43 / N/A ms |
| `trusttunnel-h3` | 688.5 MB/s (612–775) | N/A | N/A | 1139.2 MB/s (1091–1146) | N/A | N/A | 2.60 / N/A ms |
