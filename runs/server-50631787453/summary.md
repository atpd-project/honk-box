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
| `ss-aes256` | **2550.4 MB/s (2415–2586)** | 1209.3 MB/s (1113–1303) | +110.9% | **2849.8 MB/s (2618–3089)** | 1788.4 MB/s (1743–1939) | +59.3% | 2.24 / 3.02 ms |
| `ss-chacha20` | **982.2 MB/s (971–1314)** | 961.4 MB/s (743–968) | +2.2% | **1546.8 MB/s (1270–1631)** | 1273.4 MB/s (1242–1337) | +21.5% | 2.20 / 2.87 ms |
| `ss-2022` | **1839.8 MB/s (1657–2167)** | 1723.9 MB/s (1438–1956) | +6.7% | **2720.1 MB/s (2539–2906)** | 2400.6 MB/s (2246–2563) | +13.3% | 2.41 / 3.07 ms |
| `ss-2022-multi` | **2198.6 MB/s (1881–2265)** | 1949.6 MB/s (1622–2076) | +12.8% | **2742.3 MB/s (2646–2940)** | 2435.6 MB/s (2234–2501) | +12.6% | 2.30 / 3.31 ms |
| `vless-plain` | **5100.3 MB/s (4292–5712)** | 2993.9 MB/s (2496–3448) | +70.4% | **5715.9 MB/s (5465–6547)** | 4117.7 MB/s (3967–4538) | +38.8% | 2.30 / 3.03 ms |
| `vless-tls-vision` | **2377.5 MB/s (2058–2442)** | 1285.8 MB/s (1161–1488) | +84.9% | **2889.7 MB/s (2670–2967)** | 1765.6 MB/s (1754–1913) | +63.7% | 4.86 / 7.38 ms |
| `vless-reality-vision` | **2293.7 MB/s (1866–2347)** | 1139.6 MB/s (1085–1272) | +101.3% | **2816.0 MB/s (2608–2893)** | 1658.8 MB/s (1541–1695) | +69.8% | 7.23 / 23.85 ms |
| `trojan-tls` | **2372.2 MB/s (2111–2432)** | 1286.6 MB/s (1236–1383) | +84.4% | **2969.2 MB/s (2872–3107)** | 1836.2 MB/s (1762–1985) | +61.7% | 5.77 / 8.46 ms |
| `hysteria2` | **830.3 MB/s (785–935)** | 534.9 MB/s (530–592) | +55.2% | **847.4 MB/s (826–862)** | 474.5 MB/s (464–478) | +78.6% | 2.32 / 2.99 ms |
| `snell-v6` | **2040.4 MB/s (2031–2051)** | 1002.3 MB/s (935–1032) | +103.6% | **2796.5 MB/s (2488–2897)** | 1538.6 MB/s (1483–1603) | +81.8% | 2.37 / 3.67 ms |
| `vmess` | **1727.3 MB/s (1535–2119)** | 1182.4 MB/s (1080–1276) | +46.1% | **2521.0 MB/s (2398–2619)** | 1791.6 MB/s (1757–2017) | +40.7% | 2.73 / 3.22 ms |
| `anytls` | **2042.1 MB/s (1071–2122)** | 1357.4 MB/s (1320–1535) | +50.4% | **2308.1 MB/s (2036–2363)** | 2196.5 MB/s (2052–2282) | +5.1% | 2.80 / 9.80 ms |
| `tuic` | **669.0 MB/s (617–708)** | 543.7 MB/s (539–581) | +23.0% | **671.5 MB/s (654–692)** | 490.0 MB/s (478–522) | +37.0% | 2.14 / 2.84 ms |
| `naive` | **1642.7 MB/s (1490–1798)** | 895.2 MB/s (834–908) | +83.5% | **1692.5 MB/s (1626–1843)** | 1085.1 MB/s (946–1094) | +56.0% | 2.58 / 5.09 ms |
| `http` | **4696.2 MB/s (4607–5047)** | 4692.8 MB/s (4363–4888) | +0.1% | **5685.1 MB/s (5254–6395)** | 6108.0 MB/s (5951–6177) | -6.9% | 2.28 / 2.66 ms |
| `socks` | **4876.9 MB/s (4580–5211)** | 4395.8 MB/s (4307–4831) | +10.9% | **6338.5 MB/s (5672–6442)** | 5238.8 MB/s (4438–5627) | +21.0% | 2.20 / 2.99 ms |
| `shadowtls` | **2430.8 MB/s (2374–2668)** | 587.7 MB/s (493–603) | +313.6% | **3233.4 MB/s (3053–3335)** | 809.0 MB/s (764–830) | +299.7% | 2.38 / 37.95 ms |
| `shadowtls-ss2022` | **1849.6 MB/s (1761–1896)** | 638.9 MB/s (584–735) | +189.5% | **2613.9 MB/s (2428–2876)** | 999.5 MB/s (944–1045) | +161.5% | 2.23 / 35.12 ms |
| `shadowtls-snell-v6` | **2419.5 MB/s (2090–2462)** | 577.3 MB/s (509–650) | +319.1% | **2749.2 MB/s (2673–2841)** | 842.9 MB/s (838–890) | +226.2% | 2.86 / 30.04 ms |
| `shadowtls-vless-plain` | **4726.6 MB/s (4029–4877)** | 752.1 MB/s (709–835) | +528.5% | **5990.9 MB/s (5481–6426)** | 1157.8 MB/s (1110–1172) | +417.5% | 2.50 / 36.56 ms |
| `shadowtls-vmess` | **1751.4 MB/s (1630–2073)** | 592.0 MB/s (486–636) | +195.8% | **2557.9 MB/s (2366–2582)** | 851.1 MB/s (781–853) | +200.5% | 2.39 / 31.44 ms |
| `shadowtls-trojan` | **2371.3 MB/s (2285–2770)** | 674.4 MB/s (587–708) | +251.6% | **3173.5 MB/s (3050–3322)** | 889.9 MB/s (864–913) | +256.6% | 6.28 / 39.67 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2550.4 MB/s (2415–2586) | 1419.3 MB/s (1290–1566) | +79.7% | 2849.8 MB/s (2618–3089) | 2437.1 MB/s (2289–2527) | +16.9% |
| `ss-chacha20` | 982.2 MB/s (971–1314) | 917.9 MB/s (839–1023) | +7.0% | 1546.8 MB/s (1270–1631) | 1513.8 MB/s (1451–1525) | +2.2% |
| `ss-2022` | 1839.8 MB/s (1657–2167) | 1930.3 MB/s (1765–2217) | -4.7% | 2720.1 MB/s (2539–2906) | 2688.6 MB/s (2380–2733) | +1.2% |
| `ss-2022-multi` | 2198.6 MB/s (1881–2265) | N/A | N/A | 2742.3 MB/s (2646–2940) | N/A | N/A |
| `vless-plain` | 5100.3 MB/s (4292–5712) | 3811.6 MB/s (3390–4082) | +33.8% | 5715.9 MB/s (5465–6547) | 5441.4 MB/s (5124–5778) | +5.0% |
| `vless-tls-vision` | 2377.5 MB/s (2058–2442) | 1909.5 MB/s (1563–2143) | +24.5% | 2889.7 MB/s (2670–2967) | 2621.0 MB/s (2540–2778) | +10.3% |
| `vless-reality-vision` | 2293.7 MB/s (1866–2347) | N/A | N/A | 2816.0 MB/s (2608–2893) | N/A | N/A |
| `trojan-tls` | 2372.2 MB/s (2111–2432) | 1914.0 MB/s (1620–1994) | +23.9% | 2969.2 MB/s (2872–3107) | 2848.8 MB/s (2737–2993) | +4.2% |
| `hysteria2` | 830.3 MB/s (785–935) | 644.1 MB/s (624–675) | +28.9% | 847.4 MB/s (826–862) | 686.8 MB/s (675–701) | +23.4% |
| `snell-v6` | 2040.4 MB/s (2031–2051) | 1289.3 MB/s (1259–1383) | +58.3% | 2796.5 MB/s (2488–2897) | 2332.0 MB/s (2178–2396) | +19.9% |
| `vmess` | 1727.3 MB/s (1535–2119) | N/A | N/A | 2521.0 MB/s (2398–2619) | N/A | N/A |
| `anytls` | 2042.1 MB/s (1071–2122) | N/A | N/A | 2308.1 MB/s (2036–2363) | N/A | N/A |
| `tuic` | 669.0 MB/s (617–708) | N/A | N/A | 671.5 MB/s (654–692) | N/A | N/A |
| `naive` | 1642.7 MB/s (1490–1798) | N/A | N/A | 1692.5 MB/s (1626–1843) | N/A | N/A |
| `http` | 4696.2 MB/s (4607–5047) | N/A | N/A | 5685.1 MB/s (5254–6395) | N/A | N/A |
| `socks` | 4876.9 MB/s (4580–5211) | N/A | N/A | 6338.5 MB/s (5672–6442) | N/A | N/A |
| `shadowtls` | 2430.8 MB/s (2374–2668) | N/A | N/A | 3233.4 MB/s (3053–3335) | N/A | N/A |
| `shadowtls-ss2022` | 1849.6 MB/s (1761–1896) | N/A | N/A | 2613.9 MB/s (2428–2876) | N/A | N/A |
| `shadowtls-snell-v6` | 2419.5 MB/s (2090–2462) | N/A | N/A | 2749.2 MB/s (2673–2841) | N/A | N/A |
| `shadowtls-vless-plain` | 4726.6 MB/s (4029–4877) | N/A | N/A | 5990.9 MB/s (5481–6426) | N/A | N/A |
| `shadowtls-vmess` | 1751.4 MB/s (1630–2073) | N/A | N/A | 2557.9 MB/s (2366–2582) | N/A | N/A |
| `shadowtls-trojan` | 2371.3 MB/s (2285–2770) | N/A | N/A | 3173.5 MB/s (3050–3322) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2550.4 MB/s (2415–2586) | 1854.1 MB/s (1804–2123) | +37.5% | 2849.8 MB/s (2618–3089) | 3016.2 MB/s (2843–3110) | -5.5% | 2.24 / 2.61 ms |
| `ss-chacha20` | 982.2 MB/s (971–1314) | 1167.0 MB/s (1123–1184) | -15.8% | 1546.8 MB/s (1270–1631) | 1490.0 MB/s (1435–1587) | +3.8% | 2.20 / 2.73 ms |
| `ss-2022` | 1839.8 MB/s (1657–2167) | 2531.7 MB/s (2235–2961) | -27.3% | 2720.1 MB/s (2539–2906) | 3237.7 MB/s (3109–3404) | -16.0% | 2.41 / 2.36 ms |
| `ss-2022-multi` | 2198.6 MB/s (1881–2265) | 2089.8 MB/s (1947–2222) | +5.2% | 2742.3 MB/s (2646–2940) | 3182.5 MB/s (3127–3408) | -13.8% | 2.30 / 2.28 ms |
| `vless-plain` | 5100.3 MB/s (4292–5712) | 2066.7 MB/s (1958–2122) | +146.8% | 5715.9 MB/s (5465–6547) | 4115.8 MB/s (4000–4255) | +38.9% | 2.30 / 2.38 ms |
| `vless-tls-vision` | 2377.5 MB/s (2058–2442) | 1789.5 MB/s (1672–2248) | +32.9% | 2889.7 MB/s (2670–2967) | 2748.7 MB/s (2660–2824) | +5.1% | 4.86 / 3.93 ms |
| `vless-reality-vision` | 2293.7 MB/s (1866–2347) | N/A | N/A | 2816.0 MB/s (2608–2893) | N/A | N/A | 7.23 / N/A ms |
| `trojan-tls` | 2372.2 MB/s (2111–2432) | 2221.2 MB/s (1947–2378) | +6.8% | 2969.2 MB/s (2872–3107) | 2791.3 MB/s (2699–2876) | +6.4% | 5.77 / 3.35 ms |
| `hysteria2` | 830.3 MB/s (785–935) | 884.3 MB/s (748–924) | -6.1% | 847.4 MB/s (826–862) | 824.6 MB/s (813–861) | +2.8% | 2.32 / 2.74 ms |
| `snell-v6` | 2040.4 MB/s (2031–2051) | 1799.4 MB/s (1723–2010) | +13.4% | 2796.5 MB/s (2488–2897) | 2518.5 MB/s (2341–2599) | +11.0% | 2.37 / 2.51 ms |
| `vmess` | 1727.3 MB/s (1535–2119) | N/A | N/A | 2521.0 MB/s (2398–2619) | N/A | N/A | 2.73 / N/A ms |
| `anytls` | 2042.1 MB/s (1071–2122) | N/A | N/A | 2308.1 MB/s (2036–2363) | N/A | N/A | 2.80 / N/A ms |
| `tuic` | 669.0 MB/s (617–708) | N/A | N/A | 671.5 MB/s (654–692) | N/A | N/A | 2.14 / N/A ms |
| `naive` | 1642.7 MB/s (1490–1798) | N/A | N/A | 1692.5 MB/s (1626–1843) | N/A | N/A | 2.58 / N/A ms |
| `http` | 4696.2 MB/s (4607–5047) | N/A | N/A | 5685.1 MB/s (5254–6395) | N/A | N/A | 2.28 / N/A ms |
| `socks` | 4876.9 MB/s (4580–5211) | N/A | N/A | 6338.5 MB/s (5672–6442) | N/A | N/A | 2.20 / N/A ms |
| `shadowtls` | 2430.8 MB/s (2374–2668) | N/A | N/A | 3233.4 MB/s (3053–3335) | N/A | N/A | 2.38 / N/A ms |
| `shadowtls-ss2022` | 1849.6 MB/s (1761–1896) | N/A | N/A | 2613.9 MB/s (2428–2876) | N/A | N/A | 2.23 / N/A ms |
| `shadowtls-snell-v6` | 2419.5 MB/s (2090–2462) | N/A | N/A | 2749.2 MB/s (2673–2841) | N/A | N/A | 2.86 / N/A ms |
| `shadowtls-vless-plain` | 4726.6 MB/s (4029–4877) | N/A | N/A | 5990.9 MB/s (5481–6426) | N/A | N/A | 2.50 / N/A ms |
| `shadowtls-vmess` | 1751.4 MB/s (1630–2073) | N/A | N/A | 2557.9 MB/s (2366–2582) | N/A | N/A | 2.39 / N/A ms |
| `shadowtls-trojan` | 2371.3 MB/s (2285–2770) | N/A | N/A | 3173.5 MB/s (3050–3322) | N/A | N/A | 6.28 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2550.4 MB/s (2415–2586) | 1327.5 MB/s (1205–1424) | +92.1% | 2849.8 MB/s (2618–3089) | 2222.5 MB/s (1992–2274) | +28.2% | 2.24 / 2.70 ms |
| `ss-chacha20` | 982.2 MB/s (971–1314) | 776.0 MB/s (766–917) | +26.6% | 1546.8 MB/s (1270–1631) | 1360.5 MB/s (1269–1425) | +13.7% | 2.20 / 2.71 ms |
| `ss-2022` | 1839.8 MB/s (1657–2167) | 1866.3 MB/s (1590–2245) | -1.4% | 2720.1 MB/s (2539–2906) | 2712.2 MB/s (2635–2834) | +0.3% | 2.41 / 2.77 ms |
| `ss-2022-multi` | 2198.6 MB/s (1881–2265) | 1714.8 MB/s (1624–2174) | +28.2% | 2742.3 MB/s (2646–2940) | 2808.3 MB/s (2585–2990) | -2.3% | 2.30 / 2.68 ms |
| `vless-plain` | 5100.3 MB/s (4292–5712) | 4309.6 MB/s (3835–5054) | +18.3% | 5715.9 MB/s (5465–6547) | 4731.0 MB/s (4415–5238) | +20.8% | 2.30 / 2.75 ms |
| `vless-tls-vision` | 2377.5 MB/s (2058–2442) | 1366.4 MB/s (1256–1506) | +74.0% | 2889.7 MB/s (2670–2967) | 2342.8 MB/s (2100–2388) | +23.3% | 4.86 / 7.56 ms |
| `vless-reality-vision` | 2293.7 MB/s (1866–2347) | N/A | N/A | 2816.0 MB/s (2608–2893) | N/A | N/A | 7.23 / N/A ms |
| `trojan-tls` | 2372.2 MB/s (2111–2432) | 1372.3 MB/s (1330–1460) | +72.9% | 2969.2 MB/s (2872–3107) | 2271.0 MB/s (2181–2328) | +30.7% | 5.77 / 7.74 ms |
| `hysteria2` | 830.3 MB/s (785–935) | 598.4 MB/s (573–644) | +38.8% | 847.4 MB/s (826–862) | 551.3 MB/s (528–558) | +53.7% | 2.32 / 2.74 ms |
| `snell-v6` | 2040.4 MB/s (2031–2051) | 1182.0 MB/s (1100–1242) | +72.6% | 2796.5 MB/s (2488–2897) | 1975.0 MB/s (1664–1992) | +41.6% | 2.37 / 3.54 ms |
| `vmess` | 1727.3 MB/s (1535–2119) | 1248.4 MB/s (1188–1276) | +38.4% | 2521.0 MB/s (2398–2619) | 2136.4 MB/s (2072–2249) | +18.0% | 2.73 / 3.17 ms |
| `anytls` | 2042.1 MB/s (1071–2122) | 1612.8 MB/s (1260–1735) | +26.6% | 2308.1 MB/s (2036–2363) | 2251.8 MB/s (2171–2353) | +2.5% | 2.80 / 4.77 ms |
| `tuic` | 669.0 MB/s (617–708) | 502.3 MB/s (479–539) | +33.2% | 671.5 MB/s (654–692) | 494.6 MB/s (488–496) | +35.8% | 2.14 / 2.60 ms |
| `naive` | 1642.7 MB/s (1490–1798) | N/A | N/A | 1692.5 MB/s (1626–1843) | N/A | N/A | 2.58 / N/A ms |
| `http` | 4696.2 MB/s (4607–5047) | 5012.2 MB/s (3971–5338) | -6.3% | 5685.1 MB/s (5254–6395) | 6232.2 MB/s (5132–6705) | -8.8% | 2.28 / 2.64 ms |
| `socks` | 4876.9 MB/s (4580–5211) | 1840.7 MB/s (1766–2193) | +165.0% | 6338.5 MB/s (5672–6442) | 4469.3 MB/s (3686–4702) | +41.8% | 2.20 / 2.99 ms |
| `shadowtls` | 2430.8 MB/s (2374–2668) | 688.8 MB/s (677–751) | +252.9% | 3233.4 MB/s (3053–3335) | 968.5 MB/s (960–989) | +233.9% | 2.38 / 33.55 ms |
| `shadowtls-ss2022` | 1849.6 MB/s (1761–1896) | 785.5 MB/s (661–868) | +135.5% | 2613.9 MB/s (2428–2876) | 1061.8 MB/s (977–1123) | +146.2% | 2.23 / 28.48 ms |
| `shadowtls-snell-v6` | 2419.5 MB/s (2090–2462) | 664.8 MB/s (568–675) | +263.9% | 2749.2 MB/s (2673–2841) | 911.5 MB/s (903–943) | +201.6% | 2.86 / 31.72 ms |
| `shadowtls-vless-plain` | 4726.6 MB/s (4029–4877) | 828.4 MB/s (739–880) | +470.6% | 5990.9 MB/s (5481–6426) | 1103.0 MB/s (1056–1139) | +443.1% | 2.50 / 27.45 ms |
| `shadowtls-vmess` | 1751.4 MB/s (1630–2073) | 696.2 MB/s (652–733) | +151.6% | 2557.9 MB/s (2366–2582) | 951.7 MB/s (923–983) | +168.8% | 2.39 / 34.85 ms |
| `shadowtls-trojan` | 2371.3 MB/s (2285–2770) | 682.7 MB/s (613–772) | +247.3% | 3173.5 MB/s (3050–3322) | 978.5 MB/s (903–982) | +224.3% | 6.28 / 32.02 ms |
