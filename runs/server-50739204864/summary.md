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
| `ss-aes256` | **2438.5 MB/s (2258–2715)** | 739.6 MB/s (714–754) | +229.7% | **2844.3 MB/s (2574–2922)** | 1230.7 MB/s (1191–1260) | +131.1% | 3.25 / 5.19 ms |
| `ss-chacha20` | **1287.4 MB/s (1174–1371)** | 630.0 MB/s (623–663) | +104.3% | **1721.6 MB/s (1514–1795)** | 1106.3 MB/s (1045–1159) | +55.6% | 2.31 / 3.76 ms |
| `ss-2022` | **2464.1 MB/s (2002–2848)** | 1369.6 MB/s (1235–1526) | +79.9% | **2892.7 MB/s (2117–3111)** | 1827.4 MB/s (1590–2042) | +58.3% | 3.26 / 3.47 ms |
| `ss-2022-multi` | **2683.8 MB/s (2447–2740)** | 1353.7 MB/s (1257–1528) | +98.2% | **3083.4 MB/s (2951–3150)** | 1874.7 MB/s (1774–1971) | +64.5% | 3.41 / 3.70 ms |
| `vless-plain` | **3619.7 MB/s (3556–4021)** | 2865.4 MB/s (2574–2926) | +26.3% | **3829.9 MB/s (3502–4141)** | 3618.5 MB/s (3163–3917) | +5.8% | 3.69 / 2.37 ms |
| `vless-tls-vision` | **2152.6 MB/s (1995–2425)** | 843.9 MB/s (825–908) | +155.1% | **2833.8 MB/s (2521–2922)** | 1266.0 MB/s (1086–1316) | +123.8% | 9.81 / 9.78 ms |
| `vless-reality-vision` | **2139.6 MB/s (2109–2233)** | 820.7 MB/s (784–901) | +160.7% | **2792.5 MB/s (2628–2878)** | 1232.5 MB/s (1204–1291) | +126.6% | 4.51 / 22.81 ms |
| `trojan-tls` | **2094.5 MB/s (1724–2151)** | 861.5 MB/s (782–930) | +143.1% | **2453.9 MB/s (2217–2890)** | 1339.4 MB/s (1148–1382) | +83.2% | 3.99 / 12.53 ms |
| `hysteria2` | **632.6 MB/s (508–663)** | 471.3 MB/s (312–489) | +34.2% | **607.4 MB/s (595–635)** | 402.6 MB/s (392–417) | +50.9% | 2.88 / 3.78 ms |
| `snell-v6` | **1765.3 MB/s (1307–1862)** | 566.2 MB/s (530–603) | +211.8% | **2350.0 MB/s (1960–2408)** | 981.6 MB/s (947–1014) | +139.4% | 3.90 / 3.52 ms |
| `vmess` | **1436.8 MB/s (812–1683)** | 725.6 MB/s (634–749) | +98.0% | **1851.7 MB/s (1656–2081)** | 1201.1 MB/s (1132–1238) | +54.2% | 2.50 / 4.91 ms |
| `anytls` | **1450.5 MB/s (1101–1744)** | 903.0 MB/s (838–1035) | +60.6% | **2030.0 MB/s (1706–2090)** | 1545.3 MB/s (1467–1585) | +31.4% | 2.96 / 7.23 ms |
| `tuic` | **499.4 MB/s (403–559)** | 464.7 MB/s (454–492) | +7.5% | **470.1 MB/s (400–502)** | 415.2 MB/s (403–457) | +13.2% | 3.24 / 3.06 ms |
| `naive` | **1206.4 MB/s (993–1688)** | 584.3 MB/s (567–600) | +106.5% | **1531.7 MB/s (1420–1653)** | 662.7 MB/s (630–666) | +131.1% | 3.58 / 4.61 ms |
| `http` | **4192.6 MB/s (3285–4487)** | 4755.1 MB/s (4497–4978) | -11.8% | **3965.1 MB/s (3434–5453)** | 4610.7 MB/s (4355–5036) | -14.0% | 2.95 / 3.77 ms |
| `socks` | **4826.9 MB/s (4068–5009)** | 4670.1 MB/s (4476–4787) | +3.4% | **4678.4 MB/s (4495–4980)** | 4683.2 MB/s (4114–4985) | -0.1% | 2.79 / 3.42 ms |
| `shadowtls` | **2638.9 MB/s (2401–2737)** | 392.8 MB/s (385–402) | +571.9% | **2892.1 MB/s (2670–3178)** | 646.0 MB/s (633–682) | +347.7% | 2.21 / 24.27 ms |
| `shadowtls-ss2022` | **2625.5 MB/s (2435–2792)** | 524.9 MB/s (496–546) | +400.2% | **2680.7 MB/s (2460–3076)** | 821.7 MB/s (787–932) | +226.2% | 3.00 / 21.44 ms |
| `shadowtls-snell-v6` | **1778.1 MB/s (1708–2033)** | 430.7 MB/s (425–456) | +312.8% | **2481.3 MB/s (2402–2594)** | 727.5 MB/s (700–771) | +241.1% | 2.35 / 17.46 ms |
| `shadowtls-vless-plain` | **4798.0 MB/s (4734–4919)** | 652.3 MB/s (632–688) | +635.5% | **4351.7 MB/s (3061–4752)** | 1095.3 MB/s (1065–1181) | +297.3% | 3.66 / 21.63 ms |
| `shadowtls-vmess` | **1648.9 MB/s (1593–1843)** | 409.9 MB/s (289–454) | +302.3% | **2255.3 MB/s (2185–2287)** | 694.4 MB/s (668–722) | +224.8% | 2.58 / 23.70 ms |
| `shadowtls-trojan` | **2344.2 MB/s (2228–2499)** | 489.3 MB/s (467–519) | +379.1% | **2873.8 MB/s (2780–2973)** | 771.4 MB/s (733–814) | +272.6% | 5.44 / 32.44 ms |
| `trusttunnel-h2` | **1303.9 MB/s (1248–1416)** | - | - | **2042.6 MB/s (1831–2082)** | - | - | 2.55 / - ms |
| `trusttunnel-h3` | **527.0 MB/s (492–561)** | - | - | **901.5 MB/s (866–951)** | - | - | 3.60 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2438.5 MB/s (2258–2715) | 1091.1 MB/s (1069–1107) | +123.5% | 2844.3 MB/s (2574–2922) | 2260.4 MB/s (1924–2345) | +25.8% |
| `ss-chacha20` | 1287.4 MB/s (1174–1371) | 856.6 MB/s (750–877) | +50.3% | 1721.6 MB/s (1514–1795) | 1510.4 MB/s (1447–1589) | +14.0% |
| `ss-2022` | 2464.1 MB/s (2002–2848) | 1422.1 MB/s (1403–1654) | +73.3% | 2892.7 MB/s (2117–3111) | 2578.7 MB/s (2423–2635) | +12.2% |
| `ss-2022-multi` | 2683.8 MB/s (2447–2740) | N/A | N/A | 3083.4 MB/s (2951–3150) | N/A | N/A |
| `vless-plain` | 3619.7 MB/s (3556–4021) | 3025.6 MB/s (2498–3095) | +19.6% | 3829.9 MB/s (3502–4141) | 4213.1 MB/s (3939–4249) | -9.1% |
| `vless-tls-vision` | 2152.6 MB/s (1995–2425) | 1515.8 MB/s (1387–1786) | +42.0% | 2833.8 MB/s (2521–2922) | 2441.4 MB/s (2364–2554) | +16.1% |
| `vless-reality-vision` | 2139.6 MB/s (2109–2233) | 1285.1 MB/s (1235–1348) | +66.5% | 2792.5 MB/s (2628–2878) | 1922.4 MB/s (1392–2057) | +45.3% |
| `trojan-tls` | 2094.5 MB/s (1724–2151) | 1512.1 MB/s (1476–1744) | +38.5% | 2453.9 MB/s (2217–2890) | 2581.6 MB/s (2377–2695) | -4.9% |
| `hysteria2` | 632.6 MB/s (508–663) | 545.9 MB/s (525–564) | +15.9% | 607.4 MB/s (595–635) | 610.4 MB/s (587–618) | -0.5% |
| `snell-v6` | 1765.3 MB/s (1307–1862) | 1291.7 MB/s (1054–1311) | +36.7% | 2350.0 MB/s (1960–2408) | 2247.5 MB/s (2081–2335) | +4.6% |
| `vmess` | 1436.8 MB/s (812–1683) | N/A | N/A | 1851.7 MB/s (1656–2081) | N/A | N/A |
| `anytls` | 1450.5 MB/s (1101–1744) | N/A | N/A | 2030.0 MB/s (1706–2090) | N/A | N/A |
| `tuic` | 499.4 MB/s (403–559) | N/A | N/A | 470.1 MB/s (400–502) | N/A | N/A |
| `naive` | 1206.4 MB/s (993–1688) | N/A | N/A | 1531.7 MB/s (1420–1653) | N/A | N/A |
| `http` | 4192.6 MB/s (3285–4487) | N/A | N/A | 3965.1 MB/s (3434–5453) | N/A | N/A |
| `socks` | 4826.9 MB/s (4068–5009) | N/A | N/A | 4678.4 MB/s (4495–4980) | N/A | N/A |
| `shadowtls` | 2638.9 MB/s (2401–2737) | N/A | N/A | 2892.1 MB/s (2670–3178) | N/A | N/A |
| `shadowtls-ss2022` | 2625.5 MB/s (2435–2792) | N/A | N/A | 2680.7 MB/s (2460–3076) | N/A | N/A |
| `shadowtls-snell-v6` | 1778.1 MB/s (1708–2033) | N/A | N/A | 2481.3 MB/s (2402–2594) | N/A | N/A |
| `shadowtls-vless-plain` | 4798.0 MB/s (4734–4919) | N/A | N/A | 4351.7 MB/s (3061–4752) | N/A | N/A |
| `shadowtls-vmess` | 1648.9 MB/s (1593–1843) | N/A | N/A | 2255.3 MB/s (2185–2287) | N/A | N/A |
| `shadowtls-trojan` | 2344.2 MB/s (2228–2499) | N/A | N/A | 2873.8 MB/s (2780–2973) | N/A | N/A |
| `trusttunnel-h2` | 1303.9 MB/s (1248–1416) | N/A | N/A | 2042.6 MB/s (1831–2082) | N/A | N/A |
| `trusttunnel-h3` | 527.0 MB/s (492–561) | N/A | N/A | 901.5 MB/s (866–951) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1303.9 MB/s (1248–1416) | 545.4 MB/s (534–563) | +139.1% | 2042.6 MB/s (1831–2082) | 719.2 MB/s (674–736) | +184.0% | 2.55 / 3.49 ms | 0.531 / 2.719 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2438.5 MB/s (2258–2715) | 1528.5 MB/s (1524–1749) | +59.5% | 2844.3 MB/s (2574–2922) | 2482.2 MB/s (2289–2657) | +14.6% | 3.25 / 3.66 ms |
| `ss-chacha20` | 1287.4 MB/s (1174–1371) | 1016.8 MB/s (938–1095) | +26.6% | 1721.6 MB/s (1514–1795) | 1618.4 MB/s (1492–1630) | +6.4% | 2.31 / 3.15 ms |
| `ss-2022` | 2464.1 MB/s (2002–2848) | 2058.5 MB/s (1832–2257) | +19.7% | 2892.7 MB/s (2117–3111) | 2757.0 MB/s (2559–2907) | +4.9% | 3.26 / 3.05 ms |
| `ss-2022-multi` | 2683.8 MB/s (2447–2740) | 2031.6 MB/s (1847–2077) | +32.1% | 3083.4 MB/s (2951–3150) | 2722.5 MB/s (2600–2773) | +13.3% | 3.41 / 3.32 ms |
| `vless-plain` | 3619.7 MB/s (3556–4021) | 2104.9 MB/s (1964–2249) | +72.0% | 3829.9 MB/s (3502–4141) | 2857.0 MB/s (2739–3293) | +34.1% | 3.69 / 3.42 ms |
| `vless-tls-vision` | 2152.6 MB/s (1995–2425) | 1513.0 MB/s (1416–1570) | +42.3% | 2833.8 MB/s (2521–2922) | 2431.9 MB/s (2262–2531) | +16.5% | 9.81 / 5.89 ms |
| `vless-reality-vision` | 2139.6 MB/s (2109–2233) | N/A | N/A | 2792.5 MB/s (2628–2878) | N/A | N/A | 4.51 / N/A ms |
| `trojan-tls` | 2094.5 MB/s (1724–2151) | 1913.2 MB/s (1847–1938) | +9.5% | 2453.9 MB/s (2217–2890) | 2661.7 MB/s (2560–2705) | -7.8% | 3.99 / 6.17 ms |
| `hysteria2` | 632.6 MB/s (508–663) | 685.0 MB/s (574–777) | -7.7% | 607.4 MB/s (595–635) | 636.3 MB/s (628–668) | -4.5% | 2.88 / 3.34 ms |
| `snell-v6` | 1765.3 MB/s (1307–1862) | 1588.7 MB/s (1465–1645) | +11.1% | 2350.0 MB/s (1960–2408) | 2324.4 MB/s (2291–2459) | +1.1% | 3.90 / 2.94 ms |
| `vmess` | 1436.8 MB/s (812–1683) | N/A | N/A | 1851.7 MB/s (1656–2081) | N/A | N/A | 2.50 / N/A ms |
| `anytls` | 1450.5 MB/s (1101–1744) | N/A | N/A | 2030.0 MB/s (1706–2090) | N/A | N/A | 2.96 / N/A ms |
| `tuic` | 499.4 MB/s (403–559) | N/A | N/A | 470.1 MB/s (400–502) | N/A | N/A | 3.24 / N/A ms |
| `naive` | 1206.4 MB/s (993–1688) | N/A | N/A | 1531.7 MB/s (1420–1653) | N/A | N/A | 3.58 / N/A ms |
| `http` | 4192.6 MB/s (3285–4487) | N/A | N/A | 3965.1 MB/s (3434–5453) | N/A | N/A | 2.95 / N/A ms |
| `socks` | 4826.9 MB/s (4068–5009) | N/A | N/A | 4678.4 MB/s (4495–4980) | N/A | N/A | 2.79 / N/A ms |
| `shadowtls` | 2638.9 MB/s (2401–2737) | N/A | N/A | 2892.1 MB/s (2670–3178) | N/A | N/A | 2.21 / N/A ms |
| `shadowtls-ss2022` | 2625.5 MB/s (2435–2792) | N/A | N/A | 2680.7 MB/s (2460–3076) | N/A | N/A | 3.00 / N/A ms |
| `shadowtls-snell-v6` | 1778.1 MB/s (1708–2033) | N/A | N/A | 2481.3 MB/s (2402–2594) | N/A | N/A | 2.35 / N/A ms |
| `shadowtls-vless-plain` | 4798.0 MB/s (4734–4919) | N/A | N/A | 4351.7 MB/s (3061–4752) | N/A | N/A | 3.66 / N/A ms |
| `shadowtls-vmess` | 1648.9 MB/s (1593–1843) | N/A | N/A | 2255.3 MB/s (2185–2287) | N/A | N/A | 2.58 / N/A ms |
| `shadowtls-trojan` | 2344.2 MB/s (2228–2499) | N/A | N/A | 2873.8 MB/s (2780–2973) | N/A | N/A | 5.44 / N/A ms |
| `trusttunnel-h2` | 1303.9 MB/s (1248–1416) | N/A | N/A | 2042.6 MB/s (1831–2082) | N/A | N/A | 2.55 / N/A ms |
| `trusttunnel-h3` | 527.0 MB/s (492–561) | N/A | N/A | 901.5 MB/s (866–951) | N/A | N/A | 3.60 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2438.5 MB/s (2258–2715) | 742.5 MB/s (731–798) | +228.4% | 2844.3 MB/s (2574–2922) | 1366.4 MB/s (1263–1530) | +108.2% | 3.25 / 2.82 ms |
| `ss-chacha20` | 1287.4 MB/s (1174–1371) | 634.1 MB/s (618–690) | +103.0% | 1721.6 MB/s (1514–1795) | 1264.5 MB/s (1154–1335) | +36.1% | 2.31 / 3.14 ms |
| `ss-2022` | 2464.1 MB/s (2002–2848) | 1311.2 MB/s (605–1461) | +87.9% | 2892.7 MB/s (2117–3111) | 2127.6 MB/s (1757–2324) | +36.0% | 3.26 / 3.82 ms |
| `ss-2022-multi` | 2683.8 MB/s (2447–2740) | 1448.4 MB/s (1433–1590) | +85.3% | 3083.4 MB/s (2951–3150) | 2292.4 MB/s (2200–2396) | +34.5% | 3.41 / 3.81 ms |
| `vless-plain` | 3619.7 MB/s (3556–4021) | 4699.0 MB/s (4563–4832) | -23.0% | 3829.9 MB/s (3502–4141) | 4860.5 MB/s (4679–5181) | -21.2% | 3.69 / 3.96 ms |
| `vless-tls-vision` | 2152.6 MB/s (1995–2425) | 909.2 MB/s (797–979) | +136.8% | 2833.8 MB/s (2521–2922) | 1608.8 MB/s (1439–1752) | +76.1% | 9.81 / 6.29 ms |
| `vless-reality-vision` | 2139.6 MB/s (2109–2233) | N/A | N/A | 2792.5 MB/s (2628–2878) | N/A | N/A | 4.51 / N/A ms |
| `trojan-tls` | 2094.5 MB/s (1724–2151) | 876.6 MB/s (870–898) | +138.9% | 2453.9 MB/s (2217–2890) | 1622.7 MB/s (1473–1729) | +51.2% | 3.99 / 4.46 ms |
| `hysteria2` | 632.6 MB/s (508–663) | 474.5 MB/s (472–497) | +33.3% | 607.4 MB/s (595–635) | 442.7 MB/s (435–449) | +37.2% | 2.88 / 3.84 ms |
| `snell-v6` | 1765.3 MB/s (1307–1862) | 680.0 MB/s (661–818) | +159.6% | 2350.0 MB/s (1960–2408) | 1339.2 MB/s (1305–1400) | +75.5% | 3.90 / 3.23 ms |
| `vmess` | 1436.8 MB/s (812–1683) | 794.5 MB/s (761–835) | +80.9% | 1851.7 MB/s (1656–2081) | 1477.7 MB/s (1167–1600) | +25.3% | 2.50 / 6.11 ms |
| `anytls` | 1450.5 MB/s (1101–1744) | 1527.2 MB/s (1248–1572) | -5.0% | 2030.0 MB/s (1706–2090) | 1964.3 MB/s (1897–2051) | +3.3% | 2.96 / 2.98 ms |
| `tuic` | 499.4 MB/s (403–559) | 366.9 MB/s (328–392) | +36.1% | 470.1 MB/s (400–502) | 378.9 MB/s (371–399) | +24.1% | 3.24 / 2.54 ms |
| `naive` | 1206.4 MB/s (993–1688) | N/A | N/A | 1531.7 MB/s (1420–1653) | N/A | N/A | 3.58 / N/A ms |
| `http` | 4192.6 MB/s (3285–4487) | 4266.3 MB/s (1335–4698) | -1.7% | 3965.1 MB/s (3434–5453) | 4916.3 MB/s (4674–5104) | -19.3% | 2.95 / 2.80 ms |
| `socks` | 4826.9 MB/s (4068–5009) | 952.6 MB/s (859–982) | +406.7% | 4678.4 MB/s (4495–4980) | 2299.2 MB/s (1504–2457) | +103.5% | 2.79 / 3.30 ms |
| `shadowtls` | 2638.9 MB/s (2401–2737) | 551.3 MB/s (538–578) | +378.7% | 2892.1 MB/s (2670–3178) | 875.4 MB/s (863–904) | +230.4% | 2.21 / 15.51 ms |
| `shadowtls-ss2022` | 2625.5 MB/s (2435–2792) | 702.2 MB/s (684–746) | +273.9% | 2680.7 MB/s (2460–3076) | 994.8 MB/s (983–1034) | +169.5% | 3.00 / 22.63 ms |
| `shadowtls-snell-v6` | 1778.1 MB/s (1708–2033) | 527.7 MB/s (515–547) | +237.0% | 2481.3 MB/s (2402–2594) | 808.1 MB/s (797–834) | +207.1% | 2.35 / 25.57 ms |
| `shadowtls-vless-plain` | 4798.0 MB/s (4734–4919) | 617.0 MB/s (613–626) | +677.6% | 4351.7 MB/s (3061–4752) | 1016.4 MB/s (985–1081) | +328.1% | 3.66 / 19.47 ms |
| `shadowtls-vmess` | 1648.9 MB/s (1593–1843) | 548.0 MB/s (531–555) | +200.9% | 2255.3 MB/s (2185–2287) | 855.6 MB/s (813–877) | +163.6% | 2.58 / 22.25 ms |
| `shadowtls-trojan` | 2344.2 MB/s (2228–2499) | 553.7 MB/s (544–594) | +323.4% | 2873.8 MB/s (2780–2973) | 887.2 MB/s (850–933) | +223.9% | 5.44 / 23.39 ms |
| `trusttunnel-h2` | 1303.9 MB/s (1248–1416) | N/A | N/A | 2042.6 MB/s (1831–2082) | N/A | N/A | 2.55 / N/A ms |
| `trusttunnel-h3` | 527.0 MB/s (492–561) | N/A | N/A | 901.5 MB/s (866–951) | N/A | N/A | 3.60 / N/A ms |
