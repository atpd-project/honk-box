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
| `ss-aes256` | **2509.5 MB/s (2305–2810)** | 1332.0 MB/s (1210–1356) | +88.4% | **3223.3 MB/s (3011–3379)** | 1856.4 MB/s (1748–1964) | +73.6% | 2.03 / 2.83 ms |
| `ss-chacha20` | **1386.6 MB/s (1108–1398)** | 959.6 MB/s (945–1010) | +44.5% | **1587.3 MB/s (1379–1632)** | 1314.7 MB/s (1233–1350) | +20.7% | 2.17 / 3.72 ms |
| `ss-2022` | **1794.2 MB/s (1706–2008)** | 2053.1 MB/s (1970–2254) | -12.6% | **2836.7 MB/s (2761–2932)** | 2490.5 MB/s (2353–2806) | +13.9% | 2.17 / 2.52 ms |
| `ss-2022-multi` | **1792.5 MB/s (1753–2196)** | 2000.7 MB/s (1888–2087) | -10.4% | **2863.7 MB/s (2707–2911)** | 2449.7 MB/s (2331–2563) | +16.9% | 2.19 / 3.29 ms |
| `vless-plain` | **6177.5 MB/s (4977–6296)** | 3470.9 MB/s (2938–3788) | +78.0% | **7025.3 MB/s (6366–7204)** | 4559.0 MB/s (4464–5073) | +54.1% | 2.09 / 3.14 ms |
| `vless-tls-vision` | **2347.4 MB/s (2074–2384)** | 1410.4 MB/s (1302–1554) | +66.4% | **2885.2 MB/s (2768–3033)** | 1914.4 MB/s (1754–2011) | +50.7% | 4.94 / 5.93 ms |
| `vless-reality-vision` | **2150.1 MB/s (2042–2184)** | 1363.1 MB/s (1209–1459) | +57.7% | **2872.9 MB/s (2807–2985)** | 1683.4 MB/s (1531–1841) | +70.7% | 6.26 / 24.12 ms |
| `trojan-tls` | **2487.1 MB/s (2478–2648)** | 1480.4 MB/s (1388–1593) | +68.0% | **3298.0 MB/s (3170–3322)** | 2021.1 MB/s (1954–2060) | +63.2% | 3.94 / 5.95 ms |
| `hysteria2` | **923.9 MB/s (826–945)** | 552.9 MB/s (537–585) | +67.1% | **938.6 MB/s (918–954)** | 482.7 MB/s (474–515) | +94.5% | 2.35 / 3.07 ms |
| `snell-v6` | **2371.2 MB/s (2089–2459)** | 1057.3 MB/s (992–1146) | +124.3% | **2909.7 MB/s (2825–2951)** | 1624.4 MB/s (1495–1647) | +79.1% | 2.73 / 3.42 ms |
| `vmess` | **2004.3 MB/s (1894–2147)** | 1289.5 MB/s (1148–1353) | +55.4% | **2665.3 MB/s (2505–2675)** | 1920.8 MB/s (1649–2055) | +38.8% | 2.51 / 3.96 ms |
| `anytls` | **1595.7 MB/s (1249–2150)** | 1313.1 MB/s (1225–1513) | +21.5% | **2511.6 MB/s (2209–2535)** | 2194.7 MB/s (1993–2261) | +14.4% | 2.75 / 6.01 ms |
| `tuic` | **718.6 MB/s (712–767)** | 553.2 MB/s (541–557) | +29.9% | **711.3 MB/s (699–742)** | 479.4 MB/s (469–502) | +48.4% | 2.31 / 2.73 ms |
| `naive` | **1760.6 MB/s (1524–1830)** | 879.0 MB/s (850–892) | +100.3% | **1873.9 MB/s (1859–2049)** | 1092.6 MB/s (901–1127) | +71.5% | 2.60 / 5.00 ms |
| `http` | **6253.3 MB/s (5643–6424)** | 5160.8 MB/s (4550–5311) | +21.2% | **6872.9 MB/s (6378–7089)** | 6451.7 MB/s (6118–6643) | +6.5% | 2.48 / 3.53 ms |
| `socks` | **5383.5 MB/s (5223–6127)** | 5153.3 MB/s (4237–5369) | +4.5% | **7230.5 MB/s (6720–7505)** | 5860.3 MB/s (5558–6213) | +23.4% | 2.49 / 3.24 ms |
| `shadowtls` | **2826.2 MB/s (2658–2968)** | 517.3 MB/s (498–624) | +446.3% | **3296.0 MB/s (3276–3318)** | 852.2 MB/s (804–895) | +286.7% | 2.28 / 35.99 ms |
| `shadowtls-ss2022` | **2004.6 MB/s (1981–2054)** | 754.0 MB/s (558–790) | +165.9% | **2877.6 MB/s (2590–3025)** | 1007.2 MB/s (984–1029) | +185.7% | 2.12 / 35.83 ms |
| `shadowtls-snell-v6` | **2421.9 MB/s (2264–2472)** | 654.2 MB/s (579–674) | +270.2% | **2915.4 MB/s (2824–2931)** | 918.1 MB/s (841–961) | +217.6% | 2.60 / 32.37 ms |
| `shadowtls-vless-plain` | **5981.0 MB/s (5658–6130)** | 821.4 MB/s (725–900) | +628.2% | **6997.0 MB/s (5698–7112)** | 1244.4 MB/s (1224–1319) | +462.3% | 2.16 / 34.63 ms |
| `shadowtls-vmess` | **2064.3 MB/s (1785–2160)** | 638.0 MB/s (490–659) | +223.6% | **2604.9 MB/s (2506–2688)** | 854.2 MB/s (844–884) | +205.0% | 2.33 / 30.94 ms |
| `shadowtls-trojan` | **2777.8 MB/s (2379–2852)** | 716.2 MB/s (557–729) | +287.9% | **3190.3 MB/s (3010–3250)** | 953.6 MB/s (914–976) | +234.6% | 3.67 / 36.48 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2509.5 MB/s (2305–2810) | 1517.2 MB/s (1494–1700) | +65.4% | 3223.3 MB/s (3011–3379) | 2619.1 MB/s (2576–2742) | +23.1% |
| `ss-chacha20` | 1386.6 MB/s (1108–1398) | 860.9 MB/s (853–1042) | +61.1% | 1587.3 MB/s (1379–1632) | 1555.2 MB/s (1530–1640) | +2.1% |
| `ss-2022` | 1794.2 MB/s (1706–2008) | 1896.0 MB/s (1696–2031) | -5.4% | 2836.7 MB/s (2761–2932) | 2779.3 MB/s (2590–2918) | +2.1% |
| `ss-2022-multi` | 1792.5 MB/s (1753–2196) | N/A | N/A | 2863.7 MB/s (2707–2911) | N/A | N/A |
| `vless-plain` | 6177.5 MB/s (4977–6296) | 3959.8 MB/s (3920–4029) | +56.0% | 7025.3 MB/s (6366–7204) | 5613.2 MB/s (4933–6042) | +25.2% |
| `vless-tls-vision` | 2347.4 MB/s (2074–2384) | 1957.1 MB/s (1807–2175) | +19.9% | 2885.2 MB/s (2768–3033) | 2706.8 MB/s (2666–2859) | +6.6% |
| `vless-reality-vision` | 2150.1 MB/s (2042–2184) | N/A | N/A | 2872.9 MB/s (2807–2985) | N/A | N/A |
| `trojan-tls` | 2487.1 MB/s (2478–2648) | 2043.1 MB/s (1722–2129) | +21.7% | 3298.0 MB/s (3170–3322) | 2809.1 MB/s (2749–2974) | +17.4% |
| `hysteria2` | 923.9 MB/s (826–945) | 659.5 MB/s (628–663) | +40.1% | 938.6 MB/s (918–954) | 700.6 MB/s (698–705) | +34.0% |
| `snell-v6` | 2371.2 MB/s (2089–2459) | 1329.9 MB/s (1240–1414) | +78.3% | 2909.7 MB/s (2825–2951) | 2344.5 MB/s (2060–2430) | +24.1% |
| `vmess` | 2004.3 MB/s (1894–2147) | N/A | N/A | 2665.3 MB/s (2505–2675) | N/A | N/A |
| `anytls` | 1595.7 MB/s (1249–2150) | N/A | N/A | 2511.6 MB/s (2209–2535) | N/A | N/A |
| `tuic` | 718.6 MB/s (712–767) | N/A | N/A | 711.3 MB/s (699–742) | N/A | N/A |
| `naive` | 1760.6 MB/s (1524–1830) | N/A | N/A | 1873.9 MB/s (1859–2049) | N/A | N/A |
| `http` | 6253.3 MB/s (5643–6424) | N/A | N/A | 6872.9 MB/s (6378–7089) | N/A | N/A |
| `socks` | 5383.5 MB/s (5223–6127) | N/A | N/A | 7230.5 MB/s (6720–7505) | N/A | N/A |
| `shadowtls` | 2826.2 MB/s (2658–2968) | N/A | N/A | 3296.0 MB/s (3276–3318) | N/A | N/A |
| `shadowtls-ss2022` | 2004.6 MB/s (1981–2054) | N/A | N/A | 2877.6 MB/s (2590–3025) | N/A | N/A |
| `shadowtls-snell-v6` | 2421.9 MB/s (2264–2472) | N/A | N/A | 2915.4 MB/s (2824–2931) | N/A | N/A |
| `shadowtls-vless-plain` | 5981.0 MB/s (5658–6130) | N/A | N/A | 6997.0 MB/s (5698–7112) | N/A | N/A |
| `shadowtls-vmess` | 2064.3 MB/s (1785–2160) | N/A | N/A | 2604.9 MB/s (2506–2688) | N/A | N/A |
| `shadowtls-trojan` | 2777.8 MB/s (2379–2852) | N/A | N/A | 3190.3 MB/s (3010–3250) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2509.5 MB/s (2305–2810) | 2512.0 MB/s (1783–2581) | -0.1% | 3223.3 MB/s (3011–3379) | 2992.6 MB/s (2847–3075) | +7.7% | 2.03 / 2.49 ms |
| `ss-chacha20` | 1386.6 MB/s (1108–1398) | 1061.7 MB/s (911–1328) | +30.6% | 1587.3 MB/s (1379–1632) | 1534.5 MB/s (1516–1677) | +3.4% | 2.17 / 2.23 ms |
| `ss-2022` | 1794.2 MB/s (1706–2008) | 2283.3 MB/s (2266–3067) | -21.4% | 2836.7 MB/s (2761–2932) | 3305.3 MB/s (3149–3509) | -14.2% | 2.17 / 2.19 ms |
| `ss-2022-multi` | 1792.5 MB/s (1753–2196) | 2395.3 MB/s (2129–2669) | -25.2% | 2863.7 MB/s (2707–2911) | 3318.5 MB/s (3173–3533) | -13.7% | 2.19 / 2.36 ms |
| `vless-plain` | 6177.5 MB/s (4977–6296) | 3153.0 MB/s (2950–3840) | +95.9% | 7025.3 MB/s (6366–7204) | 4595.9 MB/s (4518–4839) | +52.9% | 2.09 / 2.17 ms |
| `vless-tls-vision` | 2347.4 MB/s (2074–2384) | 1779.3 MB/s (1694–2055) | +31.9% | 2885.2 MB/s (2768–3033) | 2818.5 MB/s (2615–2889) | +2.4% | 4.94 / 7.04 ms |
| `vless-reality-vision` | 2150.1 MB/s (2042–2184) | N/A | N/A | 2872.9 MB/s (2807–2985) | N/A | N/A | 6.26 / N/A ms |
| `trojan-tls` | 2487.1 MB/s (2478–2648) | 2296.0 MB/s (2250–2380) | +8.3% | 3298.0 MB/s (3170–3322) | 3036.9 MB/s (2980–3112) | +8.6% | 3.94 / 3.66 ms |
| `hysteria2` | 923.9 MB/s (826–945) | 900.3 MB/s (766–964) | +2.6% | 938.6 MB/s (918–954) | 901.5 MB/s (877–933) | +4.1% | 2.35 / 2.36 ms |
| `snell-v6` | 2371.2 MB/s (2089–2459) | 2203.0 MB/s (2068–2422) | +7.6% | 2909.7 MB/s (2825–2951) | 2632.2 MB/s (2552–2724) | +10.5% | 2.73 / 2.42 ms |
| `vmess` | 2004.3 MB/s (1894–2147) | N/A | N/A | 2665.3 MB/s (2505–2675) | N/A | N/A | 2.51 / N/A ms |
| `anytls` | 1595.7 MB/s (1249–2150) | N/A | N/A | 2511.6 MB/s (2209–2535) | N/A | N/A | 2.75 / N/A ms |
| `tuic` | 718.6 MB/s (712–767) | N/A | N/A | 711.3 MB/s (699–742) | N/A | N/A | 2.31 / N/A ms |
| `naive` | 1760.6 MB/s (1524–1830) | N/A | N/A | 1873.9 MB/s (1859–2049) | N/A | N/A | 2.60 / N/A ms |
| `http` | 6253.3 MB/s (5643–6424) | N/A | N/A | 6872.9 MB/s (6378–7089) | N/A | N/A | 2.48 / N/A ms |
| `socks` | 5383.5 MB/s (5223–6127) | N/A | N/A | 7230.5 MB/s (6720–7505) | N/A | N/A | 2.49 / N/A ms |
| `shadowtls` | 2826.2 MB/s (2658–2968) | N/A | N/A | 3296.0 MB/s (3276–3318) | N/A | N/A | 2.28 / N/A ms |
| `shadowtls-ss2022` | 2004.6 MB/s (1981–2054) | N/A | N/A | 2877.6 MB/s (2590–3025) | N/A | N/A | 2.12 / N/A ms |
| `shadowtls-snell-v6` | 2421.9 MB/s (2264–2472) | N/A | N/A | 2915.4 MB/s (2824–2931) | N/A | N/A | 2.60 / N/A ms |
| `shadowtls-vless-plain` | 5981.0 MB/s (5658–6130) | N/A | N/A | 6997.0 MB/s (5698–7112) | N/A | N/A | 2.16 / N/A ms |
| `shadowtls-vmess` | 2064.3 MB/s (1785–2160) | N/A | N/A | 2604.9 MB/s (2506–2688) | N/A | N/A | 2.33 / N/A ms |
| `shadowtls-trojan` | 2777.8 MB/s (2379–2852) | N/A | N/A | 3190.3 MB/s (3010–3250) | N/A | N/A | 3.67 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2509.5 MB/s (2305–2810) | 1447.3 MB/s (1414–1502) | +73.4% | 3223.3 MB/s (3011–3379) | 2283.4 MB/s (2230–2494) | +41.2% | 2.03 / 3.00 ms |
| `ss-chacha20` | 1386.6 MB/s (1108–1398) | 815.9 MB/s (809–827) | +70.0% | 1587.3 MB/s (1379–1632) | 1446.4 MB/s (1408–1518) | +9.7% | 2.17 / 2.43 ms |
| `ss-2022` | 1794.2 MB/s (1706–2008) | 1878.7 MB/s (1774–1982) | -4.5% | 2836.7 MB/s (2761–2932) | 3070.8 MB/s (2867–3138) | -7.6% | 2.17 / 2.97 ms |
| `ss-2022-multi` | 1792.5 MB/s (1753–2196) | 2360.9 MB/s (2078–2371) | -24.1% | 2863.7 MB/s (2707–2911) | 3000.6 MB/s (2845–3080) | -4.6% | 2.19 / 2.75 ms |
| `vless-plain` | 6177.5 MB/s (4977–6296) | 5619.8 MB/s (4725–5773) | +9.9% | 7025.3 MB/s (6366–7204) | 5235.5 MB/s (3210–5874) | +34.2% | 2.09 / 2.30 ms |
| `vless-tls-vision` | 2347.4 MB/s (2074–2384) | 1360.7 MB/s (1340–1508) | +72.5% | 2885.2 MB/s (2768–3033) | 2268.2 MB/s (2140–2318) | +27.2% | 4.94 / 10.25 ms |
| `vless-reality-vision` | 2150.1 MB/s (2042–2184) | N/A | N/A | 2872.9 MB/s (2807–2985) | N/A | N/A | 6.26 / N/A ms |
| `trojan-tls` | 2487.1 MB/s (2478–2648) | 1477.6 MB/s (1413–1480) | +68.3% | 3298.0 MB/s (3170–3322) | 2363.8 MB/s (2258–2481) | +39.5% | 3.94 / 7.06 ms |
| `hysteria2` | 923.9 MB/s (826–945) | 636.3 MB/s (590–665) | +45.2% | 938.6 MB/s (918–954) | 561.8 MB/s (553–578) | +67.1% | 2.35 / 2.72 ms |
| `snell-v6` | 2371.2 MB/s (2089–2459) | 1233.5 MB/s (1199–1457) | +92.2% | 2909.7 MB/s (2825–2951) | 2124.0 MB/s (1962–2240) | +37.0% | 2.73 / 3.53 ms |
| `vmess` | 2004.3 MB/s (1894–2147) | 1275.1 MB/s (1243–1340) | +57.2% | 2665.3 MB/s (2505–2675) | 2155.2 MB/s (2024–2314) | +23.7% | 2.51 / 2.98 ms |
| `anytls` | 1595.7 MB/s (1249–2150) | 1657.5 MB/s (1494–1777) | -3.7% | 2511.6 MB/s (2209–2535) | 2378.4 MB/s (2182–2440) | +5.6% | 2.75 / 4.98 ms |
| `tuic` | 718.6 MB/s (712–767) | 491.5 MB/s (480–505) | +46.2% | 711.3 MB/s (699–742) | 493.2 MB/s (478–501) | +44.2% | 2.31 / 2.27 ms |
| `naive` | 1760.6 MB/s (1524–1830) | N/A | N/A | 1873.9 MB/s (1859–2049) | N/A | N/A | 2.60 / N/A ms |
| `http` | 6253.3 MB/s (5643–6424) | 5185.2 MB/s (5028–5417) | +20.6% | 6872.9 MB/s (6378–7089) | 5471.1 MB/s (5037–6762) | +25.6% | 2.48 / 2.33 ms |
| `socks` | 5383.5 MB/s (5223–6127) | 5376.3 MB/s (4558–5679) | +0.1% | 7230.5 MB/s (6720–7505) | 4706.1 MB/s (4221–5865) | +53.6% | 2.49 / 2.63 ms |
| `shadowtls` | 2826.2 MB/s (2658–2968) | 680.2 MB/s (657–749) | +315.5% | 3296.0 MB/s (3276–3318) | 964.2 MB/s (949–1009) | +241.8% | 2.28 / 26.63 ms |
| `shadowtls-ss2022` | 2004.6 MB/s (1981–2054) | 770.3 MB/s (667–885) | +160.2% | 2877.6 MB/s (2590–3025) | 1099.5 MB/s (1051–1134) | +161.7% | 2.12 / 26.16 ms |
| `shadowtls-snell-v6` | 2421.9 MB/s (2264–2472) | 698.8 MB/s (659–724) | +246.6% | 2915.4 MB/s (2824–2931) | 942.7 MB/s (912–985) | +209.3% | 2.60 / 32.81 ms |
| `shadowtls-vless-plain` | 5981.0 MB/s (5658–6130) | 814.9 MB/s (706–846) | +634.0% | 6997.0 MB/s (5698–7112) | 1144.3 MB/s (1027–1173) | +511.5% | 2.16 / 30.79 ms |
| `shadowtls-vmess` | 2064.3 MB/s (1785–2160) | 715.6 MB/s (600–725) | +188.5% | 2604.9 MB/s (2506–2688) | 963.8 MB/s (937–983) | +170.3% | 2.33 / 28.83 ms |
| `shadowtls-trojan` | 2777.8 MB/s (2379–2852) | 699.0 MB/s (574–726) | +297.4% | 3190.3 MB/s (3010–3250) | 949.4 MB/s (938–999) | +236.0% | 3.67 / 37.47 ms |
