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
| `ss-aes256` | **2848.5 MB/s (2597–3047)** | 767.4 MB/s (712–793) | +271.2% | **3300.0 MB/s (3130–3389)** | 1440.6 MB/s (1358–1503) | +129.1% | 2.72 / 3.32 ms |
| `ss-chacha20` | **1396.3 MB/s (1268–1472)** | 699.2 MB/s (697–740) | +99.7% | **1736.3 MB/s (1676–2043)** | 1182.0 MB/s (1125–1295) | +46.9% | 2.42 / 3.35 ms |
| `ss-2022` | **3010.8 MB/s (2880–3234)** | 1532.3 MB/s (1314–1627) | +96.5% | **3739.7 MB/s (3323–4013)** | 2108.7 MB/s (1773–2358) | +77.4% | 2.85 / 3.22 ms |
| `ss-2022-multi` | **2968.1 MB/s (2917–3034)** | 1497.6 MB/s (1432–1673) | +98.2% | **3644.1 MB/s (3237–3688)** | 2194.5 MB/s (2144–2408) | +66.1% | 2.49 / 3.36 ms |
| `vless-plain` | **5294.5 MB/s (5165–5826)** | 3206.4 MB/s (2989–3486) | +65.1% | **6086.0 MB/s (5717–6363)** | 4548.0 MB/s (3847–4722) | +33.8% | 2.44 / 3.53 ms |
| `vless-tls-vision` | **2486.4 MB/s (2443–2545)** | 950.4 MB/s (872–999) | +161.6% | **3136.8 MB/s (3012–3496)** | 1412.4 MB/s (1255–1583) | +122.1% | 5.29 / 11.48 ms |
| `vless-reality-vision` | **1380.8 MB/s (1326–1617)** | 927.3 MB/s (881–1034) | +48.9% | **2788.7 MB/s (2180–2941)** | 1350.4 MB/s (1222–1527) | +106.5% | 4.04 / 18.27 ms |
| `trojan-tls` | **2527.2 MB/s (2453–2770)** | 1024.2 MB/s (997–1072) | +146.7% | **3386.5 MB/s (2945–3420)** | 1619.1 MB/s (1515–1687) | +109.2% | 4.67 / 10.08 ms |
| `hysteria2` | **783.7 MB/s (689–810)** | 582.7 MB/s (550–610) | +34.5% | **753.7 MB/s (718–767)** | 531.0 MB/s (504–567) | +41.9% | 2.62 / 3.52 ms |
| `snell-v6` | **2140.9 MB/s (2120–2165)** | 584.0 MB/s (576–668) | +266.6% | **3132.9 MB/s (2688–3310)** | 1132.1 MB/s (1083–1159) | +176.7% | 2.65 / 3.21 ms |
| `vmess` | **1658.9 MB/s (1538–1735)** | 760.1 MB/s (726–777) | +118.2% | **2655.0 MB/s (2505–2800)** | 1341.5 MB/s (1235–1371) | +97.9% | 3.14 / 5.85 ms |
| `anytls` | **1772.4 MB/s (1338–2201)** | 1155.3 MB/s (1031–1238) | +53.4% | **2480.3 MB/s (2096–2653)** | 1846.5 MB/s (1813–1922) | +34.3% | 2.07 / 6.60 ms |
| `tuic` | **584.4 MB/s (577–600)** | 554.9 MB/s (535–602) | +5.3% | **627.7 MB/s (606–671)** | 509.7 MB/s (501–527) | +23.2% | 1.88 / 2.78 ms |
| `naive` | **1918.1 MB/s (1565–2023)** | 609.3 MB/s (607–633) | +214.8% | **1977.9 MB/s (1933–2200)** | 770.3 MB/s (692–796) | +156.8% | 2.72 / 6.24 ms |
| `http` | **5054.6 MB/s (4653–5459)** | 4934.1 MB/s (4772–5355) | +2.4% | **6356.0 MB/s (6069–6591)** | 5498.9 MB/s (5216–5709) | +15.6% | 2.43 / 3.55 ms |
| `socks` | **5497.4 MB/s (4418–5547)** | 5048.3 MB/s (4393–5625) | +8.9% | **6061.7 MB/s (5621–6117)** | 5380.7 MB/s (5254–5545) | +12.7% | 2.87 / 3.56 ms |
| `shadowtls` | **2748.8 MB/s (2678–3128)** | 421.0 MB/s (407–439) | +552.9% | **3359.8 MB/s (3107–3396)** | 721.3 MB/s (718–783) | +365.8% | 2.53 / 19.67 ms |
| `shadowtls-ss2022` | **2816.9 MB/s (2548–2981)** | 573.0 MB/s (571–594) | +391.6% | **3503.5 MB/s (3306–3519)** | 1006.6 MB/s (971–1073) | +248.1% | 2.63 / 21.01 ms |
| `shadowtls-snell-v6` | **2091.8 MB/s (2068–2250)** | 482.0 MB/s (447–488) | +334.0% | **3198.6 MB/s (2991–3270)** | 817.1 MB/s (811–862) | +291.5% | 3.31 / 24.66 ms |
| `shadowtls-vless-plain` | **994.9 MB/s (918–1035)** | 679.1 MB/s (632–743) | +46.5% | **5853.0 MB/s (5567–6518)** | 1204.6 MB/s (1157–1254) | +385.9% | 2.89 / 20.73 ms |
| `shadowtls-vmess` | **1694.0 MB/s (1455–2040)** | 445.5 MB/s (316–479) | +280.2% | **2809.1 MB/s (2685–2829)** | 723.1 MB/s (673–743) | +288.5% | 2.41 / 20.06 ms |
| `shadowtls-trojan` | **2721.8 MB/s (2620–2781)** | 507.2 MB/s (498–528) | +436.7% | **3423.1 MB/s (3320–3434)** | 899.2 MB/s (877–908) | +280.7% | 4.43 / 27.52 ms |
| `trusttunnel-h2` | **1485.2 MB/s (1419–1590)** | - | - | **2203.2 MB/s (1848–2238)** | - | - | 2.66 / - ms |
| `trusttunnel-h3` | **599.0 MB/s (531–615)** | - | - | **1064.9 MB/s (1057–1134)** | - | - | 2.23 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2848.5 MB/s (2597–3047) | 1187.4 MB/s (1163–1201) | +139.9% | 3300.0 MB/s (3130–3389) | 2456.6 MB/s (2301–2763) | +34.3% |
| `ss-chacha20` | 1396.3 MB/s (1268–1472) | 867.1 MB/s (818–908) | +61.0% | 1736.3 MB/s (1676–2043) | 1729.2 MB/s (1617–1849) | +0.4% |
| `ss-2022` | 3010.8 MB/s (2880–3234) | 1820.9 MB/s (1612–2125) | +65.4% | 3739.7 MB/s (3323–4013) | 3137.2 MB/s (2896–3234) | +19.2% |
| `ss-2022-multi` | 2968.1 MB/s (2917–3034) | N/A | N/A | 3644.1 MB/s (3237–3688) | N/A | N/A |
| `vless-plain` | 5294.5 MB/s (5165–5826) | 3081.3 MB/s (2873–3240) | +71.8% | 6086.0 MB/s (5717–6363) | 4769.7 MB/s (4695–4987) | +27.6% |
| `vless-tls-vision` | 2486.4 MB/s (2443–2545) | 1665.3 MB/s (1638–1894) | +49.3% | 3136.8 MB/s (3012–3496) | 2973.7 MB/s (2770–3189) | +5.5% |
| `vless-reality-vision` | 1380.8 MB/s (1326–1617) | 1532.3 MB/s (1474–1696) | -9.9% | 2788.7 MB/s (2180–2941) | 2554.7 MB/s (2434–2728) | +9.2% |
| `trojan-tls` | 2527.2 MB/s (2453–2770) | 1881.2 MB/s (1705–1893) | +34.3% | 3386.5 MB/s (2945–3420) | 2897.4 MB/s (2778–3036) | +16.9% |
| `hysteria2` | 783.7 MB/s (689–810) | 617.6 MB/s (582–619) | +26.9% | 753.7 MB/s (718–767) | 643.9 MB/s (633–668) | +17.1% |
| `snell-v6` | 2140.9 MB/s (2120–2165) | 1212.3 MB/s (1154–1347) | +76.6% | 3132.9 MB/s (2688–3310) | 2426.8 MB/s (2168–2595) | +29.1% |
| `vmess` | 1658.9 MB/s (1538–1735) | N/A | N/A | 2655.0 MB/s (2505–2800) | N/A | N/A |
| `anytls` | 1772.4 MB/s (1338–2201) | N/A | N/A | 2480.3 MB/s (2096–2653) | N/A | N/A |
| `tuic` | 584.4 MB/s (577–600) | N/A | N/A | 627.7 MB/s (606–671) | N/A | N/A |
| `naive` | 1918.1 MB/s (1565–2023) | N/A | N/A | 1977.9 MB/s (1933–2200) | N/A | N/A |
| `http` | 5054.6 MB/s (4653–5459) | N/A | N/A | 6356.0 MB/s (6069–6591) | N/A | N/A |
| `socks` | 5497.4 MB/s (4418–5547) | N/A | N/A | 6061.7 MB/s (5621–6117) | N/A | N/A |
| `shadowtls` | 2748.8 MB/s (2678–3128) | N/A | N/A | 3359.8 MB/s (3107–3396) | N/A | N/A |
| `shadowtls-ss2022` | 2816.9 MB/s (2548–2981) | N/A | N/A | 3503.5 MB/s (3306–3519) | N/A | N/A |
| `shadowtls-snell-v6` | 2091.8 MB/s (2068–2250) | N/A | N/A | 3198.6 MB/s (2991–3270) | N/A | N/A |
| `shadowtls-vless-plain` | 994.9 MB/s (918–1035) | N/A | N/A | 5853.0 MB/s (5567–6518) | N/A | N/A |
| `shadowtls-vmess` | 1694.0 MB/s (1455–2040) | N/A | N/A | 2809.1 MB/s (2685–2829) | N/A | N/A |
| `shadowtls-trojan` | 2721.8 MB/s (2620–2781) | N/A | N/A | 3423.1 MB/s (3320–3434) | N/A | N/A |
| `trusttunnel-h2` | 1485.2 MB/s (1419–1590) | N/A | N/A | 2203.2 MB/s (1848–2238) | N/A | N/A |
| `trusttunnel-h3` | 599.0 MB/s (531–615) | N/A | N/A | 1064.9 MB/s (1057–1134) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1485.2 MB/s (1419–1590) | 580.1 MB/s (560–603) | +156.0% | 2203.2 MB/s (1848–2238) | 778.8 MB/s (761–801) | +182.9% | 2.66 / 2.55 ms | 0.500 / 2.594 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2848.5 MB/s (2597–3047) | 1674.8 MB/s (1596–1703) | +70.1% | 3300.0 MB/s (3130–3389) | 2875.1 MB/s (2711–2961) | +14.8% | 2.72 / 2.72 ms |
| `ss-chacha20` | 1396.3 MB/s (1268–1472) | 1126.1 MB/s (1109–1162) | +24.0% | 1736.3 MB/s (1676–2043) | 1812.3 MB/s (1571–1849) | -4.2% | 2.42 / 2.42 ms |
| `ss-2022` | 3010.8 MB/s (2880–3234) | 2373.2 MB/s (2323–2523) | +26.9% | 3739.7 MB/s (3323–4013) | 3317.7 MB/s (3128–3466) | +12.7% | 2.85 / 2.93 ms |
| `ss-2022-multi` | 2968.1 MB/s (2917–3034) | 2420.0 MB/s (2182–2439) | +22.6% | 3644.1 MB/s (3237–3688) | 3322.0 MB/s (3155–3445) | +9.7% | 2.49 / 2.90 ms |
| `vless-plain` | 5294.5 MB/s (5165–5826) | 2515.0 MB/s (2259–2573) | +110.5% | 6086.0 MB/s (5717–6363) | 3120.9 MB/s (1754–3660) | +95.0% | 2.44 / 2.56 ms |
| `vless-tls-vision` | 2486.4 MB/s (2443–2545) | 1687.1 MB/s (1611–1717) | +47.4% | 3136.8 MB/s (3012–3496) | 2742.8 MB/s (2675–2780) | +14.4% | 5.29 / 4.36 ms |
| `vless-reality-vision` | 1380.8 MB/s (1326–1617) | N/A | N/A | 2788.7 MB/s (2180–2941) | N/A | N/A | 4.04 / N/A ms |
| `trojan-tls` | 2527.2 MB/s (2453–2770) | 2200.8 MB/s (2129–2267) | +14.8% | 3386.5 MB/s (2945–3420) | 3176.1 MB/s (2995–3341) | +6.6% | 4.67 / 6.02 ms |
| `hysteria2` | 783.7 MB/s (689–810) | 707.4 MB/s (636–821) | +10.8% | 753.7 MB/s (718–767) | 724.4 MB/s (674–753) | +4.0% | 2.62 / 2.53 ms |
| `snell-v6` | 2140.9 MB/s (2120–2165) | 1698.9 MB/s (1686–2035) | +26.0% | 3132.9 MB/s (2688–3310) | 2471.3 MB/s (2324–2671) | +26.8% | 2.65 / 2.85 ms |
| `vmess` | 1658.9 MB/s (1538–1735) | N/A | N/A | 2655.0 MB/s (2505–2800) | N/A | N/A | 3.14 / N/A ms |
| `anytls` | 1772.4 MB/s (1338–2201) | N/A | N/A | 2480.3 MB/s (2096–2653) | N/A | N/A | 2.07 / N/A ms |
| `tuic` | 584.4 MB/s (577–600) | N/A | N/A | 627.7 MB/s (606–671) | N/A | N/A | 1.88 / N/A ms |
| `naive` | 1918.1 MB/s (1565–2023) | N/A | N/A | 1977.9 MB/s (1933–2200) | N/A | N/A | 2.72 / N/A ms |
| `http` | 5054.6 MB/s (4653–5459) | N/A | N/A | 6356.0 MB/s (6069–6591) | N/A | N/A | 2.43 / N/A ms |
| `socks` | 5497.4 MB/s (4418–5547) | N/A | N/A | 6061.7 MB/s (5621–6117) | N/A | N/A | 2.87 / N/A ms |
| `shadowtls` | 2748.8 MB/s (2678–3128) | N/A | N/A | 3359.8 MB/s (3107–3396) | N/A | N/A | 2.53 / N/A ms |
| `shadowtls-ss2022` | 2816.9 MB/s (2548–2981) | N/A | N/A | 3503.5 MB/s (3306–3519) | N/A | N/A | 2.63 / N/A ms |
| `shadowtls-snell-v6` | 2091.8 MB/s (2068–2250) | N/A | N/A | 3198.6 MB/s (2991–3270) | N/A | N/A | 3.31 / N/A ms |
| `shadowtls-vless-plain` | 994.9 MB/s (918–1035) | N/A | N/A | 5853.0 MB/s (5567–6518) | N/A | N/A | 2.89 / N/A ms |
| `shadowtls-vmess` | 1694.0 MB/s (1455–2040) | N/A | N/A | 2809.1 MB/s (2685–2829) | N/A | N/A | 2.41 / N/A ms |
| `shadowtls-trojan` | 2721.8 MB/s (2620–2781) | N/A | N/A | 3423.1 MB/s (3320–3434) | N/A | N/A | 4.43 / N/A ms |
| `trusttunnel-h2` | 1485.2 MB/s (1419–1590) | N/A | N/A | 2203.2 MB/s (1848–2238) | N/A | N/A | 2.66 / N/A ms |
| `trusttunnel-h3` | 599.0 MB/s (531–615) | N/A | N/A | 1064.9 MB/s (1057–1134) | N/A | N/A | 2.23 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2848.5 MB/s (2597–3047) | 919.5 MB/s (815–967) | +209.8% | 3300.0 MB/s (3130–3389) | 1827.0 MB/s (1802–1986) | +80.6% | 2.72 / 2.19 ms |
| `ss-chacha20` | 1396.3 MB/s (1268–1472) | 741.7 MB/s (707–798) | +88.3% | 1736.3 MB/s (1676–2043) | 1366.1 MB/s (1344–1431) | +27.1% | 2.42 / 2.91 ms |
| `ss-2022` | 3010.8 MB/s (2880–3234) | 1661.8 MB/s (1530–1810) | +81.2% | 3739.7 MB/s (3323–4013) | 2709.0 MB/s (2427–2805) | +38.0% | 2.85 / 3.11 ms |
| `ss-2022-multi` | 2968.1 MB/s (2917–3034) | 1661.6 MB/s (1586–1781) | +78.6% | 3644.1 MB/s (3237–3688) | 2488.3 MB/s (2451–2565) | +46.5% | 2.49 / 3.64 ms |
| `vless-plain` | 5294.5 MB/s (5165–5826) | 992.0 MB/s (943–1058) | +433.7% | 6086.0 MB/s (5717–6363) | 3362.2 MB/s (2793–3475) | +81.0% | 2.44 / 3.22 ms |
| `vless-tls-vision` | 2486.4 MB/s (2443–2545) | 967.4 MB/s (895–1071) | +157.0% | 3136.8 MB/s (3012–3496) | 1814.9 MB/s (1538–2030) | +72.8% | 5.29 / 9.96 ms |
| `vless-reality-vision` | 1380.8 MB/s (1326–1617) | N/A | N/A | 2788.7 MB/s (2180–2941) | N/A | N/A | 4.04 / N/A ms |
| `trojan-tls` | 2527.2 MB/s (2453–2770) | 1035.4 MB/s (950–1120) | +144.1% | 3386.5 MB/s (2945–3420) | 1831.3 MB/s (1697–1952) | +84.9% | 4.67 / 8.92 ms |
| `hysteria2` | 783.7 MB/s (689–810) | 534.2 MB/s (513–542) | +46.7% | 753.7 MB/s (718–767) | 468.5 MB/s (436–476) | +60.9% | 2.62 / 3.81 ms |
| `snell-v6` | 2140.9 MB/s (2120–2165) | 783.1 MB/s (714–878) | +173.4% | 3132.9 MB/s (2688–3310) | 1485.9 MB/s (1364–1545) | +110.8% | 2.65 / 4.51 ms |
| `vmess` | 1658.9 MB/s (1538–1735) | 800.1 MB/s (772–889) | +107.3% | 2655.0 MB/s (2505–2800) | 1654.9 MB/s (1302–1687) | +60.4% | 3.14 / 2.45 ms |
| `anytls` | 1772.4 MB/s (1338–2201) | 1742.6 MB/s (1607–1811) | +1.7% | 2480.3 MB/s (2096–2653) | 2168.6 MB/s (2122–2346) | +14.4% | 2.07 / 3.83 ms |
| `tuic` | 584.4 MB/s (577–600) | 447.6 MB/s (436–462) | +30.6% | 627.7 MB/s (606–671) | 446.8 MB/s (411–466) | +40.5% | 1.88 / 3.01 ms |
| `naive` | 1918.1 MB/s (1565–2023) | N/A | N/A | 1977.9 MB/s (1933–2200) | N/A | N/A | 2.72 / N/A ms |
| `http` | 5054.6 MB/s (4653–5459) | 5114.0 MB/s (4579–5497) | -1.2% | 6356.0 MB/s (6069–6591) | 2961.4 MB/s (2636–5861) | +114.6% | 2.43 / 3.07 ms |
| `socks` | 5497.4 MB/s (4418–5547) | 893.1 MB/s (813–980) | +515.6% | 6061.7 MB/s (5621–6117) | 2804.1 MB/s (2564–2921) | +116.2% | 2.87 / 3.17 ms |
| `shadowtls` | 2748.8 MB/s (2678–3128) | 590.3 MB/s (576–605) | +365.7% | 3359.8 MB/s (3107–3396) | 983.7 MB/s (953–1004) | +241.5% | 2.53 / 17.35 ms |
| `shadowtls-ss2022` | 2816.9 MB/s (2548–2981) | 761.9 MB/s (734–794) | +269.7% | 3503.5 MB/s (3306–3519) | 1059.5 MB/s (1007–1131) | +230.7% | 2.63 / 18.05 ms |
| `shadowtls-snell-v6` | 2091.8 MB/s (2068–2250) | 547.5 MB/s (535–569) | +282.1% | 3198.6 MB/s (2991–3270) | 922.4 MB/s (907–950) | +246.8% | 3.31 / 18.08 ms |
| `shadowtls-vless-plain` | 994.9 MB/s (918–1035) | 658.4 MB/s (648–674) | +51.1% | 5853.0 MB/s (5567–6518) | 1129.8 MB/s (1026–1206) | +418.0% | 2.89 / 18.33 ms |
| `shadowtls-vmess` | 1694.0 MB/s (1455–2040) | 570.3 MB/s (529–575) | +197.0% | 2809.1 MB/s (2685–2829) | 950.7 MB/s (926–999) | +195.5% | 2.41 / 18.89 ms |
| `shadowtls-trojan` | 2721.8 MB/s (2620–2781) | 569.3 MB/s (560–613) | +378.1% | 3423.1 MB/s (3320–3434) | 935.3 MB/s (896–956) | +266.0% | 4.43 / 21.17 ms |
| `trusttunnel-h2` | 1485.2 MB/s (1419–1590) | N/A | N/A | 2203.2 MB/s (1848–2238) | N/A | N/A | 2.66 / N/A ms |
| `trusttunnel-h3` | 599.0 MB/s (531–615) | N/A | N/A | 1064.9 MB/s (1057–1134) | N/A | N/A | 2.23 / N/A ms |
