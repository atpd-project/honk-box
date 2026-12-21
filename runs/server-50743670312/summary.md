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
| `ss-aes256` | **2599.9 MB/s (2266–2625)** | 1280.1 MB/s (1138–1365) | +103.1% | **3179.7 MB/s (2928–3247)** | 1958.3 MB/s (1815–2047) | +62.4% | 2.21 / 3.32 ms |
| `ss-chacha20` | **1366.4 MB/s (1290–1381)** | 910.0 MB/s (776–958) | +50.2% | **1542.5 MB/s (1475–1708)** | 1338.5 MB/s (1232–1347) | +15.2% | 2.32 / 3.90 ms |
| `ss-2022` | **1968.0 MB/s (1803–2240)** | 2039.9 MB/s (1594–2113) | -3.5% | **2795.3 MB/s (2520–2988)** | 2446.7 MB/s (2364–2666) | +14.2% | 2.52 / 3.83 ms |
| `ss-2022-multi` | **2260.4 MB/s (2122–2317)** | 1988.3 MB/s (1571–2007) | +13.7% | **2863.6 MB/s (2698–2932)** | 2495.3 MB/s (2233–2681) | +14.8% | 2.36 / 2.73 ms |
| `vless-plain` | **5543.7 MB/s (4827–5844)** | 3365.7 MB/s (2845–3846) | +64.7% | **6415.2 MB/s (5953–6938)** | 4622.4 MB/s (3806–4897) | +38.8% | 2.16 / 2.89 ms |
| `vless-tls-vision` | **2249.7 MB/s (2085–2419)** | 1293.6 MB/s (1223–1405) | +73.9% | **2974.8 MB/s (2880–3029)** | 1823.5 MB/s (1788–1890) | +63.1% | 4.95 / 10.81 ms |
| `vless-reality-vision` | **2228.8 MB/s (1876–2463)** | 1201.7 MB/s (1113–1329) | +85.5% | **2897.8 MB/s (2773–2988)** | 1758.1 MB/s (1615–1860) | +64.8% | 5.20 / 22.64 ms |
| `trojan-tls` | **2283.2 MB/s (2179–2352)** | 1281.2 MB/s (1229–1555) | +78.2% | **3176.2 MB/s (3047–3253)** | 2030.4 MB/s (1938–2090) | +56.4% | 5.21 / 11.05 ms |
| `hysteria2` | **870.5 MB/s (794–951)** | 556.5 MB/s (495–577) | +56.4% | **887.7 MB/s (880–900)** | 486.9 MB/s (480–505) | +82.3% | 2.08 / 3.57 ms |
| `snell-v6` | **2218.9 MB/s (2081–2323)** | 1084.4 MB/s (905–1100) | +104.6% | **2857.9 MB/s (2721–2900)** | 1654.5 MB/s (1486–1679) | +72.7% | 3.04 / 3.18 ms |
| `vmess` | **1818.6 MB/s (1549–2012)** | 1300.7 MB/s (1221–1338) | +39.8% | **2565.6 MB/s (2479–2675)** | 1940.9 MB/s (1766–2009) | +32.2% | 2.34 / 3.63 ms |
| `anytls` | **1805.1 MB/s (1254–2265)** | 1322.9 MB/s (1250–1454) | +36.5% | **2479.4 MB/s (2342–2585)** | 2152.4 MB/s (1917–2358) | +15.2% | 2.08 / 4.72 ms |
| `tuic` | **714.5 MB/s (662–726)** | 552.7 MB/s (535–589) | +29.3% | **713.5 MB/s (687–726)** | 521.0 MB/s (512–529) | +37.0% | 2.27 / 2.20 ms |
| `naive` | **1700.3 MB/s (1372–1940)** | 901.1 MB/s (863–924) | +88.7% | **1962.7 MB/s (1869–2071)** | 1038.2 MB/s (945–1100) | +89.1% | 2.68 / 3.25 ms |
| `http` | **5162.8 MB/s (4602–5619)** | 4851.9 MB/s (4148–5208) | +6.4% | **5633.7 MB/s (5196–6476)** | 6059.7 MB/s (4986–6575) | -7.0% | 2.06 / 3.25 ms |
| `socks` | **4909.0 MB/s (4322–5326)** | 4958.9 MB/s (3798–5222) | -1.0% | **6327.6 MB/s (5613–6682)** | 6197.8 MB/s (5981–6366) | +2.1% | 2.21 / 2.78 ms |
| `shadowtls` | **2200.0 MB/s (2158–2519)** | 530.4 MB/s (485–613) | +314.8% | **3306.7 MB/s (3068–3572)** | 841.4 MB/s (781–869) | +293.0% | 2.38 / 22.24 ms |
| `shadowtls-ss2022` | **1827.9 MB/s (1702–1965)** | 739.2 MB/s (591–769) | +147.3% | **2920.2 MB/s (2645–2968)** | 1040.0 MB/s (985–1079) | +180.8% | 2.32 / 23.18 ms |
| `shadowtls-snell-v6` | **2185.2 MB/s (1906–2309)** | 608.6 MB/s (593–653) | +259.0% | **2615.7 MB/s (2519–2925)** | 897.9 MB/s (848–939) | +191.3% | 2.31 / 22.52 ms |
| `shadowtls-vless-plain` | **5090.6 MB/s (4942–5524)** | 836.4 MB/s (737–854) | +508.6% | **6046.7 MB/s (5694–6710)** | 1220.4 MB/s (1180–1280) | +395.5% | 2.45 / 18.11 ms |
| `shadowtls-vmess` | **1812.1 MB/s (1758–2033)** | 640.2 MB/s (592–652) | +183.0% | **2649.4 MB/s (2563–2791)** | 874.7 MB/s (849–901) | +202.9% | 2.44 / 19.87 ms |
| `shadowtls-trojan` | **2470.3 MB/s (2040–2679)** | 657.0 MB/s (561–713) | +276.0% | **3241.3 MB/s (2913–3290)** | 961.4 MB/s (944–990) | +237.1% | 4.55 / 28.03 ms |
| `trusttunnel-h2` | **1679.3 MB/s (1563–1761)** | - | - | **2452.2 MB/s (2315–2529)** | - | - | 2.65 / - ms |
| `trusttunnel-h3` | **738.2 MB/s (669–754)** | - | - | **1149.2 MB/s (1116–1226)** | - | - | 2.47 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2599.9 MB/s (2266–2625) | 1378.0 MB/s (1332–1616) | +88.7% | 3179.7 MB/s (2928–3247) | 2698.6 MB/s (2541–2754) | +17.8% |
| `ss-chacha20` | 1366.4 MB/s (1290–1381) | 931.4 MB/s (851–1076) | +46.7% | 1542.5 MB/s (1475–1708) | 1535.4 MB/s (1493–1587) | +0.5% |
| `ss-2022` | 1968.0 MB/s (1803–2240) | 2036.4 MB/s (1739–2145) | -3.4% | 2795.3 MB/s (2520–2988) | 2878.4 MB/s (2728–2961) | -2.9% |
| `ss-2022-multi` | 2260.4 MB/s (2122–2317) | N/A | N/A | 2863.6 MB/s (2698–2932) | N/A | N/A |
| `vless-plain` | 5543.7 MB/s (4827–5844) | 4071.2 MB/s (3766–4232) | +36.2% | 6415.2 MB/s (5953–6938) | 5749.6 MB/s (5078–5869) | +11.6% |
| `vless-tls-vision` | 2249.7 MB/s (2085–2419) | 1706.9 MB/s (1641–2133) | +31.8% | 2974.8 MB/s (2880–3029) | 2702.6 MB/s (2554–2807) | +10.1% |
| `vless-reality-vision` | 2228.8 MB/s (1876–2463) | 1547.0 MB/s (1446–1614) | +44.1% | 2897.8 MB/s (2773–2988) | 2337.0 MB/s (2320–2425) | +24.0% |
| `trojan-tls` | 2283.2 MB/s (2179–2352) | 1934.3 MB/s (1667–2162) | +18.0% | 3176.2 MB/s (3047–3253) | 2786.3 MB/s (2635–3001) | +14.0% |
| `hysteria2` | 870.5 MB/s (794–951) | 650.4 MB/s (613–656) | +33.8% | 887.7 MB/s (880–900) | 702.6 MB/s (690–704) | +26.3% |
| `snell-v6` | 2218.9 MB/s (2081–2323) | 1366.6 MB/s (1254–1424) | +62.4% | 2857.9 MB/s (2721–2900) | 2324.9 MB/s (2187–2340) | +22.9% |
| `vmess` | 1818.6 MB/s (1549–2012) | N/A | N/A | 2565.6 MB/s (2479–2675) | N/A | N/A |
| `anytls` | 1805.1 MB/s (1254–2265) | N/A | N/A | 2479.4 MB/s (2342–2585) | N/A | N/A |
| `tuic` | 714.5 MB/s (662–726) | N/A | N/A | 713.5 MB/s (687–726) | N/A | N/A |
| `naive` | 1700.3 MB/s (1372–1940) | N/A | N/A | 1962.7 MB/s (1869–2071) | N/A | N/A |
| `http` | 5162.8 MB/s (4602–5619) | N/A | N/A | 5633.7 MB/s (5196–6476) | N/A | N/A |
| `socks` | 4909.0 MB/s (4322–5326) | N/A | N/A | 6327.6 MB/s (5613–6682) | N/A | N/A |
| `shadowtls` | 2200.0 MB/s (2158–2519) | N/A | N/A | 3306.7 MB/s (3068–3572) | N/A | N/A |
| `shadowtls-ss2022` | 1827.9 MB/s (1702–1965) | N/A | N/A | 2920.2 MB/s (2645–2968) | N/A | N/A |
| `shadowtls-snell-v6` | 2185.2 MB/s (1906–2309) | N/A | N/A | 2615.7 MB/s (2519–2925) | N/A | N/A |
| `shadowtls-vless-plain` | 5090.6 MB/s (4942–5524) | N/A | N/A | 6046.7 MB/s (5694–6710) | N/A | N/A |
| `shadowtls-vmess` | 1812.1 MB/s (1758–2033) | N/A | N/A | 2649.4 MB/s (2563–2791) | N/A | N/A |
| `shadowtls-trojan` | 2470.3 MB/s (2040–2679) | N/A | N/A | 3241.3 MB/s (2913–3290) | N/A | N/A |
| `trusttunnel-h2` | 1679.3 MB/s (1563–1761) | N/A | N/A | 2452.2 MB/s (2315–2529) | N/A | N/A |
| `trusttunnel-h3` | 738.2 MB/s (669–754) | N/A | N/A | 1149.2 MB/s (1116–1226) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1679.3 MB/s (1563–1761) | 858.5 MB/s (763–902) | +95.6% | 2452.2 MB/s (2315–2529) | 986.4 MB/s (932–1005) | +148.6% | 2.65 / 2.62 ms | 0.531 / 2.031 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2599.9 MB/s (2266–2625) | 2203.2 MB/s (1698–2449) | +18.0% | 3179.7 MB/s (2928–3247) | 2928.7 MB/s (2825–3027) | +8.6% | 2.21 / 2.28 ms |
| `ss-chacha20` | 1366.4 MB/s (1290–1381) | 1016.5 MB/s (877–1196) | +34.4% | 1542.5 MB/s (1475–1708) | 1487.4 MB/s (1425–1621) | +3.7% | 2.32 / 2.51 ms |
| `ss-2022` | 1968.0 MB/s (1803–2240) | 2237.3 MB/s (2043–2377) | -12.0% | 2795.3 MB/s (2520–2988) | 3391.9 MB/s (2994–3505) | -17.6% | 2.52 / 2.31 ms |
| `ss-2022-multi` | 2260.4 MB/s (2122–2317) | 2328.4 MB/s (2101–2584) | -2.9% | 2863.6 MB/s (2698–2932) | 3182.8 MB/s (3110–3424) | -10.0% | 2.36 / 2.31 ms |
| `vless-plain` | 5543.7 MB/s (4827–5844) | 2193.7 MB/s (2098–2973) | +152.7% | 6415.2 MB/s (5953–6938) | 4425.9 MB/s (4180–4867) | +44.9% | 2.16 / 2.43 ms |
| `vless-tls-vision` | 2249.7 MB/s (2085–2419) | 1841.8 MB/s (1683–1969) | +22.1% | 2974.8 MB/s (2880–3029) | 2745.0 MB/s (2580–2797) | +8.4% | 4.95 / 5.81 ms |
| `vless-reality-vision` | 2228.8 MB/s (1876–2463) | N/A | N/A | 2897.8 MB/s (2773–2988) | N/A | N/A | 5.20 / N/A ms |
| `trojan-tls` | 2283.2 MB/s (2179–2352) | 2210.9 MB/s (1988–2473) | +3.3% | 3176.2 MB/s (3047–3253) | 2862.7 MB/s (2748–2934) | +10.9% | 5.21 / 4.88 ms |
| `hysteria2` | 870.5 MB/s (794–951) | 864.9 MB/s (761–909) | +0.6% | 887.7 MB/s (880–900) | 861.8 MB/s (824–869) | +3.0% | 2.08 / 2.37 ms |
| `snell-v6` | 2218.9 MB/s (2081–2323) | 2113.0 MB/s (1676–2248) | +5.0% | 2857.9 MB/s (2721–2900) | 2641.6 MB/s (2546–2717) | +8.2% | 3.04 / 2.67 ms |
| `vmess` | 1818.6 MB/s (1549–2012) | N/A | N/A | 2565.6 MB/s (2479–2675) | N/A | N/A | 2.34 / N/A ms |
| `anytls` | 1805.1 MB/s (1254–2265) | N/A | N/A | 2479.4 MB/s (2342–2585) | N/A | N/A | 2.08 / N/A ms |
| `tuic` | 714.5 MB/s (662–726) | N/A | N/A | 713.5 MB/s (687–726) | N/A | N/A | 2.27 / N/A ms |
| `naive` | 1700.3 MB/s (1372–1940) | N/A | N/A | 1962.7 MB/s (1869–2071) | N/A | N/A | 2.68 / N/A ms |
| `http` | 5162.8 MB/s (4602–5619) | N/A | N/A | 5633.7 MB/s (5196–6476) | N/A | N/A | 2.06 / N/A ms |
| `socks` | 4909.0 MB/s (4322–5326) | N/A | N/A | 6327.6 MB/s (5613–6682) | N/A | N/A | 2.21 / N/A ms |
| `shadowtls` | 2200.0 MB/s (2158–2519) | N/A | N/A | 3306.7 MB/s (3068–3572) | N/A | N/A | 2.38 / N/A ms |
| `shadowtls-ss2022` | 1827.9 MB/s (1702–1965) | N/A | N/A | 2920.2 MB/s (2645–2968) | N/A | N/A | 2.32 / N/A ms |
| `shadowtls-snell-v6` | 2185.2 MB/s (1906–2309) | N/A | N/A | 2615.7 MB/s (2519–2925) | N/A | N/A | 2.31 / N/A ms |
| `shadowtls-vless-plain` | 5090.6 MB/s (4942–5524) | N/A | N/A | 6046.7 MB/s (5694–6710) | N/A | N/A | 2.45 / N/A ms |
| `shadowtls-vmess` | 1812.1 MB/s (1758–2033) | N/A | N/A | 2649.4 MB/s (2563–2791) | N/A | N/A | 2.44 / N/A ms |
| `shadowtls-trojan` | 2470.3 MB/s (2040–2679) | N/A | N/A | 3241.3 MB/s (2913–3290) | N/A | N/A | 4.55 / N/A ms |
| `trusttunnel-h2` | 1679.3 MB/s (1563–1761) | N/A | N/A | 2452.2 MB/s (2315–2529) | N/A | N/A | 2.65 / N/A ms |
| `trusttunnel-h3` | 738.2 MB/s (669–754) | N/A | N/A | 1149.2 MB/s (1116–1226) | N/A | N/A | 2.47 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2599.9 MB/s (2266–2625) | 1305.0 MB/s (1220–1422) | +99.2% | 3179.7 MB/s (2928–3247) | 2332.8 MB/s (2255–2397) | +36.3% | 2.21 / 2.31 ms |
| `ss-chacha20` | 1366.4 MB/s (1290–1381) | 988.6 MB/s (939–1072) | +38.2% | 1542.5 MB/s (1475–1708) | 1481.2 MB/s (1436–1526) | +4.1% | 2.32 / 2.46 ms |
| `ss-2022` | 1968.0 MB/s (1803–2240) | 1871.3 MB/s (1684–1962) | +5.2% | 2795.3 MB/s (2520–2988) | 2972.4 MB/s (2683–3062) | -6.0% | 2.52 / 3.14 ms |
| `ss-2022-multi` | 2260.4 MB/s (2122–2317) | 1831.2 MB/s (1697–2173) | +23.4% | 2863.6 MB/s (2698–2932) | 3082.7 MB/s (2454–3140) | -7.1% | 2.36 / 2.73 ms |
| `vless-plain` | 5543.7 MB/s (4827–5844) | 4582.7 MB/s (4442–5362) | +21.0% | 6415.2 MB/s (5953–6938) | 6153.0 MB/s (5250–6408) | +4.3% | 2.16 / 2.46 ms |
| `vless-tls-vision` | 2249.7 MB/s (2085–2419) | 1430.1 MB/s (1318–1484) | +57.3% | 2974.8 MB/s (2880–3029) | 2272.2 MB/s (2165–2312) | +30.9% | 4.95 / 9.39 ms |
| `vless-reality-vision` | 2228.8 MB/s (1876–2463) | N/A | N/A | 2897.8 MB/s (2773–2988) | N/A | N/A | 5.20 / N/A ms |
| `trojan-tls` | 2283.2 MB/s (2179–2352) | 1366.7 MB/s (1345–1421) | +67.1% | 3176.2 MB/s (3047–3253) | 2158.4 MB/s (1708–2345) | +47.2% | 5.21 / 4.91 ms |
| `hysteria2` | 870.5 MB/s (794–951) | 610.8 MB/s (576–628) | +42.5% | 887.7 MB/s (880–900) | 537.3 MB/s (519–557) | +65.2% | 2.08 / 3.06 ms |
| `snell-v6` | 2218.9 MB/s (2081–2323) | 1256.6 MB/s (1216–1304) | +76.6% | 2857.9 MB/s (2721–2900) | 2114.9 MB/s (2054–2155) | +35.1% | 3.04 / 3.91 ms |
| `vmess` | 1818.6 MB/s (1549–2012) | 1239.1 MB/s (1195–1299) | +46.8% | 2565.6 MB/s (2479–2675) | 2100.9 MB/s (1925–2311) | +22.1% | 2.34 / 3.55 ms |
| `anytls` | 1805.1 MB/s (1254–2265) | 1730.5 MB/s (1328–1734) | +4.3% | 2479.4 MB/s (2342–2585) | 2286.0 MB/s (1941–2331) | +8.5% | 2.08 / 5.27 ms |
| `tuic` | 714.5 MB/s (662–726) | 501.1 MB/s (460–504) | +42.6% | 713.5 MB/s (687–726) | 484.3 MB/s (469–494) | +47.3% | 2.27 / 3.12 ms |
| `naive` | 1700.3 MB/s (1372–1940) | N/A | N/A | 1962.7 MB/s (1869–2071) | N/A | N/A | 2.68 / N/A ms |
| `http` | 5162.8 MB/s (4602–5619) | 5220.2 MB/s (3945–5623) | -1.1% | 5633.7 MB/s (5196–6476) | 6517.4 MB/s (6066–6688) | -13.6% | 2.06 / 2.89 ms |
| `socks` | 4909.0 MB/s (4322–5326) | 1743.9 MB/s (1659–1836) | +181.5% | 6327.6 MB/s (5613–6682) | 5855.7 MB/s (4283–6750) | +8.1% | 2.21 / 2.88 ms |
| `shadowtls` | 2200.0 MB/s (2158–2519) | 730.2 MB/s (684–776) | +201.3% | 3306.7 MB/s (3068–3572) | 995.6 MB/s (985–1046) | +232.1% | 2.38 / 18.34 ms |
| `shadowtls-ss2022` | 1827.9 MB/s (1702–1965) | 837.0 MB/s (795–865) | +118.4% | 2920.2 MB/s (2645–2968) | 1129.6 MB/s (1105–1149) | +158.5% | 2.32 / 18.54 ms |
| `shadowtls-snell-v6` | 2185.2 MB/s (1906–2309) | 676.3 MB/s (640–725) | +223.1% | 2615.7 MB/s (2519–2925) | 944.9 MB/s (905–966) | +176.8% | 2.31 / 20.49 ms |
| `shadowtls-vless-plain` | 5090.6 MB/s (4942–5524) | 826.2 MB/s (762–890) | +516.2% | 6046.7 MB/s (5694–6710) | 1194.1 MB/s (1121–1243) | +406.4% | 2.45 / 19.81 ms |
| `shadowtls-vmess` | 1812.1 MB/s (1758–2033) | 690.7 MB/s (687–759) | +162.4% | 2649.4 MB/s (2563–2791) | 997.6 MB/s (940–1010) | +165.6% | 2.44 / 19.29 ms |
| `shadowtls-trojan` | 2470.3 MB/s (2040–2679) | 690.4 MB/s (658–738) | +257.8% | 3241.3 MB/s (2913–3290) | 986.6 MB/s (964–1037) | +228.5% | 4.55 / 21.76 ms |
| `trusttunnel-h2` | 1679.3 MB/s (1563–1761) | N/A | N/A | 2452.2 MB/s (2315–2529) | N/A | N/A | 2.65 / N/A ms |
| `trusttunnel-h3` | 738.2 MB/s (669–754) | N/A | N/A | 1149.2 MB/s (1116–1226) | N/A | N/A | 2.47 / N/A ms |
