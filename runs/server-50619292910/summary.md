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
| `ss-aes256` | **2323.7 MB/s (2245–2668)** | 1246.3 MB/s (1183–1417) | +86.4% | **2917.5 MB/s (2766–3105)** | 1832.9 MB/s (1681–1959) | +59.2% | 2.23 / 4.04 ms |
| `ss-chacha20` | **1301.3 MB/s (990–1325)** | 866.1 MB/s (755–951) | +50.2% | **1564.3 MB/s (1427–1649)** | 1277.8 MB/s (1236–1340) | +22.4% | 2.29 / 3.09 ms |
| `ss-2022` | **1853.7 MB/s (1776–1901)** | 1881.1 MB/s (1552–2043) | -1.5% | **2698.6 MB/s (2216–2847)** | 2497.8 MB/s (2177–2521) | +8.0% | 2.48 / 3.97 ms |
| `ss-2022-multi` | **1883.1 MB/s (1824–1908)** | 1827.2 MB/s (1739–2051) | +3.1% | **2708.4 MB/s (2621–2853)** | 2365.9 MB/s (2305–2514) | +14.5% | 2.30 / 3.38 ms |
| `vless-plain` | **4705.2 MB/s (4653–5195)** | 3326.3 MB/s (2866–3487) | +41.5% | **6361.5 MB/s (6003–6473)** | 4405.8 MB/s (4083–4796) | +44.4% | 2.25 / 3.24 ms |
| `vless-tls-vision` | **2227.4 MB/s (2182–2240)** | 1358.4 MB/s (1328–1508) | +64.0% | **2785.9 MB/s (2741–2846)** | 1891.2 MB/s (1800–1911) | +47.3% | 4.51 / 8.74 ms |
| `vless-reality-vision` | **2110.4 MB/s (2056–2248)** | 1197.2 MB/s (1133–1349) | +76.3% | **2689.9 MB/s (2550–2837)** | 1663.6 MB/s (1554–1753) | +61.7% | 6.97 / 24.38 ms |
| `trojan-tls` | **2444.0 MB/s (2145–2561)** | 1339.4 MB/s (1264–1466) | +82.5% | **3063.2 MB/s (2962–3120)** | 1930.5 MB/s (1871–1970) | +58.7% | 4.00 / 9.53 ms |
| `hysteria2` | **848.7 MB/s (778–936)** | 527.2 MB/s (515–562) | +61.0% | **874.7 MB/s (864–914)** | 474.7 MB/s (440–510) | +84.3% | 2.76 / 3.41 ms |
| `snell-v6` | **2023.0 MB/s (2004–2270)** | 956.9 MB/s (946–1040) | +111.4% | **2712.3 MB/s (2613–2833)** | 1512.8 MB/s (1462–1623) | +79.3% | 3.02 / 2.98 ms |
| `vmess` | **1754.6 MB/s (1658–1893)** | 1279.9 MB/s (1136–1353) | +37.1% | **2456.8 MB/s (2388–2661)** | 1873.4 MB/s (1856–1892) | +31.1% | 2.55 / 3.87 ms |
| `anytls` | **1709.6 MB/s (1151–1985)** | 1324.2 MB/s (1272–1440) | +29.1% | **2443.2 MB/s (1945–2571)** | 2090.4 MB/s (2060–2165) | +16.9% | 2.39 / 5.69 ms |
| `tuic` | **670.1 MB/s (630–710)** | 562.1 MB/s (547–570) | +19.2% | **697.5 MB/s (681–707)** | 506.0 MB/s (474–517) | +37.8% | 2.30 / 3.03 ms |
| `naive` | **1653.5 MB/s (1297–1718)** | 863.3 MB/s (843–899) | +91.5% | **1713.2 MB/s (1599–1731)** | 1013.0 MB/s (909–1069) | +69.1% | 2.76 / 4.40 ms |
| `http` | **4929.4 MB/s (3774–5513)** | 4485.3 MB/s (4419–4967) | +9.9% | **6133.8 MB/s (5970–6800)** | 4271.2 MB/s (3783–5794) | +43.6% | 2.27 / 3.51 ms |
| `socks` | **5299.7 MB/s (4455–5424)** | 4225.5 MB/s (3917–4687) | +25.4% | **6168.0 MB/s (5346–6534)** | 3903.0 MB/s (3618–4894) | +58.0% | 2.45 / 3.48 ms |
| `shadowtls` | **2478.1 MB/s (2457–2548)** | 530.3 MB/s (487–616) | +367.3% | **3239.1 MB/s (2788–3303)** | 809.8 MB/s (791–836) | +300.0% | 2.45 / 38.78 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2323.7 MB/s (2245–2668) | 1398.5 MB/s (1273–1455) | +66.2% | 2917.5 MB/s (2766–3105) | 2596.6 MB/s (2384–2672) | +12.4% |
| `ss-chacha20` | 1301.3 MB/s (990–1325) | 925.4 MB/s (913–928) | +40.6% | 1564.3 MB/s (1427–1649) | 1537.1 MB/s (1477–1613) | +1.8% |
| `ss-2022` | 1853.7 MB/s (1776–1901) | 1949.3 MB/s (1737–1978) | -4.9% | 2698.6 MB/s (2216–2847) | 2681.9 MB/s (2600–2744) | +0.6% |
| `ss-2022-multi` | 1883.1 MB/s (1824–1908) | N/A | N/A | 2708.4 MB/s (2621–2853) | N/A | N/A |
| `vless-plain` | 4705.2 MB/s (4653–5195) | 3996.6 MB/s (3552–4275) | +17.7% | 6361.5 MB/s (6003–6473) | 5500.3 MB/s (5045–5743) | +15.7% |
| `vless-tls-vision` | 2227.4 MB/s (2182–2240) | 1718.3 MB/s (1640–2065) | +29.6% | 2785.9 MB/s (2741–2846) | 2576.3 MB/s (2513–2677) | +8.1% |
| `vless-reality-vision` | 2110.4 MB/s (2056–2248) | N/A | N/A | 2689.9 MB/s (2550–2837) | N/A | N/A |
| `trojan-tls` | 2444.0 MB/s (2145–2561) | 1851.0 MB/s (1557–1969) | +32.0% | 3063.2 MB/s (2962–3120) | 2778.5 MB/s (2670–2917) | +10.2% |
| `hysteria2` | 848.7 MB/s (778–936) | 642.2 MB/s (630–678) | +32.2% | 874.7 MB/s (864–914) | 696.4 MB/s (685–706) | +25.6% |
| `snell-v6` | 2023.0 MB/s (2004–2270) | 1290.5 MB/s (1220–1365) | +56.8% | 2712.3 MB/s (2613–2833) | 2125.7 MB/s (2071–2368) | +27.6% |
| `vmess` | 1754.6 MB/s (1658–1893) | N/A | N/A | 2456.8 MB/s (2388–2661) | N/A | N/A |
| `anytls` | 1709.6 MB/s (1151–1985) | N/A | N/A | 2443.2 MB/s (1945–2571) | N/A | N/A |
| `tuic` | 670.1 MB/s (630–710) | N/A | N/A | 697.5 MB/s (681–707) | N/A | N/A |
| `naive` | 1653.5 MB/s (1297–1718) | N/A | N/A | 1713.2 MB/s (1599–1731) | N/A | N/A |
| `http` | 4929.4 MB/s (3774–5513) | N/A | N/A | 6133.8 MB/s (5970–6800) | N/A | N/A |
| `socks` | 5299.7 MB/s (4455–5424) | N/A | N/A | 6168.0 MB/s (5346–6534) | N/A | N/A |
| `shadowtls` | 2478.1 MB/s (2457–2548) | N/A | N/A | 3239.1 MB/s (2788–3303) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2323.7 MB/s (2245–2668) | 1848.3 MB/s (1627–2070) | +25.7% | 2917.5 MB/s (2766–3105) | 2772.7 MB/s (2627–2779) | +5.2% | 2.23 / 2.63 ms |
| `ss-chacha20` | 1301.3 MB/s (990–1325) | 1112.5 MB/s (1088–1166) | +17.0% | 1564.3 MB/s (1427–1649) | 1503.9 MB/s (1367–1664) | +4.0% | 2.29 / 2.88 ms |
| `ss-2022` | 1853.7 MB/s (1776–1901) | 2145.5 MB/s (2028–2464) | -13.6% | 2698.6 MB/s (2216–2847) | 3016.3 MB/s (2862–3229) | -10.5% | 2.48 / 2.39 ms |
| `ss-2022-multi` | 1883.1 MB/s (1824–1908) | 2216.1 MB/s (1991–2856) | -15.0% | 2708.4 MB/s (2621–2853) | 3192.5 MB/s (2965–3211) | -15.2% | 2.30 / 2.10 ms |
| `vless-plain` | 4705.2 MB/s (4653–5195) | 3073.9 MB/s (2840–3327) | +53.1% | 6361.5 MB/s (6003–6473) | 4297.7 MB/s (4094–4507) | +48.0% | 2.25 / 2.38 ms |
| `vless-tls-vision` | 2227.4 MB/s (2182–2240) | 1768.3 MB/s (1659–1792) | +26.0% | 2785.9 MB/s (2741–2846) | 2567.9 MB/s (2490–2684) | +8.5% | 4.51 / 4.42 ms |
| `vless-reality-vision` | 2110.4 MB/s (2056–2248) | N/A | N/A | 2689.9 MB/s (2550–2837) | N/A | N/A | 6.97 / N/A ms |
| `trojan-tls` | 2444.0 MB/s (2145–2561) | 2062.3 MB/s (1981–2188) | +18.5% | 3063.2 MB/s (2962–3120) | 2771.3 MB/s (2691–2872) | +10.5% | 4.00 / 5.93 ms |
| `hysteria2` | 848.7 MB/s (778–936) | 870.4 MB/s (679–897) | -2.5% | 874.7 MB/s (864–914) | 827.8 MB/s (816–853) | +5.7% | 2.76 / 2.50 ms |
| `snell-v6` | 2023.0 MB/s (2004–2270) | 1779.3 MB/s (1519–1861) | +13.7% | 2712.3 MB/s (2613–2833) | 2466.4 MB/s (2364–2549) | +10.0% | 3.02 / 3.38 ms |
| `vmess` | 1754.6 MB/s (1658–1893) | N/A | N/A | 2456.8 MB/s (2388–2661) | N/A | N/A | 2.55 / N/A ms |
| `anytls` | 1709.6 MB/s (1151–1985) | N/A | N/A | 2443.2 MB/s (1945–2571) | N/A | N/A | 2.39 / N/A ms |
| `tuic` | 670.1 MB/s (630–710) | N/A | N/A | 697.5 MB/s (681–707) | N/A | N/A | 2.30 / N/A ms |
| `naive` | 1653.5 MB/s (1297–1718) | N/A | N/A | 1713.2 MB/s (1599–1731) | N/A | N/A | 2.76 / N/A ms |
| `http` | 4929.4 MB/s (3774–5513) | N/A | N/A | 6133.8 MB/s (5970–6800) | N/A | N/A | 2.27 / N/A ms |
| `socks` | 5299.7 MB/s (4455–5424) | N/A | N/A | 6168.0 MB/s (5346–6534) | N/A | N/A | 2.45 / N/A ms |
| `shadowtls` | 2478.1 MB/s (2457–2548) | N/A | N/A | 3239.1 MB/s (2788–3303) | N/A | N/A | 2.45 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2323.7 MB/s (2245–2668) | 1275.4 MB/s (1224–1545) | +82.2% | 2917.5 MB/s (2766–3105) | 2197.4 MB/s (2125–2359) | +32.8% | 2.23 / 2.73 ms |
| `ss-chacha20` | 1301.3 MB/s (990–1325) | 1037.8 MB/s (942–1069) | +25.4% | 1564.3 MB/s (1427–1649) | 1362.3 MB/s (1339–1403) | +14.8% | 2.29 / 2.78 ms |
| `ss-2022` | 1853.7 MB/s (1776–1901) | 1873.0 MB/s (1536–1959) | -1.0% | 2698.6 MB/s (2216–2847) | 2790.4 MB/s (2614–2868) | -3.3% | 2.48 / 3.56 ms |
| `ss-2022-multi` | 1883.1 MB/s (1824–1908) | 1682.6 MB/s (1580–1793) | +11.9% | 2708.4 MB/s (2621–2853) | 2801.5 MB/s (2623–2898) | -3.3% | 2.30 / 2.63 ms |
| `vless-plain` | 4705.2 MB/s (4653–5195) | 4494.9 MB/s (4273–5024) | +4.7% | 6361.5 MB/s (6003–6473) | 5762.2 MB/s (5489–6222) | +10.4% | 2.25 / 2.89 ms |
| `vless-tls-vision` | 2227.4 MB/s (2182–2240) | 1390.6 MB/s (1355–1551) | +60.2% | 2785.9 MB/s (2741–2846) | 2187.2 MB/s (2059–2289) | +27.4% | 4.51 / 6.55 ms |
| `vless-reality-vision` | 2110.4 MB/s (2056–2248) | N/A | N/A | 2689.9 MB/s (2550–2837) | N/A | N/A | 6.97 / N/A ms |
| `trojan-tls` | 2444.0 MB/s (2145–2561) | 1372.3 MB/s (1316–1436) | +78.1% | 3063.2 MB/s (2962–3120) | 2157.9 MB/s (2051–2216) | +41.9% | 4.00 / 6.80 ms |
| `hysteria2` | 848.7 MB/s (778–936) | 609.8 MB/s (568–635) | +39.2% | 874.7 MB/s (864–914) | 524.1 MB/s (508–555) | +66.9% | 2.76 / 3.08 ms |
| `snell-v6` | 2023.0 MB/s (2004–2270) | 1286.2 MB/s (1200–1451) | +57.3% | 2712.3 MB/s (2613–2833) | 2011.8 MB/s (1874–2095) | +34.8% | 3.02 / 3.72 ms |
| `vmess` | 1754.6 MB/s (1658–1893) | 1212.3 MB/s (1187–1322) | +44.7% | 2456.8 MB/s (2388–2661) | 2123.3 MB/s (2058–2184) | +15.7% | 2.55 / 3.31 ms |
| `anytls` | 1709.6 MB/s (1151–1985) | 1644.3 MB/s (1441–1701) | +4.0% | 2443.2 MB/s (1945–2571) | 2169.6 MB/s (1921–2272) | +12.6% | 2.39 / 2.24 ms |
| `tuic` | 670.1 MB/s (630–710) | 494.8 MB/s (483–522) | +35.4% | 697.5 MB/s (681–707) | 481.8 MB/s (467–496) | +44.8% | 2.30 / 2.97 ms |
| `naive` | 1653.5 MB/s (1297–1718) | N/A | N/A | 1713.2 MB/s (1599–1731) | N/A | N/A | 2.76 / N/A ms |
| `http` | 4929.4 MB/s (3774–5513) | 4710.6 MB/s (4386–4884) | +4.6% | 6133.8 MB/s (5970–6800) | 5761.1 MB/s (5702–6934) | +6.5% | 2.27 / 2.47 ms |
| `socks` | 5299.7 MB/s (4455–5424) | 4591.3 MB/s (4366–5083) | +15.4% | 6168.0 MB/s (5346–6534) | 6225.2 MB/s (5099–6588) | -0.9% | 2.45 / 2.58 ms |
| `shadowtls` | 2478.1 MB/s (2457–2548) | 691.8 MB/s (644–707) | +258.2% | 3239.1 MB/s (2788–3303) | 943.8 MB/s (929–968) | +243.2% | 2.45 / 30.17 ms |
