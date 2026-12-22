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
| `ss-aes256` | **2356.6 MB/s (2152–2572)** | 1234.9 MB/s (1107–1273) | +90.8% | **3099.5 MB/s (2733–3132)** | 1799.4 MB/s (1675–1819) | +72.2% | 2.49 / 3.81 ms |
| `ss-chacha20` | **1089.2 MB/s (981–1255)** | 867.2 MB/s (724–953) | +25.6% | **1591.4 MB/s (1365–1609)** | 1235.9 MB/s (1160–1259) | +28.8% | 2.44 / 3.42 ms |
| `ss-2022` | **1796.9 MB/s (1786–1850)** | 1739.9 MB/s (1439–1969) | +3.3% | **2701.9 MB/s (2456–2715)** | 2201.4 MB/s (1922–2328) | +22.7% | 2.55 / 3.51 ms |
| `ss-2022-multi` | **2174.7 MB/s (1768–2224)** | 1815.1 MB/s (1612–1939) | +19.8% | **2697.8 MB/s (2532–2755)** | 2339.0 MB/s (2200–2372) | +15.3% | 2.47 / 3.34 ms |
| `vless-plain` | **4728.0 MB/s (4206–5112)** | 2826.5 MB/s (2644–3494) | +67.3% | **6101.7 MB/s (5333–6214)** | 3684.0 MB/s (3618–4187) | +65.6% | 2.31 / 2.95 ms |
| `vless-tls-vision` | **2233.0 MB/s (2059–2490)** | 1181.6 MB/s (1114–1319) | +89.0% | **2736.7 MB/s (2487–2909)** | 1683.9 MB/s (1635–1837) | +62.5% | 4.66 / 9.55 ms |
| `vless-reality-vision` | **2436.0 MB/s (1950–2497)** | 1251.3 MB/s (1106–1409) | +94.7% | **2732.1 MB/s (2650–2776)** | 1650.7 MB/s (1528–1722) | +65.5% | 5.69 / 19.37 ms |
| `trojan-tls` | **2293.0 MB/s (2173–2746)** | 1380.6 MB/s (1189–1442) | +66.1% | **3041.4 MB/s (2899–3141)** | 1876.8 MB/s (1854–1935) | +62.1% | 5.28 / 5.36 ms |
| `hysteria2` | **879.5 MB/s (789–919)** | 539.5 MB/s (528–561) | +63.0% | **839.8 MB/s (820–872)** | 476.6 MB/s (469–485) | +76.2% | 2.69 / 2.68 ms |
| `snell-v6` | **2030.2 MB/s (1929–2310)** | 946.9 MB/s (914–1062) | +114.4% | **2666.6 MB/s (2558–2735)** | 1592.5 MB/s (1540–1598) | +67.4% | 2.48 / 3.89 ms |
| `vmess` | **1765.7 MB/s (1572–1937)** | 1179.4 MB/s (1116–1249) | +49.7% | **2378.5 MB/s (2272–2574)** | 1774.4 MB/s (1672–1890) | +34.1% | 2.44 / 3.43 ms |
| `anytls` | **1449.7 MB/s (1126–1762)** | 1363.9 MB/s (1294–1482) | +6.3% | **2208.7 MB/s (477–2319)** | 2073.6 MB/s (1910–2118) | +6.5% | 2.21 / 5.66 ms |
| `tuic` | **691.7 MB/s (605–718)** | 549.9 MB/s (523–573) | +25.8% | **676.0 MB/s (612–693)** | 487.6 MB/s (464–493) | +38.6% | 2.04 / 2.53 ms |
| `naive` | **1651.9 MB/s (1288–1702)** | 849.6 MB/s (819–891) | +94.4% | **1663.3 MB/s (1554–1805)** | 979.5 MB/s (877–1046) | +69.8% | 2.78 / 4.18 ms |
| `http` | **4726.8 MB/s (4354–5239)** | 4565.1 MB/s (4332–5028) | +3.5% | **5862.8 MB/s (5456–6042)** | 5759.7 MB/s (5318–6142) | +1.8% | 2.36 / 2.92 ms |
| `socks` | **4980.8 MB/s (4010–5224)** | 4336.5 MB/s (3535–4530) | +14.9% | **5809.1 MB/s (5405–5991)** | 5494.3 MB/s (4745–6109) | +5.7% | 2.77 / 3.53 ms |
| `shadowtls` | **879.6 MB/s (845–912)** | 595.8 MB/s (563–609) | +47.6% | **1123.7 MB/s (1100–1145)** | 809.9 MB/s (768–852) | +38.7% | 17.48 / 21.90 ms |
| `shadowtls-ss2022` | **751.1 MB/s (705–773)** | 708.9 MB/s (637–751) | +6.0% | **1025.1 MB/s (992–1044)** | 968.8 MB/s (892–1010) | +5.8% | 16.10 / 22.98 ms |
| `shadowtls-snell-v6` | **810.9 MB/s (776–888)** | 585.1 MB/s (551–637) | +38.6% | **1081.8 MB/s (996–1106)** | 877.4 MB/s (843–920) | +23.3% | 18.43 / 24.19 ms |
| `shadowtls-vless-plain` | **893.0 MB/s (779–907)** | 703.8 MB/s (689–821) | +26.9% | **1219.5 MB/s (1134–1243)** | 1205.8 MB/s (1121–1261) | +1.1% | 16.08 / 22.27 ms |
| `shadowtls-vmess` | **805.5 MB/s (744–858)** | 618.5 MB/s (583–635) | +30.2% | **1064.6 MB/s (1003–1099)** | 869.9 MB/s (824–877) | +22.4% | 18.06 / 20.87 ms |
| `shadowtls-trojan` | **857.9 MB/s (807–888)** | 671.7 MB/s (552–689) | +27.7% | **1126.7 MB/s (1056–1159)** | 904.8 MB/s (881–975) | +24.5% | 23.19 / 26.57 ms |
| `trusttunnel-h2` | **1614.0 MB/s (1550–1656)** | - | - | **2289.1 MB/s (2003–2379)** | - | - | 2.68 / - ms |
| `trusttunnel-h3` | **731.9 MB/s (658–744)** | - | - | **1105.5 MB/s (1080–1143)** | - | - | 2.43 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2356.6 MB/s (2152–2572) | 1302.2 MB/s (1279–1532) | +81.0% | 3099.5 MB/s (2733–3132) | 2655.7 MB/s (2460–2935) | +16.7% |
| `ss-chacha20` | 1089.2 MB/s (981–1255) | 918.2 MB/s (839–940) | +18.6% | 1591.4 MB/s (1365–1609) | 1519.2 MB/s (1489–1534) | +4.8% |
| `ss-2022` | 1796.9 MB/s (1786–1850) | 1643.1 MB/s (1616–1961) | +9.4% | 2701.9 MB/s (2456–2715) | 2537.0 MB/s (2454–2677) | +6.5% |
| `ss-2022-multi` | 2174.7 MB/s (1768–2224) | N/A | N/A | 2697.8 MB/s (2532–2755) | N/A | N/A |
| `vless-plain` | 4728.0 MB/s (4206–5112) | 3853.4 MB/s (3726–4370) | +22.7% | 6101.7 MB/s (5333–6214) | 5288.2 MB/s (4526–5790) | +15.4% |
| `vless-tls-vision` | 2233.0 MB/s (2059–2490) | 1743.0 MB/s (1585–1786) | +28.1% | 2736.7 MB/s (2487–2909) | 2484.0 MB/s (2402–2552) | +10.2% |
| `vless-reality-vision` | 2436.0 MB/s (1950–2497) | 1559.2 MB/s (1372–1685) | +56.2% | 2732.1 MB/s (2650–2776) | 2213.8 MB/s (2109–2276) | +23.4% |
| `trojan-tls` | 2293.0 MB/s (2173–2746) | 1874.4 MB/s (1571–2037) | +22.3% | 3041.4 MB/s (2899–3141) | 2669.6 MB/s (2421–2933) | +13.9% |
| `hysteria2` | 879.5 MB/s (789–919) | 628.8 MB/s (603–634) | +39.9% | 839.8 MB/s (820–872) | 673.4 MB/s (667–686) | +24.7% |
| `snell-v6` | 2030.2 MB/s (1929–2310) | 1293.5 MB/s (1250–1427) | +57.0% | 2666.6 MB/s (2558–2735) | 2227.6 MB/s (2055–2256) | +19.7% |
| `vmess` | 1765.7 MB/s (1572–1937) | N/A | N/A | 2378.5 MB/s (2272–2574) | N/A | N/A |
| `anytls` | 1449.7 MB/s (1126–1762) | N/A | N/A | 2208.7 MB/s (477–2319) | N/A | N/A |
| `tuic` | 691.7 MB/s (605–718) | N/A | N/A | 676.0 MB/s (612–693) | N/A | N/A |
| `naive` | 1651.9 MB/s (1288–1702) | N/A | N/A | 1663.3 MB/s (1554–1805) | N/A | N/A |
| `http` | 4726.8 MB/s (4354–5239) | N/A | N/A | 5862.8 MB/s (5456–6042) | N/A | N/A |
| `socks` | 4980.8 MB/s (4010–5224) | N/A | N/A | 5809.1 MB/s (5405–5991) | N/A | N/A |
| `shadowtls` | 879.6 MB/s (845–912) | N/A | N/A | 1123.7 MB/s (1100–1145) | N/A | N/A |
| `shadowtls-ss2022` | 751.1 MB/s (705–773) | N/A | N/A | 1025.1 MB/s (992–1044) | N/A | N/A |
| `shadowtls-snell-v6` | 810.9 MB/s (776–888) | N/A | N/A | 1081.8 MB/s (996–1106) | N/A | N/A |
| `shadowtls-vless-plain` | 893.0 MB/s (779–907) | N/A | N/A | 1219.5 MB/s (1134–1243) | N/A | N/A |
| `shadowtls-vmess` | 805.5 MB/s (744–858) | N/A | N/A | 1064.6 MB/s (1003–1099) | N/A | N/A |
| `shadowtls-trojan` | 857.9 MB/s (807–888) | N/A | N/A | 1126.7 MB/s (1056–1159) | N/A | N/A |
| `trusttunnel-h2` | 1614.0 MB/s (1550–1656) | N/A | N/A | 2289.1 MB/s (2003–2379) | N/A | N/A |
| `trusttunnel-h3` | 731.9 MB/s (658–744) | N/A | N/A | 1105.5 MB/s (1080–1143) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1614.0 MB/s (1550–1656) | 784.5 MB/s (738–834) | +105.7% | 2289.1 MB/s (2003–2379) | 964.6 MB/s (927–1000) | +137.3% | 2.68 / 2.59 ms | 0.531 / 2.062 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2356.6 MB/s (2152–2572) | 1636.6 MB/s (1601–1832) | +44.0% | 3099.5 MB/s (2733–3132) | 2793.3 MB/s (2621–2823) | +11.0% | 2.49 / 2.36 ms |
| `ss-chacha20` | 1089.2 MB/s (981–1255) | 1258.3 MB/s (1187–1266) | -13.4% | 1591.4 MB/s (1365–1609) | 1429.6 MB/s (1381–1511) | +11.3% | 2.44 / 2.21 ms |
| `ss-2022` | 1796.9 MB/s (1786–1850) | 2116.7 MB/s (1991–2524) | -15.1% | 2701.9 MB/s (2456–2715) | 3006.7 MB/s (2876–3124) | -10.1% | 2.55 / 2.41 ms |
| `ss-2022-multi` | 2174.7 MB/s (1768–2224) | 2118.3 MB/s (1978–2742) | +2.7% | 2697.8 MB/s (2532–2755) | 3078.0 MB/s (2884–3200) | -12.4% | 2.47 / 2.36 ms |
| `vless-plain` | 4728.0 MB/s (4206–5112) | 2630.3 MB/s (2118–3204) | +79.7% | 6101.7 MB/s (5333–6214) | 4215.1 MB/s (3962–4436) | +44.8% | 2.31 / 2.21 ms |
| `vless-tls-vision` | 2233.0 MB/s (2059–2490) | 1845.7 MB/s (1690–1950) | +21.0% | 2736.7 MB/s (2487–2909) | 2632.2 MB/s (2293–2650) | +4.0% | 4.66 / 5.10 ms |
| `vless-reality-vision` | 2436.0 MB/s (1950–2497) | N/A | N/A | 2732.1 MB/s (2650–2776) | N/A | N/A | 5.69 / N/A ms |
| `trojan-tls` | 2293.0 MB/s (2173–2746) | 2100.9 MB/s (2007–2390) | +9.1% | 3041.4 MB/s (2899–3141) | 2629.1 MB/s (2549–2695) | +15.7% | 5.28 / 4.59 ms |
| `hysteria2` | 879.5 MB/s (789–919) | 805.0 MB/s (726–881) | +9.3% | 839.8 MB/s (820–872) | 840.7 MB/s (830–867) | -0.1% | 2.69 / 2.44 ms |
| `snell-v6` | 2030.2 MB/s (1929–2310) | 1552.7 MB/s (1400–2273) | +30.8% | 2666.6 MB/s (2558–2735) | 2483.6 MB/s (2452–2599) | +7.4% | 2.48 / 2.98 ms |
| `vmess` | 1765.7 MB/s (1572–1937) | N/A | N/A | 2378.5 MB/s (2272–2574) | N/A | N/A | 2.44 / N/A ms |
| `anytls` | 1449.7 MB/s (1126–1762) | N/A | N/A | 2208.7 MB/s (477–2319) | N/A | N/A | 2.21 / N/A ms |
| `tuic` | 691.7 MB/s (605–718) | N/A | N/A | 676.0 MB/s (612–693) | N/A | N/A | 2.04 / N/A ms |
| `naive` | 1651.9 MB/s (1288–1702) | N/A | N/A | 1663.3 MB/s (1554–1805) | N/A | N/A | 2.78 / N/A ms |
| `http` | 4726.8 MB/s (4354–5239) | N/A | N/A | 5862.8 MB/s (5456–6042) | N/A | N/A | 2.36 / N/A ms |
| `socks` | 4980.8 MB/s (4010–5224) | N/A | N/A | 5809.1 MB/s (5405–5991) | N/A | N/A | 2.77 / N/A ms |
| `shadowtls` | 879.6 MB/s (845–912) | N/A | N/A | 1123.7 MB/s (1100–1145) | N/A | N/A | 17.48 / N/A ms |
| `shadowtls-ss2022` | 751.1 MB/s (705–773) | N/A | N/A | 1025.1 MB/s (992–1044) | N/A | N/A | 16.10 / N/A ms |
| `shadowtls-snell-v6` | 810.9 MB/s (776–888) | N/A | N/A | 1081.8 MB/s (996–1106) | N/A | N/A | 18.43 / N/A ms |
| `shadowtls-vless-plain` | 893.0 MB/s (779–907) | N/A | N/A | 1219.5 MB/s (1134–1243) | N/A | N/A | 16.08 / N/A ms |
| `shadowtls-vmess` | 805.5 MB/s (744–858) | N/A | N/A | 1064.6 MB/s (1003–1099) | N/A | N/A | 18.06 / N/A ms |
| `shadowtls-trojan` | 857.9 MB/s (807–888) | N/A | N/A | 1126.7 MB/s (1056–1159) | N/A | N/A | 23.19 / N/A ms |
| `trusttunnel-h2` | 1614.0 MB/s (1550–1656) | N/A | N/A | 2289.1 MB/s (2003–2379) | N/A | N/A | 2.68 / N/A ms |
| `trusttunnel-h3` | 731.9 MB/s (658–744) | N/A | N/A | 1105.5 MB/s (1080–1143) | N/A | N/A | 2.43 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2356.6 MB/s (2152–2572) | 1239.0 MB/s (1170–1386) | +90.2% | 3099.5 MB/s (2733–3132) | 2143.0 MB/s (2011–2255) | +44.6% | 2.49 / 3.10 ms |
| `ss-chacha20` | 1089.2 MB/s (981–1255) | 933.7 MB/s (910–1053) | +16.6% | 1591.4 MB/s (1365–1609) | 1387.5 MB/s (1333–1426) | +14.7% | 2.44 / 2.70 ms |
| `ss-2022` | 1796.9 MB/s (1786–1850) | 1741.5 MB/s (1597–2208) | +3.2% | 2701.9 MB/s (2456–2715) | 2694.0 MB/s (2403–2828) | +0.3% | 2.55 / 3.08 ms |
| `ss-2022-multi` | 2174.7 MB/s (1768–2224) | 1637.4 MB/s (1623–1789) | +32.8% | 2697.8 MB/s (2532–2755) | 2716.9 MB/s (2525–2803) | -0.7% | 2.47 / 2.33 ms |
| `vless-plain` | 4728.0 MB/s (4206–5112) | 4780.6 MB/s (3952–5049) | -1.1% | 6101.7 MB/s (5333–6214) | 5988.9 MB/s (5438–6366) | +1.9% | 2.31 / 3.08 ms |
| `vless-tls-vision` | 2233.0 MB/s (2059–2490) | 1352.6 MB/s (1306–1366) | +65.1% | 2736.7 MB/s (2487–2909) | 2105.0 MB/s (1848–2240) | +30.0% | 4.66 / 9.75 ms |
| `vless-reality-vision` | 2436.0 MB/s (1950–2497) | 1359.5 MB/s (1271–1394) | +79.2% | 2732.1 MB/s (2650–2776) | 2125.8 MB/s (1964–2251) | +28.5% | 5.69 / 11.61 ms |
| `trojan-tls` | 2293.0 MB/s (2173–2746) | 1440.7 MB/s (1332–1471) | +59.2% | 3041.4 MB/s (2899–3141) | 2183.8 MB/s (2174–2223) | +39.3% | 5.28 / 10.68 ms |
| `hysteria2` | 879.5 MB/s (789–919) | 597.1 MB/s (547–627) | +47.3% | 839.8 MB/s (820–872) | 524.5 MB/s (524–530) | +60.1% | 2.69 / 3.35 ms |
| `snell-v6` | 2030.2 MB/s (1929–2310) | 1193.0 MB/s (1151–1423) | +70.2% | 2666.6 MB/s (2558–2735) | 1976.4 MB/s (1811–2003) | +34.9% | 2.48 / 4.60 ms |
| `vmess` | 1765.7 MB/s (1572–1937) | 1190.6 MB/s (1159–1316) | +48.3% | 2378.5 MB/s (2272–2574) | 2055.4 MB/s (1992–2161) | +15.7% | 2.44 / 3.61 ms |
| `anytls` | 1449.7 MB/s (1126–1762) | 1520.9 MB/s (1442–1824) | -4.7% | 2208.7 MB/s (477–2319) | 2136.3 MB/s (1866–2200) | +3.4% | 2.21 / 5.27 ms |
| `tuic` | 691.7 MB/s (605–718) | 489.8 MB/s (459–503) | +41.2% | 676.0 MB/s (612–693) | 467.8 MB/s (466–473) | +44.5% | 2.04 / 2.85 ms |
| `naive` | 1651.9 MB/s (1288–1702) | 999.1 MB/s (884–1072) | +65.3% | 1663.3 MB/s (1554–1805) | 1010.4 MB/s (979–1073) | +64.6% | 2.78 / 4.62 ms |
| `http` | 4726.8 MB/s (4354–5239) | 4461.6 MB/s (4440–4855) | +5.9% | 5862.8 MB/s (5456–6042) | 5627.6 MB/s (5276–5737) | +4.2% | 2.36 / 3.05 ms |
| `socks` | 4980.8 MB/s (4010–5224) | 1719.1 MB/s (1677–1781) | +189.7% | 5809.1 MB/s (5405–5991) | 4171.6 MB/s (3811–4482) | +39.3% | 2.77 / 3.13 ms |
| `shadowtls` | 879.6 MB/s (845–912) | 658.1 MB/s (642–758) | +33.7% | 1123.7 MB/s (1100–1145) | 988.4 MB/s (957–997) | +13.7% | 17.48 / 19.14 ms |
| `shadowtls-ss2022` | 751.1 MB/s (705–773) | 844.5 MB/s (737–872) | -11.1% | 1025.1 MB/s (992–1044) | 1072.8 MB/s (1046–1087) | -4.5% | 16.10 / 19.40 ms |
| `shadowtls-snell-v6` | 810.9 MB/s (776–888) | 686.1 MB/s (618–689) | +18.2% | 1081.8 MB/s (996–1106) | 930.0 MB/s (904–956) | +16.3% | 18.43 / 18.02 ms |
| `shadowtls-vless-plain` | 893.0 MB/s (779–907) | 784.2 MB/s (745–885) | +13.9% | 1219.5 MB/s (1134–1243) | 1116.3 MB/s (1093–1173) | +9.3% | 16.08 / 18.04 ms |
| `shadowtls-vmess` | 805.5 MB/s (744–858) | 686.6 MB/s (670–724) | +17.3% | 1064.6 MB/s (1003–1099) | 954.0 MB/s (934–964) | +11.6% | 18.06 / 19.10 ms |
| `shadowtls-trojan` | 857.9 MB/s (807–888) | 656.0 MB/s (651–731) | +30.8% | 1126.7 MB/s (1056–1159) | 986.4 MB/s (938–1001) | +14.2% | 23.19 / 25.42 ms |
| `trusttunnel-h2` | 1614.0 MB/s (1550–1656) | N/A | N/A | 2289.1 MB/s (2003–2379) | N/A | N/A | 2.68 / N/A ms |
| `trusttunnel-h3` | 731.9 MB/s (658–744) | N/A | N/A | 1105.5 MB/s (1080–1143) | N/A | N/A | 2.43 / N/A ms |
