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
| `ss-aes256` | **2889.5 MB/s (2798–3123)** | 865.1 MB/s (805–928) | +234.0% | **3302.8 MB/s (3099–3512)** | 1418.9 MB/s (1296–1582) | +132.8% | 2.45 / 3.34 ms |
| `ss-chacha20` | **1419.3 MB/s (1300–1506)** | 733.5 MB/s (715–753) | +93.5% | **2037.5 MB/s (1700–2095)** | 1312.1 MB/s (1230–1340) | +55.3% | 2.44 / 4.01 ms |
| `ss-2022` | **3055.8 MB/s (2750–3309)** | 1647.2 MB/s (1492–1705) | +85.5% | **3532.6 MB/s (3334–3741)** | 2207.3 MB/s (2093–2312) | +60.0% | 2.39 / 3.40 ms |
| `ss-2022-multi` | **3195.3 MB/s (2643–3227)** | 1589.7 MB/s (1095–1724) | +101.0% | **3396.6 MB/s (3277–3521)** | 2069.3 MB/s (1959–2333) | +64.1% | 2.80 / 3.60 ms |
| `vless-plain` | **5773.4 MB/s (5418–6008)** | 3617.3 MB/s (3388–3635) | +59.6% | **5643.6 MB/s (5313–5781)** | 4271.7 MB/s (3769–4663) | +32.1% | 2.42 / 3.66 ms |
| `vless-tls-vision` | **2417.1 MB/s (2348–2499)** | 975.8 MB/s (954–1009) | +147.7% | **3164.0 MB/s (3061–3232)** | 1573.0 MB/s (1536–1670) | +101.1% | 4.78 / 8.89 ms |
| `vless-reality-vision` | **1482.1 MB/s (1446–1676)** | 993.0 MB/s (910–1091) | +49.3% | **2795.5 MB/s (2764–2999)** | 1458.7 MB/s (1283–1463) | +91.6% | 7.31 / 20.86 ms |
| `trojan-tls` | **2793.2 MB/s (2742–2968)** | 987.9 MB/s (924–1070) | +182.7% | **3503.7 MB/s (3358–3639)** | 1600.4 MB/s (1480–1698) | +118.9% | 3.65 / 8.89 ms |
| `hysteria2` | **827.3 MB/s (673–878)** | 552.3 MB/s (391–630) | +49.8% | **756.6 MB/s (755–770)** | 512.4 MB/s (487–518) | +47.7% | 2.73 / 3.47 ms |
| `snell-v6` | **2448.1 MB/s (2117–2501)** | 642.5 MB/s (613–694) | +281.0% | **2884.8 MB/s (2791–3169)** | 1154.3 MB/s (1126–1290) | +149.9% | 2.88 / 4.31 ms |
| `vmess` | **1662.3 MB/s (1649–2173)** | 817.8 MB/s (770–849) | +103.3% | **2646.1 MB/s (2565–2862)** | 1401.5 MB/s (1228–1460) | +88.8% | 2.43 / 4.09 ms |
| `anytls` | **2154.8 MB/s (1523–2508)** | 1224.1 MB/s (1170–1343) | +76.0% | **2641.2 MB/s (2210–2740)** | 1926.9 MB/s (1858–2088) | +37.1% | 3.08 / 6.79 ms |
| `tuic` | **593.9 MB/s (230–606)** | 550.6 MB/s (510–580) | +7.9% | **602.0 MB/s (595–620)** | 514.4 MB/s (507–554) | +17.0% | 2.65 / 2.45 ms |
| `naive` | **1942.5 MB/s (1734–1995)** | 661.3 MB/s (649–673) | +193.8% | **1563.7 MB/s (1469–1984)** | 777.6 MB/s (774–782) | +101.1% | 2.50 / 4.93 ms |
| `http` | **4776.4 MB/s (4211–5308)** | 5198.3 MB/s (4630–5363) | -8.1% | **5173.3 MB/s (5012–5521)** | 5932.4 MB/s (5621–6161) | -12.8% | 2.85 / 2.62 ms |
| `socks` | **5400.2 MB/s (4963–5502)** | 4779.6 MB/s (4396–5708) | +13.0% | **5539.8 MB/s (5490–5861)** | 5869.8 MB/s (5402–6267) | -5.6% | 3.01 / 3.20 ms |
| `shadowtls` | **2662.6 MB/s (2569–2765)** | 457.7 MB/s (442–480) | +481.7% | **2836.0 MB/s (2748–3127)** | 778.6 MB/s (717–827) | +264.2% | 2.51 / 16.25 ms |
| `shadowtls-ss2022` | **2895.1 MB/s (2787–3032)** | 594.6 MB/s (580–609) | +386.9% | **3356.9 MB/s (3255–3541)** | 1037.7 MB/s (963–1059) | +223.5% | 2.81 / 20.14 ms |
| `shadowtls-snell-v6` | **1812.4 MB/s (1293–2072)** | 494.1 MB/s (483–506) | +266.8% | **2629.6 MB/s (2534–2892)** | 833.3 MB/s (804–838) | +215.6% | 3.27 / 19.78 ms |
| `shadowtls-vless-plain` | **2406.4 MB/s (2206–2603)** | 678.7 MB/s (492–753) | +254.6% | **5558.0 MB/s (5046–5745)** | 1211.4 MB/s (1169–1308) | +358.8% | 2.36 / 14.41 ms |
| `shadowtls-vmess` | **1600.4 MB/s (1460–1780)** | 467.6 MB/s (449–486) | +242.2% | **2562.4 MB/s (2452–2595)** | 761.0 MB/s (734–802) | +236.7% | 2.61 / 21.33 ms |
| `shadowtls-trojan` | **2592.6 MB/s (2567–2783)** | 579.9 MB/s (555–587) | +347.1% | **3361.1 MB/s (3218–3539)** | 904.6 MB/s (858–976) | +271.6% | 4.16 / 22.23 ms |
| `trusttunnel-h2` | **1537.2 MB/s (1490–1628)** | - | - | **2126.1 MB/s (2103–2208)** | - | - | 2.60 / - ms |
| `trusttunnel-h3` | **607.0 MB/s (516–705)** | - | - | **1123.7 MB/s (716–1144)** | - | - | 2.60 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2889.5 MB/s (2798–3123) | 1223.7 MB/s (1206–1237) | +136.1% | 3302.8 MB/s (3099–3512) | 2517.0 MB/s (2440–2733) | +31.2% |
| `ss-chacha20` | 1419.3 MB/s (1300–1506) | 892.8 MB/s (880–965) | +59.0% | 2037.5 MB/s (1700–2095) | 1862.2 MB/s (1814–1924) | +9.4% |
| `ss-2022` | 3055.8 MB/s (2750–3309) | 1866.9 MB/s (1769–1914) | +63.7% | 3532.6 MB/s (3334–3741) | 3213.2 MB/s (2974–3256) | +9.9% |
| `ss-2022-multi` | 3195.3 MB/s (2643–3227) | N/A | N/A | 3396.6 MB/s (3277–3521) | N/A | N/A |
| `vless-plain` | 5773.4 MB/s (5418–6008) | 3306.8 MB/s (3156–3428) | +74.6% | 5643.6 MB/s (5313–5781) | 4541.3 MB/s (4262–5096) | +24.3% |
| `vless-tls-vision` | 2417.1 MB/s (2348–2499) | 2197.6 MB/s (2040–2231) | +10.0% | 3164.0 MB/s (3061–3232) | 3013.0 MB/s (2888–3243) | +5.0% |
| `vless-reality-vision` | 1482.1 MB/s (1446–1676) | 1645.5 MB/s (1469–1742) | -9.9% | 2795.5 MB/s (2764–2999) | 2682.2 MB/s (2508–2770) | +4.2% |
| `trojan-tls` | 2793.2 MB/s (2742–2968) | 2107.1 MB/s (2013–2221) | +32.6% | 3503.7 MB/s (3358–3639) | 3141.1 MB/s (3116–3175) | +11.5% |
| `hysteria2` | 827.3 MB/s (673–878) | 630.8 MB/s (619–638) | +31.2% | 756.6 MB/s (755–770) | 719.4 MB/s (689–722) | +5.2% |
| `snell-v6` | 2448.1 MB/s (2117–2501) | 1479.7 MB/s (1440–1662) | +65.5% | 2884.8 MB/s (2791–3169) | 2576.2 MB/s (2442–2683) | +12.0% |
| `vmess` | 1662.3 MB/s (1649–2173) | N/A | N/A | 2646.1 MB/s (2565–2862) | N/A | N/A |
| `anytls` | 2154.8 MB/s (1523–2508) | N/A | N/A | 2641.2 MB/s (2210–2740) | N/A | N/A |
| `tuic` | 593.9 MB/s (230–606) | N/A | N/A | 602.0 MB/s (595–620) | N/A | N/A |
| `naive` | 1942.5 MB/s (1734–1995) | N/A | N/A | 1563.7 MB/s (1469–1984) | N/A | N/A |
| `http` | 4776.4 MB/s (4211–5308) | N/A | N/A | 5173.3 MB/s (5012–5521) | N/A | N/A |
| `socks` | 5400.2 MB/s (4963–5502) | N/A | N/A | 5539.8 MB/s (5490–5861) | N/A | N/A |
| `shadowtls` | 2662.6 MB/s (2569–2765) | N/A | N/A | 2836.0 MB/s (2748–3127) | N/A | N/A |
| `shadowtls-ss2022` | 2895.1 MB/s (2787–3032) | N/A | N/A | 3356.9 MB/s (3255–3541) | N/A | N/A |
| `shadowtls-snell-v6` | 1812.4 MB/s (1293–2072) | N/A | N/A | 2629.6 MB/s (2534–2892) | N/A | N/A |
| `shadowtls-vless-plain` | 2406.4 MB/s (2206–2603) | N/A | N/A | 5558.0 MB/s (5046–5745) | N/A | N/A |
| `shadowtls-vmess` | 1600.4 MB/s (1460–1780) | N/A | N/A | 2562.4 MB/s (2452–2595) | N/A | N/A |
| `shadowtls-trojan` | 2592.6 MB/s (2567–2783) | N/A | N/A | 3361.1 MB/s (3218–3539) | N/A | N/A |
| `trusttunnel-h2` | 1537.2 MB/s (1490–1628) | N/A | N/A | 2126.1 MB/s (2103–2208) | N/A | N/A |
| `trusttunnel-h3` | 607.0 MB/s (516–705) | N/A | N/A | 1123.7 MB/s (716–1144) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1537.2 MB/s (1490–1628) | 617.6 MB/s (591–642) | +148.9% | 2126.1 MB/s (2103–2208) | 812.3 MB/s (788–839) | +161.7% | 2.60 / 2.76 ms | 0.469 / 2.344 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2889.5 MB/s (2798–3123) | 1877.4 MB/s (1790–1980) | +53.9% | 3302.8 MB/s (3099–3512) | 3020.4 MB/s (2916–3143) | +9.3% | 2.45 / 2.83 ms |
| `ss-chacha20` | 1419.3 MB/s (1300–1506) | 1131.1 MB/s (1049–1148) | +25.5% | 2037.5 MB/s (1700–2095) | 1833.8 MB/s (1734–1939) | +11.1% | 2.44 / 2.58 ms |
| `ss-2022` | 3055.8 MB/s (2750–3309) | 2406.2 MB/s (2391–2496) | +27.0% | 3532.6 MB/s (3334–3741) | 3516.7 MB/s (3391–3639) | +0.5% | 2.39 / 2.06 ms |
| `ss-2022-multi` | 3195.3 MB/s (2643–3227) | 2488.3 MB/s (1503–2650) | +28.4% | 3396.6 MB/s (3277–3521) | 2412.1 MB/s (1464–2999) | +40.8% | 2.80 / 3.07 ms |
| `vless-plain` | 5773.4 MB/s (5418–6008) | 2410.6 MB/s (2272–2577) | +139.5% | 5643.6 MB/s (5313–5781) | 3868.5 MB/s (3690–4039) | +45.9% | 2.42 / 2.35 ms |
| `vless-tls-vision` | 2417.1 MB/s (2348–2499) | 1777.1 MB/s (1519–1893) | +36.0% | 3164.0 MB/s (3061–3232) | 2691.6 MB/s (2509–2903) | +17.6% | 4.78 / 6.73 ms |
| `vless-reality-vision` | 1482.1 MB/s (1446–1676) | N/A | N/A | 2795.5 MB/s (2764–2999) | N/A | N/A | 7.31 / N/A ms |
| `trojan-tls` | 2793.2 MB/s (2742–2968) | 2242.7 MB/s (2211–2288) | +24.5% | 3503.7 MB/s (3358–3639) | 3303.8 MB/s (3112–3364) | +6.1% | 3.65 / 6.03 ms |
| `hysteria2` | 827.3 MB/s (673–878) | 760.4 MB/s (639–796) | +8.8% | 756.6 MB/s (755–770) | 694.8 MB/s (677–707) | +8.9% | 2.73 / 2.57 ms |
| `snell-v6` | 2448.1 MB/s (2117–2501) | 1833.4 MB/s (1673–2065) | +33.5% | 2884.8 MB/s (2791–3169) | 2587.1 MB/s (2388–2658) | +11.5% | 2.88 / 4.56 ms |
| `vmess` | 1662.3 MB/s (1649–2173) | N/A | N/A | 2646.1 MB/s (2565–2862) | N/A | N/A | 2.43 / N/A ms |
| `anytls` | 2154.8 MB/s (1523–2508) | N/A | N/A | 2641.2 MB/s (2210–2740) | N/A | N/A | 3.08 / N/A ms |
| `tuic` | 593.9 MB/s (230–606) | N/A | N/A | 602.0 MB/s (595–620) | N/A | N/A | 2.65 / N/A ms |
| `naive` | 1942.5 MB/s (1734–1995) | N/A | N/A | 1563.7 MB/s (1469–1984) | N/A | N/A | 2.50 / N/A ms |
| `http` | 4776.4 MB/s (4211–5308) | N/A | N/A | 5173.3 MB/s (5012–5521) | N/A | N/A | 2.85 / N/A ms |
| `socks` | 5400.2 MB/s (4963–5502) | N/A | N/A | 5539.8 MB/s (5490–5861) | N/A | N/A | 3.01 / N/A ms |
| `shadowtls` | 2662.6 MB/s (2569–2765) | N/A | N/A | 2836.0 MB/s (2748–3127) | N/A | N/A | 2.51 / N/A ms |
| `shadowtls-ss2022` | 2895.1 MB/s (2787–3032) | N/A | N/A | 3356.9 MB/s (3255–3541) | N/A | N/A | 2.81 / N/A ms |
| `shadowtls-snell-v6` | 1812.4 MB/s (1293–2072) | N/A | N/A | 2629.6 MB/s (2534–2892) | N/A | N/A | 3.27 / N/A ms |
| `shadowtls-vless-plain` | 2406.4 MB/s (2206–2603) | N/A | N/A | 5558.0 MB/s (5046–5745) | N/A | N/A | 2.36 / N/A ms |
| `shadowtls-vmess` | 1600.4 MB/s (1460–1780) | N/A | N/A | 2562.4 MB/s (2452–2595) | N/A | N/A | 2.61 / N/A ms |
| `shadowtls-trojan` | 2592.6 MB/s (2567–2783) | N/A | N/A | 3361.1 MB/s (3218–3539) | N/A | N/A | 4.16 / N/A ms |
| `trusttunnel-h2` | 1537.2 MB/s (1490–1628) | N/A | N/A | 2126.1 MB/s (2103–2208) | N/A | N/A | 2.60 / N/A ms |
| `trusttunnel-h3` | 607.0 MB/s (516–705) | N/A | N/A | 1123.7 MB/s (716–1144) | N/A | N/A | 2.60 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2889.5 MB/s (2798–3123) | 998.0 MB/s (822–1019) | +189.5% | 3302.8 MB/s (3099–3512) | 1815.0 MB/s (1667–2014) | +82.0% | 2.45 / 2.91 ms |
| `ss-chacha20` | 1419.3 MB/s (1300–1506) | 765.8 MB/s (748–790) | +85.3% | 2037.5 MB/s (1700–2095) | 1389.4 MB/s (1228–1540) | +46.6% | 2.44 / 2.84 ms |
| `ss-2022` | 3055.8 MB/s (2750–3309) | 1756.8 MB/s (1587–1794) | +73.9% | 3532.6 MB/s (3334–3741) | 2704.1 MB/s (2314–2799) | +30.6% | 2.39 / 2.73 ms |
| `ss-2022-multi` | 3195.3 MB/s (2643–3227) | 1637.8 MB/s (1578–1704) | +95.1% | 3396.6 MB/s (3277–3521) | 2434.9 MB/s (2062–2577) | +39.5% | 2.80 / 3.50 ms |
| `vless-plain` | 5773.4 MB/s (5418–6008) | 5097.7 MB/s (4462–5232) | +13.3% | 5643.6 MB/s (5313–5781) | 4313.1 MB/s (2803–4463) | +30.8% | 2.42 / 6.06 ms |
| `vless-tls-vision` | 2417.1 MB/s (2348–2499) | 1017.6 MB/s (961–1034) | +137.5% | 3164.0 MB/s (3061–3232) | 1725.7 MB/s (1678–1771) | +83.3% | 4.78 / 7.42 ms |
| `vless-reality-vision` | 1482.1 MB/s (1446–1676) | N/A | N/A | 2795.5 MB/s (2764–2999) | N/A | N/A | 7.31 / N/A ms |
| `trojan-tls` | 2793.2 MB/s (2742–2968) | 1063.7 MB/s (924–1149) | +162.6% | 3503.7 MB/s (3358–3639) | 1749.5 MB/s (1468–1954) | +100.3% | 3.65 / 7.33 ms |
| `hysteria2` | 827.3 MB/s (673–878) | 558.7 MB/s (518–580) | +48.1% | 756.6 MB/s (755–770) | 506.5 MB/s (481–523) | +49.4% | 2.73 / 2.69 ms |
| `snell-v6` | 2448.1 MB/s (2117–2501) | 789.6 MB/s (766–850) | +210.1% | 2884.8 MB/s (2791–3169) | 1608.5 MB/s (1571–1831) | +79.3% | 2.88 / 3.90 ms |
| `vmess` | 1662.3 MB/s (1649–2173) | 738.3 MB/s (707–773) | +125.2% | 2646.1 MB/s (2565–2862) | 1650.9 MB/s (1569–1693) | +60.3% | 2.43 / 3.42 ms |
| `anytls` | 2154.8 MB/s (1523–2508) | 1814.1 MB/s (1487–1879) | +18.8% | 2641.2 MB/s (2210–2740) | 2214.5 MB/s (2156–2367) | +19.3% | 3.08 / 4.00 ms |
| `tuic` | 593.9 MB/s (230–606) | 458.5 MB/s (450–466) | +29.5% | 602.0 MB/s (595–620) | 447.2 MB/s (398–479) | +34.6% | 2.65 / 2.34 ms |
| `naive` | 1942.5 MB/s (1734–1995) | N/A | N/A | 1563.7 MB/s (1469–1984) | N/A | N/A | 2.50 / N/A ms |
| `http` | 4776.4 MB/s (4211–5308) | 4291.7 MB/s (3599–5678) | +11.3% | 5173.3 MB/s (5012–5521) | 2685.0 MB/s (2255–4036) | +92.7% | 2.85 / 3.43 ms |
| `socks` | 5400.2 MB/s (4963–5502) | 966.4 MB/s (931–1026) | +458.8% | 5539.8 MB/s (5490–5861) | 3417.8 MB/s (2575–6105) | +62.1% | 3.01 / 2.45 ms |
| `shadowtls` | 2662.6 MB/s (2569–2765) | 610.2 MB/s (590–667) | +336.3% | 2836.0 MB/s (2748–3127) | 1018.4 MB/s (946–1091) | +178.5% | 2.51 / 18.72 ms |
| `shadowtls-ss2022` | 2895.1 MB/s (2787–3032) | 824.8 MB/s (803–844) | +251.0% | 3356.9 MB/s (3255–3541) | 1188.2 MB/s (1152–1211) | +182.5% | 2.81 / 16.05 ms |
| `shadowtls-snell-v6` | 1812.4 MB/s (1293–2072) | 581.3 MB/s (577–600) | +211.8% | 2629.6 MB/s (2534–2892) | 933.7 MB/s (917–994) | +181.6% | 3.27 / 18.32 ms |
| `shadowtls-vless-plain` | 2406.4 MB/s (2206–2603) | 704.3 MB/s (695–722) | +241.7% | 5558.0 MB/s (5046–5745) | 1150.5 MB/s (1114–1186) | +383.1% | 2.36 / 17.59 ms |
| `shadowtls-vmess` | 1600.4 MB/s (1460–1780) | 599.5 MB/s (581–611) | +166.9% | 2562.4 MB/s (2452–2595) | 968.9 MB/s (938–1008) | +164.5% | 2.61 / 17.28 ms |
| `shadowtls-trojan` | 2592.6 MB/s (2567–2783) | 616.4 MB/s (605–632) | +320.6% | 3361.1 MB/s (3218–3539) | 969.3 MB/s (930–976) | +246.8% | 4.16 / 22.91 ms |
| `trusttunnel-h2` | 1537.2 MB/s (1490–1628) | N/A | N/A | 2126.1 MB/s (2103–2208) | N/A | N/A | 2.60 / N/A ms |
| `trusttunnel-h3` | 607.0 MB/s (516–705) | N/A | N/A | 1123.7 MB/s (716–1144) | N/A | N/A | 2.60 / N/A ms |
