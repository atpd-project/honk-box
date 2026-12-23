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
| `ss-aes256` | **2058.2 MB/s (1747–2095)** | 577.8 MB/s (554–592) | +256.2% | **2452.9 MB/s (2220–2653)** | 1073.4 MB/s (1023–1112) | +128.5% | 3.41 / 4.67 ms |
| `ss-chacha20` | **1241.1 MB/s (1228–1275)** | 551.0 MB/s (521–568) | +125.2% | **1551.6 MB/s (1353–1643)** | 902.7 MB/s (838–974) | +71.9% | 2.85 / 3.83 ms |
| `ss-2022` | **2283.5 MB/s (1904–2388)** | 1244.2 MB/s (1135–1319) | +83.5% | **2768.5 MB/s (2684–2849)** | 1733.5 MB/s (1641–1808) | +59.7% | 3.11 / 4.42 ms |
| `ss-2022-multi` | **2186.8 MB/s (1945–2328)** | 1266.5 MB/s (1084–1303) | +72.7% | **2849.6 MB/s (2717–2933)** | 1700.5 MB/s (1575–1823) | +67.6% | 3.90 / 4.83 ms |
| `vless-plain` | **4052.6 MB/s (3909–4115)** | 2728.2 MB/s (2513–2751) | +48.5% | **4994.7 MB/s (4492–5032)** | 3460.1 MB/s (3315–3767) | +44.4% | 3.27 / 3.32 ms |
| `vless-tls-vision` | **2148.1 MB/s (2059–2258)** | 716.0 MB/s (681–738) | +200.0% | **2637.3 MB/s (2428–2744)** | 1145.1 MB/s (1132–1205) | +130.3% | 6.10 / 14.77 ms |
| `vless-reality-vision` | **1750.3 MB/s (1685–1868)** | 694.5 MB/s (671–743) | +152.0% | **2457.7 MB/s (2425–2516)** | 1102.4 MB/s (953–1106) | +122.9% | 9.95 / 23.38 ms |
| `trojan-tls` | **2053.4 MB/s (1892–2127)** | 745.4 MB/s (723–785) | +175.5% | **2675.5 MB/s (2472–2754)** | 1127.6 MB/s (1080–1237) | +137.3% | 6.82 / 11.56 ms |
| `hysteria2` | **169.2 MB/s (166–169)** | 402.3 MB/s (386–413) | -57.9% | **169.0 MB/s (169–169)** | 380.8 MB/s (360–388) | -55.6% | 3.40 / 4.15 ms |
| `snell-v6` | **1622.8 MB/s (1606–1726)** | 494.8 MB/s (482–508) | +228.0% | **2317.8 MB/s (2172–2393)** | 910.8 MB/s (872–938) | +154.5% | 4.18 / 5.96 ms |
| `vmess` | **1268.8 MB/s (1189–1424)** | 628.5 MB/s (589–653) | +101.9% | **1923.6 MB/s (1852–1950)** | 1135.9 MB/s (1045–1164) | +69.3% | 3.66 / 10.14 ms |
| `anytls` | **1483.5 MB/s (954–1660)** | 956.3 MB/s (806–1006) | +55.1% | **1978.3 MB/s (1783–2060)** | 1342.8 MB/s (1239–1415) | +47.3% | 3.93 / 8.45 ms |
| `tuic` | **398.0 MB/s (380–426)** | 412.6 MB/s (372–435) | -3.6% | **437.6 MB/s (414–482)** | 401.2 MB/s (394–404) | +9.1% | 3.26 / 4.31 ms |
| `naive` | **1220.2 MB/s (1004–1294)** | 463.3 MB/s (455–471) | +163.4% | **1129.3 MB/s (991–1214)** | 571.4 MB/s (561–585) | +97.7% | 3.23 / 5.55 ms |
| `http` | **4244.2 MB/s (3117–4500)** | 4292.4 MB/s (4034–4300) | -1.1% | **5090.9 MB/s (5008–5182)** | 4861.0 MB/s (4798–5076) | +4.7% | 3.14 / 4.79 ms |
| `socks` | **4371.0 MB/s (4203–4535)** | 4215.9 MB/s (3934–4391) | +3.7% | **5172.1 MB/s (4859–5277)** | 4730.1 MB/s (4692–4789) | +9.3% | 3.43 / 4.34 ms |
| `shadowtls` | **673.7 MB/s (651–685)** | 335.4 MB/s (330–374) | +100.9% | **1069.3 MB/s (1025–1103)** | 566.3 MB/s (530–581) | +88.8% | 20.42 / 23.90 ms |
| `shadowtls-ss2022` | **662.9 MB/s (654–675)** | 474.2 MB/s (452–486) | +39.8% | **1064.9 MB/s (1049–1110)** | 768.2 MB/s (737–826) | +38.6% | 21.30 / 25.52 ms |
| `shadowtls-snell-v6` | **640.2 MB/s (630–678)** | 392.2 MB/s (366–395) | +63.3% | **1018.0 MB/s (985–1058)** | 634.5 MB/s (624–697) | +60.4% | 21.48 / 25.58 ms |
| `shadowtls-vless-plain` | **615.5 MB/s (607–629)** | 580.1 MB/s (567–604) | +6.1% | **1027.9 MB/s (995–1086)** | 1037.1 MB/s (990–1073) | -0.9% | 20.94 / 24.31 ms |
| `shadowtls-vmess` | **672.4 MB/s (650–770)** | 384.8 MB/s (369–397) | +74.7% | **1017.3 MB/s (986–1029)** | 617.3 MB/s (607–635) | +64.8% | 20.77 / 25.03 ms |
| `shadowtls-trojan` | **636.9 MB/s (630–653)** | 436.2 MB/s (403–459) | +46.0% | **1056.3 MB/s (1015–1103)** | 688.9 MB/s (669–738) | +53.3% | 26.79 / 32.56 ms |
| `trusttunnel-h2` | **1096.5 MB/s (1063–1182)** | - | - | **1740.8 MB/s (1715–1813)** | - | - | 2.89 / - ms |
| `trusttunnel-h3` | **458.9 MB/s (403–500)** | - | - | **833.2 MB/s (783–857)** | - | - | 2.99 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2058.2 MB/s (1747–2095) | 958.5 MB/s (934–1021) | +114.7% | 2452.9 MB/s (2220–2653) | 2002.6 MB/s (1871–2146) | +22.5% |
| `ss-chacha20` | 1241.1 MB/s (1228–1275) | 697.5 MB/s (674–740) | +77.9% | 1551.6 MB/s (1353–1643) | 1332.9 MB/s (1291–1376) | +16.4% |
| `ss-2022` | 2283.5 MB/s (1904–2388) | 1401.9 MB/s (1343–1420) | +62.9% | 2768.5 MB/s (2684–2849) | 2383.2 MB/s (2139–2555) | +16.2% |
| `ss-2022-multi` | 2186.8 MB/s (1945–2328) | N/A | N/A | 2849.6 MB/s (2717–2933) | N/A | N/A |
| `vless-plain` | 4052.6 MB/s (3909–4115) | 2722.3 MB/s (2445–2924) | +48.9% | 4994.7 MB/s (4492–5032) | 4053.5 MB/s (3851–4376) | +23.2% |
| `vless-tls-vision` | 2148.1 MB/s (2059–2258) | 1346.1 MB/s (1269–1442) | +59.6% | 2637.3 MB/s (2428–2744) | 2262.7 MB/s (2186–2378) | +16.6% |
| `vless-reality-vision` | 1750.3 MB/s (1685–1868) | 1160.8 MB/s (1115–1232) | +50.8% | 2457.7 MB/s (2425–2516) | 1905.2 MB/s (1798–1949) | +29.0% |
| `trojan-tls` | 2053.4 MB/s (1892–2127) | 1340.2 MB/s (1300–1387) | +53.2% | 2675.5 MB/s (2472–2754) | 2332.4 MB/s (2185–2469) | +14.7% |
| `hysteria2` | 169.2 MB/s (166–169) | 422.6 MB/s (397–444) | -60.0% | 169.0 MB/s (169–169) | 491.0 MB/s (476–496) | -65.6% |
| `snell-v6` | 1622.8 MB/s (1606–1726) | 1014.4 MB/s (967–1127) | +60.0% | 2317.8 MB/s (2172–2393) | 1910.8 MB/s (1815–2044) | +21.3% |
| `vmess` | 1268.8 MB/s (1189–1424) | N/A | N/A | 1923.6 MB/s (1852–1950) | N/A | N/A |
| `anytls` | 1483.5 MB/s (954–1660) | N/A | N/A | 1978.3 MB/s (1783–2060) | N/A | N/A |
| `tuic` | 398.0 MB/s (380–426) | N/A | N/A | 437.6 MB/s (414–482) | N/A | N/A |
| `naive` | 1220.2 MB/s (1004–1294) | N/A | N/A | 1129.3 MB/s (991–1214) | N/A | N/A |
| `http` | 4244.2 MB/s (3117–4500) | N/A | N/A | 5090.9 MB/s (5008–5182) | N/A | N/A |
| `socks` | 4371.0 MB/s (4203–4535) | N/A | N/A | 5172.1 MB/s (4859–5277) | N/A | N/A |
| `shadowtls` | 673.7 MB/s (651–685) | N/A | N/A | 1069.3 MB/s (1025–1103) | N/A | N/A |
| `shadowtls-ss2022` | 662.9 MB/s (654–675) | N/A | N/A | 1064.9 MB/s (1049–1110) | N/A | N/A |
| `shadowtls-snell-v6` | 640.2 MB/s (630–678) | N/A | N/A | 1018.0 MB/s (985–1058) | N/A | N/A |
| `shadowtls-vless-plain` | 615.5 MB/s (607–629) | N/A | N/A | 1027.9 MB/s (995–1086) | N/A | N/A |
| `shadowtls-vmess` | 672.4 MB/s (650–770) | N/A | N/A | 1017.3 MB/s (986–1029) | N/A | N/A |
| `shadowtls-trojan` | 636.9 MB/s (630–653) | N/A | N/A | 1056.3 MB/s (1015–1103) | N/A | N/A |
| `trusttunnel-h2` | 1096.5 MB/s (1063–1182) | N/A | N/A | 1740.8 MB/s (1715–1813) | N/A | N/A |
| `trusttunnel-h3` | 458.9 MB/s (403–500) | N/A | N/A | 833.2 MB/s (783–857) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1096.5 MB/s (1063–1182) | 487.9 MB/s (479–504) | +124.7% | 1740.8 MB/s (1715–1813) | 594.0 MB/s (573–598) | +193.1% | 2.89 / 3.81 ms | 0.594 / 3.219 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2058.2 MB/s (1747–2095) | 1340.8 MB/s (1308–1437) | +53.5% | 2452.9 MB/s (2220–2653) | 2139.3 MB/s (2087–2239) | +14.7% | 3.41 / 3.90 ms |
| `ss-chacha20` | 1241.1 MB/s (1228–1275) | 795.4 MB/s (752–809) | +56.0% | 1551.6 MB/s (1353–1643) | 1411.6 MB/s (1339–1485) | +9.9% | 2.85 / 3.56 ms |
| `ss-2022` | 2283.5 MB/s (1904–2388) | 1712.0 MB/s (1601–1912) | +33.4% | 2768.5 MB/s (2684–2849) | 2514.9 MB/s (2382–2709) | +10.1% | 3.11 / 4.05 ms |
| `ss-2022-multi` | 2186.8 MB/s (1945–2328) | 1674.9 MB/s (1416–1945) | +30.6% | 2849.6 MB/s (2717–2933) | 2574.7 MB/s (2327–2595) | +10.7% | 3.90 / 4.10 ms |
| `vless-plain` | 4052.6 MB/s (3909–4115) | 1941.3 MB/s (1928–1964) | +108.8% | 4994.7 MB/s (4492–5032) | 3306.8 MB/s (3225–3374) | +51.0% | 3.27 / 3.04 ms |
| `vless-tls-vision` | 2148.1 MB/s (2059–2258) | 1185.7 MB/s (1134–1292) | +81.2% | 2637.3 MB/s (2428–2744) | 2008.8 MB/s (1902–2088) | +31.3% | 6.10 / 7.07 ms |
| `vless-reality-vision` | 1750.3 MB/s (1685–1868) | N/A | N/A | 2457.7 MB/s (2425–2516) | N/A | N/A | 9.95 / N/A ms |
| `trojan-tls` | 2053.4 MB/s (1892–2127) | 1611.4 MB/s (1591–1684) | +27.4% | 2675.5 MB/s (2472–2754) | 2269.3 MB/s (2255–2391) | +17.9% | 6.82 / 7.41 ms |
| `hysteria2` | 169.2 MB/s (166–169) | 170.4 MB/s (170–172) | -0.7% | 169.0 MB/s (169–169) | 170.1 MB/s (170–170) | -0.7% | 3.40 / 3.60 ms |
| `snell-v6` | 1622.8 MB/s (1606–1726) | 1295.4 MB/s (1191–1389) | +25.3% | 2317.8 MB/s (2172–2393) | 1970.0 MB/s (1873–2117) | +17.7% | 4.18 / 3.77 ms |
| `vmess` | 1268.8 MB/s (1189–1424) | N/A | N/A | 1923.6 MB/s (1852–1950) | N/A | N/A | 3.66 / N/A ms |
| `anytls` | 1483.5 MB/s (954–1660) | N/A | N/A | 1978.3 MB/s (1783–2060) | N/A | N/A | 3.93 / N/A ms |
| `tuic` | 398.0 MB/s (380–426) | N/A | N/A | 437.6 MB/s (414–482) | N/A | N/A | 3.26 / N/A ms |
| `naive` | 1220.2 MB/s (1004–1294) | N/A | N/A | 1129.3 MB/s (991–1214) | N/A | N/A | 3.23 / N/A ms |
| `http` | 4244.2 MB/s (3117–4500) | N/A | N/A | 5090.9 MB/s (5008–5182) | N/A | N/A | 3.14 / N/A ms |
| `socks` | 4371.0 MB/s (4203–4535) | N/A | N/A | 5172.1 MB/s (4859–5277) | N/A | N/A | 3.43 / N/A ms |
| `shadowtls` | 673.7 MB/s (651–685) | N/A | N/A | 1069.3 MB/s (1025–1103) | N/A | N/A | 20.42 / N/A ms |
| `shadowtls-ss2022` | 662.9 MB/s (654–675) | N/A | N/A | 1064.9 MB/s (1049–1110) | N/A | N/A | 21.30 / N/A ms |
| `shadowtls-snell-v6` | 640.2 MB/s (630–678) | N/A | N/A | 1018.0 MB/s (985–1058) | N/A | N/A | 21.48 / N/A ms |
| `shadowtls-vless-plain` | 615.5 MB/s (607–629) | N/A | N/A | 1027.9 MB/s (995–1086) | N/A | N/A | 20.94 / N/A ms |
| `shadowtls-vmess` | 672.4 MB/s (650–770) | N/A | N/A | 1017.3 MB/s (986–1029) | N/A | N/A | 20.77 / N/A ms |
| `shadowtls-trojan` | 636.9 MB/s (630–653) | N/A | N/A | 1056.3 MB/s (1015–1103) | N/A | N/A | 26.79 / N/A ms |
| `trusttunnel-h2` | 1096.5 MB/s (1063–1182) | N/A | N/A | 1740.8 MB/s (1715–1813) | N/A | N/A | 2.89 / N/A ms |
| `trusttunnel-h3` | 458.9 MB/s (403–500) | N/A | N/A | 833.2 MB/s (783–857) | N/A | N/A | 2.99 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2058.2 MB/s (1747–2095) | 664.7 MB/s (661–689) | +209.7% | 2452.9 MB/s (2220–2653) | 1403.0 MB/s (1322–1434) | +74.8% | 3.41 / 3.95 ms |
| `ss-chacha20` | 1241.1 MB/s (1228–1275) | 582.7 MB/s (580–627) | +113.0% | 1551.6 MB/s (1353–1643) | 1079.8 MB/s (966–1094) | +43.7% | 2.85 / 3.88 ms |
| `ss-2022` | 2283.5 MB/s (1904–2388) | 1188.8 MB/s (1024–1236) | +92.1% | 2768.5 MB/s (2684–2849) | 1784.3 MB/s (1548–2092) | +55.2% | 3.11 / 3.58 ms |
| `ss-2022-multi` | 2186.8 MB/s (1945–2328) | 1258.7 MB/s (1190–1346) | +73.7% | 2849.6 MB/s (2717–2933) | 1993.0 MB/s (1774–2097) | +43.0% | 3.90 / 3.74 ms |
| `vless-plain` | 4052.6 MB/s (3909–4115) | 4272.3 MB/s (4114–4322) | -5.1% | 4994.7 MB/s (4492–5032) | 4829.3 MB/s (4452–5215) | +3.4% | 3.27 / 4.04 ms |
| `vless-tls-vision` | 2148.1 MB/s (2059–2258) | 759.7 MB/s (714–768) | +182.8% | 2637.3 MB/s (2428–2744) | 1328.5 MB/s (1153–1385) | +98.5% | 6.10 / 12.13 ms |
| `vless-reality-vision` | 1750.3 MB/s (1685–1868) | 750.4 MB/s (725–761) | +133.2% | 2457.7 MB/s (2425–2516) | 1387.5 MB/s (1187–1388) | +77.1% | 9.95 / 14.63 ms |
| `trojan-tls` | 2053.4 MB/s (1892–2127) | 732.3 MB/s (703–763) | +180.4% | 2675.5 MB/s (2472–2754) | 1466.2 MB/s (1425–1548) | +82.5% | 6.82 / 9.68 ms |
| `hysteria2` | 169.2 MB/s (166–169) | 170.4 MB/s (170–171) | -0.7% | 169.0 MB/s (169–169) | 169.4 MB/s (169–170) | -0.2% | 3.40 / 4.08 ms |
| `snell-v6` | 1622.8 MB/s (1606–1726) | 605.3 MB/s (565–659) | +168.1% | 2317.8 MB/s (2172–2393) | 1279.2 MB/s (1087–1330) | +81.2% | 4.18 / 4.33 ms |
| `vmess` | 1268.8 MB/s (1189–1424) | 634.0 MB/s (599–737) | +100.1% | 1923.6 MB/s (1852–1950) | 1271.2 MB/s (1262–1367) | +51.3% | 3.66 / 5.12 ms |
| `anytls` | 1483.5 MB/s (954–1660) | 1259.4 MB/s (1116–1322) | +17.8% | 1978.3 MB/s (1783–2060) | 1637.0 MB/s (1594–1727) | +20.8% | 3.93 / 6.80 ms |
| `tuic` | 398.0 MB/s (380–426) | 318.5 MB/s (313–348) | +24.9% | 437.6 MB/s (414–482) | 333.1 MB/s (315–340) | +31.4% | 3.26 / 3.21 ms |
| `naive` | 1220.2 MB/s (1004–1294) | 716.2 MB/s (689–785) | +70.4% | 1129.3 MB/s (991–1214) | 781.0 MB/s (542–813) | +44.6% | 3.23 / 5.49 ms |
| `http` | 4244.2 MB/s (3117–4500) | 4073.7 MB/s (3877–4231) | +4.2% | 5090.9 MB/s (5008–5182) | 4900.3 MB/s (4788–4956) | +3.9% | 3.14 / 4.33 ms |
| `socks` | 4371.0 MB/s (4203–4535) | 2573.2 MB/s (2133–4178) | +69.9% | 5172.1 MB/s (4859–5277) | 2697.2 MB/s (2265–2825) | +91.8% | 3.43 / 3.84 ms |
| `shadowtls` | 673.7 MB/s (651–685) | 478.3 MB/s (476–480) | +40.8% | 1069.3 MB/s (1025–1103) | 785.2 MB/s (687–827) | +36.2% | 20.42 / 25.15 ms |
| `shadowtls-ss2022` | 662.9 MB/s (654–675) | 605.2 MB/s (586–628) | +9.5% | 1064.9 MB/s (1049–1110) | 928.9 MB/s (878–940) | +14.6% | 21.30 / 22.59 ms |
| `shadowtls-snell-v6` | 640.2 MB/s (630–678) | 467.5 MB/s (459–472) | +36.9% | 1018.0 MB/s (985–1058) | 763.1 MB/s (737–770) | +33.4% | 21.48 / 26.48 ms |
| `shadowtls-vless-plain` | 615.5 MB/s (607–629) | 566.5 MB/s (549–572) | +8.7% | 1027.9 MB/s (995–1086) | 939.7 MB/s (879–943) | +9.4% | 20.94 / 22.32 ms |
| `shadowtls-vmess` | 672.4 MB/s (650–770) | 475.3 MB/s (471–482) | +41.5% | 1017.3 MB/s (986–1029) | 771.7 MB/s (747–783) | +31.8% | 20.77 / 17.10 ms |
| `shadowtls-trojan` | 636.9 MB/s (630–653) | 469.5 MB/s (462–490) | +35.6% | 1056.3 MB/s (1015–1103) | 796.0 MB/s (768–816) | +32.7% | 26.79 / 28.23 ms |
| `trusttunnel-h2` | 1096.5 MB/s (1063–1182) | N/A | N/A | 1740.8 MB/s (1715–1813) | N/A | N/A | 2.89 / N/A ms |
| `trusttunnel-h3` | 458.9 MB/s (403–500) | N/A | N/A | 833.2 MB/s (783–857) | N/A | N/A | 2.99 / N/A ms |
