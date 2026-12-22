## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2405.2 MB/s (1847–2525)** | 935.1 MB/s (886–960) | +157.2% | **2808.7 MB/s (2542–2938)** | 1618.4 MB/s (1524–1695) | +73.5% | 3.13 / 4.59 ms |
| `ss-chacha20` | **1074.2 MB/s (934–1263)** | 644.3 MB/s (622–710) | +66.7% | **1445.5 MB/s (1336–1541)** | 1184.1 MB/s (1181–1284) | +22.1% | 2.70 / 3.04 ms |
| `ss-2022` | **2319.0 MB/s (1951–2371)** | 1453.4 MB/s (1290–1628) | +59.6% | **2924.9 MB/s (2915–3112)** | 2201.6 MB/s (2002–2285) | +32.9% | 2.70 / 4.74 ms |
| `ss-2022-multi` | **2537.1 MB/s (2270–2543)** | 1555.8 MB/s (1366–1710) | +63.1% | **2893.1 MB/s (2735–2996)** | 2199.7 MB/s (2112–2254) | +31.5% | 2.93 / 4.71 ms |
| `vless-plain` | **4210.1 MB/s (3931–4506)** | 2908.8 MB/s (2560–3151) | +44.7% | **5845.9 MB/s (5267–6616)** | 3885.9 MB/s (3339–4134) | +50.4% | 2.89 / 3.15 ms |
| `vless-tls-vision` | **2099.4 MB/s (1797–2227)** | 1006.0 MB/s (966–1040) | +108.7% | **2633.9 MB/s (2418–2677)** | 1661.5 MB/s (1568–1725) | +58.5% | 5.51 / 6.29 ms |
| `vless-reality-vision` | **1954.2 MB/s (1748–2110)** | 936.8 MB/s (885–962) | +108.6% | **2591.7 MB/s (2514–2685)** | 1525.4 MB/s (1474–1572) | +69.9% | 7.24 / 26.25 ms |
| `trojan-tls` | **2173.3 MB/s (1901–2342)** | 984.3 MB/s (923–1020) | +120.8% | **2757.5 MB/s (2691–2908)** | 1691.0 MB/s (1657–1785) | +63.1% | 8.23 / 10.56 ms |
| `hysteria2` | **646.1 MB/s (617–737)** | 512.1 MB/s (487–535) | +26.2% | **724.5 MB/s (695–750)** | 439.2 MB/s (419–460) | +64.9% | 2.84 / 4.52 ms |
| `snell-v6` | **2170.5 MB/s (1966–2261)** | 772.8 MB/s (750–828) | +180.9% | **2536.2 MB/s (2408–2568)** | 1331.0 MB/s (1221–1451) | +90.6% | 2.88 / 4.70 ms |
| `vmess` | **1601.0 MB/s (1569–1634)** | 940.5 MB/s (864–960) | +70.2% | **2202.5 MB/s (2001–2267)** | 1638.4 MB/s (1587–1823) | +34.4% | 2.81 / 3.65 ms |
| `anytls` | **1461.6 MB/s (834–1772)** | 1217.9 MB/s (1114–1479) | +20.0% | **1949.0 MB/s (1591–2127)** | 1997.3 MB/s (1958–2155) | -2.4% | 2.80 / 9.97 ms |
| `tuic` | **546.9 MB/s (514–575)** | 500.7 MB/s (483–547) | +9.2% | **612.4 MB/s (587–620)** | 470.4 MB/s (448–481) | +30.2% | 2.78 / 3.24 ms |
| `naive` | **1497.9 MB/s (1295–1607)** | 652.6 MB/s (631–694) | +129.5% | **1703.4 MB/s (1592–1757)** | 939.0 MB/s (834–1036) | +81.4% | 3.18 / 5.60 ms |
| `http` | **3920.3 MB/s (3731–4910)** | 3891.6 MB/s (3712–4271) | +0.7% | **5774.5 MB/s (4983–6300)** | 5238.3 MB/s (4918–5823) | +10.2% | 3.03 / 3.88 ms |
| `socks` | **4212.6 MB/s (2928–4573)** | 3893.9 MB/s (3069–3943) | +8.2% | **5294.6 MB/s (4827–5638)** | 4939.5 MB/s (4692–5125) | +7.2% | 3.23 / 4.07 ms |
| `shadowtls` | **2053.9 MB/s (1859–2346)** | 469.5 MB/s (452–474) | +337.4% | **2902.6 MB/s (2846–2994)** | 742.5 MB/s (730–785) | +290.9% | 2.64 / 18.57 ms |
| `shadowtls-ss2022` | **2426.0 MB/s (2128–2531)** | 594.0 MB/s (562–607) | +308.5% | **3103.8 MB/s (2726–3286)** | 885.1 MB/s (841–964) | +250.7% | 3.22 / 14.55 ms |
| `shadowtls-snell-v6` | **1955.7 MB/s (1734–2153)** | 469.2 MB/s (447–506) | +316.8% | **2499.1 MB/s (2404–2619)** | 788.4 MB/s (766–806) | +217.0% | 3.27 / 22.60 ms |
| `shadowtls-vless-plain` | **4200.4 MB/s (3633–4488)** | 607.5 MB/s (590–656) | +591.5% | **5636.0 MB/s (5009–5829)** | 1107.0 MB/s (865–1117) | +409.1% | 3.25 / 20.98 ms |
| `shadowtls-vmess` | **1511.5 MB/s (1443–1586)** | 483.9 MB/s (417–502) | +212.4% | **1926.7 MB/s (1853–1991)** | 780.6 MB/s (735–790) | +146.8% | 4.00 / 21.37 ms |
| `shadowtls-trojan` | **2353.4 MB/s (1991–2430)** | 519.7 MB/s (492–528) | +352.8% | **2892.9 MB/s (2729–2954)** | 807.8 MB/s (781–850) | +258.1% | 8.01 / 29.15 ms |
| `trusttunnel-h2` | **1436.4 MB/s (1250–1658)** | - | - | **2058.2 MB/s (1925–2090)** | - | - | 3.07 / - ms |
| `trusttunnel-h3` | **586.9 MB/s (550–653)** | - | - | **979.0 MB/s (964–1051)** | - | - | 3.04 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2405.2 MB/s (1847–2525) | 1461.4 MB/s (1140–1503) | +64.6% | 2808.7 MB/s (2542–2938) | 2364.1 MB/s (2218–2452) | +18.8% |
| `ss-chacha20` | 1074.2 MB/s (934–1263) | 786.0 MB/s (781–887) | +36.7% | 1445.5 MB/s (1336–1541) | 1346.2 MB/s (1328–1434) | +7.4% |
| `ss-2022` | 2319.0 MB/s (1951–2371) | 1636.2 MB/s (1435–1811) | +41.7% | 2924.9 MB/s (2915–3112) | 2720.5 MB/s (2621–2845) | +7.5% |
| `ss-2022-multi` | 2537.1 MB/s (2270–2543) | N/A | N/A | 2893.1 MB/s (2735–2996) | N/A | N/A |
| `vless-plain` | 4210.1 MB/s (3931–4506) | 3453.6 MB/s (3165–3643) | +21.9% | 5845.9 MB/s (5267–6616) | 5019.9 MB/s (4830–5073) | +16.5% |
| `vless-tls-vision` | 2099.4 MB/s (1797–2227) | 1682.7 MB/s (1375–1899) | +24.8% | 2633.9 MB/s (2418–2677) | 2454.5 MB/s (2403–2510) | +7.3% |
| `vless-reality-vision` | 1954.2 MB/s (1748–2110) | 1263.1 MB/s (1143–1468) | +54.7% | 2591.7 MB/s (2514–2685) | 2122.5 MB/s (2036–2227) | +22.1% |
| `trojan-tls` | 2173.3 MB/s (1901–2342) | 1611.5 MB/s (1410–1698) | +34.9% | 2757.5 MB/s (2691–2908) | 2488.1 MB/s (2307–2633) | +10.8% |
| `hysteria2` | 646.1 MB/s (617–737) | 496.0 MB/s (450–509) | +30.3% | 724.5 MB/s (695–750) | 588.6 MB/s (579–592) | +23.1% |
| `snell-v6` | 2170.5 MB/s (1966–2261) | 1155.0 MB/s (1063–1230) | +87.9% | 2536.2 MB/s (2408–2568) | 1980.2 MB/s (1930–2044) | +28.1% |
| `vmess` | 1601.0 MB/s (1569–1634) | N/A | N/A | 2202.5 MB/s (2001–2267) | N/A | N/A |
| `anytls` | 1461.6 MB/s (834–1772) | N/A | N/A | 1949.0 MB/s (1591–2127) | N/A | N/A |
| `tuic` | 546.9 MB/s (514–575) | N/A | N/A | 612.4 MB/s (587–620) | N/A | N/A |
| `naive` | 1497.9 MB/s (1295–1607) | N/A | N/A | 1703.4 MB/s (1592–1757) | N/A | N/A |
| `http` | 3920.3 MB/s (3731–4910) | N/A | N/A | 5774.5 MB/s (4983–6300) | N/A | N/A |
| `socks` | 4212.6 MB/s (2928–4573) | N/A | N/A | 5294.6 MB/s (4827–5638) | N/A | N/A |
| `shadowtls` | 2053.9 MB/s (1859–2346) | N/A | N/A | 2902.6 MB/s (2846–2994) | N/A | N/A |
| `shadowtls-ss2022` | 2426.0 MB/s (2128–2531) | N/A | N/A | 3103.8 MB/s (2726–3286) | N/A | N/A |
| `shadowtls-snell-v6` | 1955.7 MB/s (1734–2153) | N/A | N/A | 2499.1 MB/s (2404–2619) | N/A | N/A |
| `shadowtls-vless-plain` | 4200.4 MB/s (3633–4488) | N/A | N/A | 5636.0 MB/s (5009–5829) | N/A | N/A |
| `shadowtls-vmess` | 1511.5 MB/s (1443–1586) | N/A | N/A | 1926.7 MB/s (1853–1991) | N/A | N/A |
| `shadowtls-trojan` | 2353.4 MB/s (1991–2430) | N/A | N/A | 2892.9 MB/s (2729–2954) | N/A | N/A |
| `trusttunnel-h2` | 1436.4 MB/s (1250–1658) | N/A | N/A | 2058.2 MB/s (1925–2090) | N/A | N/A |
| `trusttunnel-h3` | 586.9 MB/s (550–653) | N/A | N/A | 979.0 MB/s (964–1051) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1436.4 MB/s (1250–1658) | 644.2 MB/s (547–656) | +123.0% | 2058.2 MB/s (1925–2090) | 737.8 MB/s (734–769) | +179.0% | 3.07 / 3.39 ms | 0.562 / 2.375 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2405.2 MB/s (1847–2525) | 1827.2 MB/s (1782–2014) | +31.6% | 2808.7 MB/s (2542–2938) | 2618.8 MB/s (2373–2747) | +7.3% | 3.13 / 2.67 ms |
| `ss-chacha20` | 1074.2 MB/s (934–1263) | 1042.2 MB/s (861–1129) | +3.1% | 1445.5 MB/s (1336–1541) | 1351.2 MB/s (1299–1441) | +7.0% | 2.70 / 3.02 ms |
| `ss-2022` | 2319.0 MB/s (1951–2371) | 2159.4 MB/s (1901–2463) | +7.4% | 2924.9 MB/s (2915–3112) | 2743.3 MB/s (2471–2760) | +6.6% | 2.70 / 3.40 ms |
| `ss-2022-multi` | 2537.1 MB/s (2270–2543) | 2204.8 MB/s (2060–2416) | +15.1% | 2893.1 MB/s (2735–2996) | 2780.7 MB/s (2599–2837) | +4.0% | 2.93 / 2.97 ms |
| `vless-plain` | 4210.1 MB/s (3931–4506) | 2024.9 MB/s (1978–2568) | +107.9% | 5845.9 MB/s (5267–6616) | 3978.6 MB/s (3736–4074) | +46.9% | 2.89 / 3.09 ms |
| `vless-tls-vision` | 2099.4 MB/s (1797–2227) | 1613.9 MB/s (1496–1715) | +30.1% | 2633.9 MB/s (2418–2677) | 2481.1 MB/s (2432–2571) | +6.2% | 5.51 / 5.26 ms |
| `vless-reality-vision` | 1954.2 MB/s (1748–2110) | N/A | N/A | 2591.7 MB/s (2514–2685) | N/A | N/A | 7.24 / N/A ms |
| `trojan-tls` | 2173.3 MB/s (1901–2342) | 1919.1 MB/s (1602–2154) | +13.2% | 2757.5 MB/s (2691–2908) | 2616.4 MB/s (2576–2630) | +5.4% | 8.23 / 4.50 ms |
| `hysteria2` | 646.1 MB/s (617–737) | 708.4 MB/s (632–731) | -8.8% | 724.5 MB/s (695–750) | 735.1 MB/s (708–751) | -1.4% | 2.84 / 3.10 ms |
| `snell-v6` | 2170.5 MB/s (1966–2261) | 1744.9 MB/s (1214–1883) | +24.4% | 2536.2 MB/s (2408–2568) | 2387.1 MB/s (2153–2431) | +6.2% | 2.88 / 3.28 ms |
| `vmess` | 1601.0 MB/s (1569–1634) | N/A | N/A | 2202.5 MB/s (2001–2267) | N/A | N/A | 2.81 / N/A ms |
| `anytls` | 1461.6 MB/s (834–1772) | N/A | N/A | 1949.0 MB/s (1591–2127) | N/A | N/A | 2.80 / N/A ms |
| `tuic` | 546.9 MB/s (514–575) | N/A | N/A | 612.4 MB/s (587–620) | N/A | N/A | 2.78 / N/A ms |
| `naive` | 1497.9 MB/s (1295–1607) | N/A | N/A | 1703.4 MB/s (1592–1757) | N/A | N/A | 3.18 / N/A ms |
| `http` | 3920.3 MB/s (3731–4910) | N/A | N/A | 5774.5 MB/s (4983–6300) | N/A | N/A | 3.03 / N/A ms |
| `socks` | 4212.6 MB/s (2928–4573) | N/A | N/A | 5294.6 MB/s (4827–5638) | N/A | N/A | 3.23 / N/A ms |
| `shadowtls` | 2053.9 MB/s (1859–2346) | N/A | N/A | 2902.6 MB/s (2846–2994) | N/A | N/A | 2.64 / N/A ms |
| `shadowtls-ss2022` | 2426.0 MB/s (2128–2531) | N/A | N/A | 3103.8 MB/s (2726–3286) | N/A | N/A | 3.22 / N/A ms |
| `shadowtls-snell-v6` | 1955.7 MB/s (1734–2153) | N/A | N/A | 2499.1 MB/s (2404–2619) | N/A | N/A | 3.27 / N/A ms |
| `shadowtls-vless-plain` | 4200.4 MB/s (3633–4488) | N/A | N/A | 5636.0 MB/s (5009–5829) | N/A | N/A | 3.25 / N/A ms |
| `shadowtls-vmess` | 1511.5 MB/s (1443–1586) | N/A | N/A | 1926.7 MB/s (1853–1991) | N/A | N/A | 4.00 / N/A ms |
| `shadowtls-trojan` | 2353.4 MB/s (1991–2430) | N/A | N/A | 2892.9 MB/s (2729–2954) | N/A | N/A | 8.01 / N/A ms |
| `trusttunnel-h2` | 1436.4 MB/s (1250–1658) | N/A | N/A | 2058.2 MB/s (1925–2090) | N/A | N/A | 3.07 / N/A ms |
| `trusttunnel-h3` | 586.9 MB/s (550–653) | N/A | N/A | 979.0 MB/s (964–1051) | N/A | N/A | 3.04 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2405.2 MB/s (1847–2525) | 976.3 MB/s (889–1089) | +146.4% | 2808.7 MB/s (2542–2938) | 2081.9 MB/s (1509–2161) | +34.9% | 3.13 / 3.82 ms |
| `ss-chacha20` | 1074.2 MB/s (934–1263) | 756.1 MB/s (680–787) | +42.1% | 1445.5 MB/s (1336–1541) | 1233.6 MB/s (1202–1350) | +17.2% | 2.70 / 3.28 ms |
| `ss-2022` | 2319.0 MB/s (1951–2371) | 1631.4 MB/s (1434–1762) | +42.1% | 2924.9 MB/s (2915–3112) | 2633.9 MB/s (2508–2659) | +11.0% | 2.70 / 3.63 ms |
| `ss-2022-multi` | 2537.1 MB/s (2270–2543) | 1537.0 MB/s (1499–1770) | +65.1% | 2893.1 MB/s (2735–2996) | 2548.3 MB/s (2474–2692) | +13.5% | 2.93 / 2.89 ms |
| `vless-plain` | 4210.1 MB/s (3931–4506) | 3849.3 MB/s (3794–4174) | +9.4% | 5845.9 MB/s (5267–6616) | 5123.5 MB/s (5050–5216) | +14.1% | 2.89 / 4.09 ms |
| `vless-tls-vision` | 2099.4 MB/s (1797–2227) | 1022.5 MB/s (963–1050) | +105.3% | 2633.9 MB/s (2418–2677) | 1911.7 MB/s (1723–2052) | +37.8% | 5.51 / 7.83 ms |
| `vless-reality-vision` | 1954.2 MB/s (1748–2110) | 1005.4 MB/s (982–1139) | +94.4% | 2591.7 MB/s (2514–2685) | 1949.5 MB/s (1666–2052) | +32.9% | 7.24 / 7.34 ms |
| `trojan-tls` | 2173.3 MB/s (1901–2342) | 973.4 MB/s (871–1021) | +123.3% | 2757.5 MB/s (2691–2908) | 1651.6 MB/s (1543–2035) | +67.0% | 8.23 / 11.54 ms |
| `hysteria2` | 646.1 MB/s (617–737) | 557.6 MB/s (487–568) | +15.9% | 724.5 MB/s (695–750) | 500.7 MB/s (494–515) | +44.7% | 2.84 / 3.51 ms |
| `snell-v6` | 2170.5 MB/s (1966–2261) | 999.9 MB/s (927–1031) | +117.1% | 2536.2 MB/s (2408–2568) | 1884.3 MB/s (1798–1978) | +34.6% | 2.88 / 4.03 ms |
| `vmess` | 1601.0 MB/s (1569–1634) | 856.6 MB/s (840–1025) | +86.9% | 2202.5 MB/s (2001–2267) | 1736.6 MB/s (1621–1986) | +26.8% | 2.81 / 3.82 ms |
| `anytls` | 1461.6 MB/s (834–1772) | 1389.7 MB/s (1285–1551) | +5.2% | 1949.0 MB/s (1591–2127) | 2010.7 MB/s (1908–2029) | -3.1% | 2.80 / 4.90 ms |
| `tuic` | 546.9 MB/s (514–575) | 405.4 MB/s (386–411) | +34.9% | 612.4 MB/s (587–620) | 433.9 MB/s (416–442) | +41.1% | 2.78 / 2.96 ms |
| `naive` | 1497.9 MB/s (1295–1607) | **FAIL** | timed out | 1703.4 MB/s (1592–1757) | **FAIL** | — | 3.18 / FAIL |
| `http` | 3920.3 MB/s (3731–4910) | 3854.4 MB/s (3655–4543) | +1.7% | 5774.5 MB/s (4983–6300) | 5543.9 MB/s (4961–6067) | +4.2% | 3.03 / 3.55 ms |
| `socks` | 4212.6 MB/s (2928–4573) | 3933.3 MB/s (3475–4107) | +7.1% | 5294.6 MB/s (4827–5638) | 4596.2 MB/s (3519–5607) | +15.2% | 3.23 / 3.72 ms |
| `shadowtls` | 2053.9 MB/s (1859–2346) | 556.3 MB/s (528–569) | +269.2% | 2902.6 MB/s (2846–2994) | 891.7 MB/s (844–912) | +225.5% | 2.64 / 22.07 ms |
| `shadowtls-ss2022` | 2426.0 MB/s (2128–2531) | 712.9 MB/s (660–757) | +240.3% | 3103.8 MB/s (2726–3286) | 984.4 MB/s (949–1007) | +215.3% | 3.22 / 20.06 ms |
| `shadowtls-snell-v6` | 1955.7 MB/s (1734–2153) | 547.1 MB/s (526–564) | +257.5% | 2499.1 MB/s (2404–2619) | 872.3 MB/s (858–887) | +186.5% | 3.27 / 21.13 ms |
| `shadowtls-vless-plain` | 4200.4 MB/s (3633–4488) | 631.4 MB/s (614–655) | +565.3% | 5636.0 MB/s (5009–5829) | 1066.5 MB/s (966–1081) | +428.5% | 3.25 / 21.06 ms |
| `shadowtls-vmess` | 1511.5 MB/s (1443–1586) | 548.4 MB/s (543–557) | +175.6% | 1926.7 MB/s (1853–1991) | 869.1 MB/s (841–893) | +121.7% | 4.00 / 24.03 ms |
| `shadowtls-trojan` | 2353.4 MB/s (1991–2430) | 554.0 MB/s (547–564) | +324.8% | 2892.9 MB/s (2729–2954) | 906.9 MB/s (858–916) | +219.0% | 8.01 / 19.13 ms |
| `trusttunnel-h2` | 1436.4 MB/s (1250–1658) | N/A | N/A | 2058.2 MB/s (1925–2090) | N/A | N/A | 3.07 / N/A ms |
| `trusttunnel-h3` | 586.9 MB/s (550–653) | N/A | N/A | 979.0 MB/s (964–1051) | N/A | N/A | 3.04 / N/A ms |
