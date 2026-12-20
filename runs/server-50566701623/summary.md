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
| `ss-aes256` | **2843.9 MB/s (2810–3079)** | 814.4 MB/s (757–915) | +249.2% | **3560.4 MB/s (3139–3709)** | 1398.9 MB/s (1392–1498) | +154.5% | 2.34 / 3.07 ms |
| `ss-chacha20` | **1519.1 MB/s (1341–1546)** | 741.4 MB/s (710–769) | +104.9% | **2131.9 MB/s (1860–2328)** | 1254.7 MB/s (1166–1357) | +69.9% | 2.36 / 3.46 ms |
| `ss-2022` | **3276.9 MB/s (2884–3409)** | 1632.0 MB/s (1465–1763) | +100.8% | **3772.5 MB/s (3588–3948)** | 2263.6 MB/s (2065–2423) | +66.7% | 2.60 / 4.26 ms |
| `ss-2022-multi` | **2924.0 MB/s (2857–3241)** | 1683.7 MB/s (1592–1883) | +73.7% | **3710.3 MB/s (3282–3843)** | 2373.6 MB/s (2301–2409) | +56.3% | 2.62 / 2.55 ms |
| `vless-plain` | **2049.7 MB/s (1603–5336)** | 3593.2 MB/s (3318–3738) | -43.0% | **5848.5 MB/s (5540–6362)** | 4528.5 MB/s (4413–4921) | +29.2% | 2.25 / 2.99 ms |
| `vless-tls-vision` | **2659.2 MB/s (2514–2771)** | 984.2 MB/s (969–1116) | +170.2% | **3460.9 MB/s (3231–3578)** | 1450.5 MB/s (1432–1602) | +138.6% | 4.11 / 7.64 ms |
| `vless-reality-vision` | **1475.9 MB/s (1398–1707)** | 951.9 MB/s (910–1017) | +55.0% | **3064.1 MB/s (2963–3160)** | 1529.5 MB/s (1386–1582) | +100.3% | 5.67 / 25.57 ms |
| `trojan-tls` | **2675.8 MB/s (2614–2791)** | 1005.0 MB/s (949–1077) | +166.2% | **3596.2 MB/s (3460–3651)** | 1613.9 MB/s (1445–1730) | +122.8% | 3.24 / 6.16 ms |
| `hysteria2` | **740.5 MB/s (671–891)** | 580.5 MB/s (569–599) | +27.6% | **781.1 MB/s (715–785)** | 531.3 MB/s (524–564) | +47.0% | 2.46 / 3.64 ms |
| `snell-v6` | **2605.5 MB/s (2529–2628)** | 653.5 MB/s (611–674) | +298.7% | **3329.0 MB/s (3268–3490)** | 1187.1 MB/s (1123–1292) | +180.4% | 2.39 / 3.30 ms |
| `vmess` | **1717.4 MB/s (1585–2019)** | 814.6 MB/s (757–852) | +110.8% | **2738.1 MB/s (2691–2924)** | 1452.3 MB/s (1415–1559) | +88.5% | 2.16 / 4.99 ms |
| `anytls` | **2085.7 MB/s (1285–2448)** | 1102.1 MB/s (1064–1212) | +89.2% | **2781.9 MB/s (2421–2904)** | 1965.7 MB/s (1490–2032) | +41.5% | 2.16 / 4.83 ms |
| `tuic` | **678.5 MB/s (570–704)** | 571.5 MB/s (563–636) | +18.7% | **689.6 MB/s (661–720)** | 551.9 MB/s (540–580) | +24.9% | 2.24 / 2.86 ms |
| `naive` | **1941.5 MB/s (1735–2046)** | 672.2 MB/s (654–687) | +188.8% | **2069.2 MB/s (1990–2131)** | 760.6 MB/s (737–800) | +172.0% | 2.66 / 2.88 ms |
| `http` | **5377.1 MB/s (5244–5535)** | 5522.3 MB/s (4682–5605) | -2.6% | **6019.8 MB/s (5293–6183)** | 6142.9 MB/s (4773–6329) | -2.0% | 3.60 / 4.48 ms |
| `socks` | **4868.9 MB/s (4045–5590)** | 5400.7 MB/s (4477–5646) | -9.8% | **5842.4 MB/s (5577–6219)** | 5795.5 MB/s (5534–6043) | +0.8% | 2.13 / 2.91 ms |
| `shadowtls` | **3072.0 MB/s (2729–3130)** | 450.5 MB/s (442–471) | +581.9% | **3622.3 MB/s (3413–3873)** | 749.2 MB/s (716–803) | +383.5% | 2.54 / 30.95 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2843.9 MB/s (2810–3079) | 1237.2 MB/s (1182–1267) | +129.9% | 3560.4 MB/s (3139–3709) | 2727.9 MB/s (2553–2930) | +30.5% |
| `ss-chacha20` | 1519.1 MB/s (1341–1546) | 881.9 MB/s (874–913) | +72.2% | 2131.9 MB/s (1860–2328) | 1798.5 MB/s (1754–1880) | +18.5% |
| `ss-2022` | 3276.9 MB/s (2884–3409) | 1876.6 MB/s (1659–2642) | +74.6% | 3772.5 MB/s (3588–3948) | 3349.1 MB/s (3168–3444) | +12.6% |
| `ss-2022-multi` | 2924.0 MB/s (2857–3241) | N/A | N/A | 3710.3 MB/s (3282–3843) | N/A | N/A |
| `vless-plain` | 2049.7 MB/s (1603–5336) | 3112.8 MB/s (2970–3386) | -34.2% | 5848.5 MB/s (5540–6362) | 5137.9 MB/s (4618–5420) | +13.8% |
| `vless-tls-vision` | 2659.2 MB/s (2514–2771) | 2030.3 MB/s (1776–2645) | +31.0% | 3460.9 MB/s (3231–3578) | 3013.2 MB/s (2655–3136) | +14.9% |
| `vless-reality-vision` | 1475.9 MB/s (1398–1707) | N/A | N/A | 3064.1 MB/s (2963–3160) | N/A | N/A |
| `trojan-tls` | 2675.8 MB/s (2614–2791) | 2026.0 MB/s (1798–2171) | +32.1% | 3596.2 MB/s (3460–3651) | 3193.4 MB/s (3041–3460) | +12.6% |
| `hysteria2` | 740.5 MB/s (671–891) | 639.9 MB/s (529–660) | +15.7% | 781.1 MB/s (715–785) | 713.8 MB/s (535–731) | +9.4% |
| `snell-v6` | 2605.5 MB/s (2529–2628) | 1252.2 MB/s (1211–1362) | +108.1% | 3329.0 MB/s (3268–3490) | 2653.6 MB/s (2495–2801) | +25.5% |
| `vmess` | 1717.4 MB/s (1585–2019) | N/A | N/A | 2738.1 MB/s (2691–2924) | N/A | N/A |
| `anytls` | 2085.7 MB/s (1285–2448) | N/A | N/A | 2781.9 MB/s (2421–2904) | N/A | N/A |
| `tuic` | 678.5 MB/s (570–704) | N/A | N/A | 689.6 MB/s (661–720) | N/A | N/A |
| `naive` | 1941.5 MB/s (1735–2046) | N/A | N/A | 2069.2 MB/s (1990–2131) | N/A | N/A |
| `http` | 5377.1 MB/s (5244–5535) | N/A | N/A | 6019.8 MB/s (5293–6183) | N/A | N/A |
| `socks` | 4868.9 MB/s (4045–5590) | N/A | N/A | 5842.4 MB/s (5577–6219) | N/A | N/A |
| `shadowtls` | 3072.0 MB/s (2729–3130) | N/A | N/A | 3622.3 MB/s (3413–3873) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2843.9 MB/s (2810–3079) | 1813.2 MB/s (1725–1925) | +56.8% | 3560.4 MB/s (3139–3709) | 3059.8 MB/s (2871–3103) | +16.4% | 2.34 / 2.67 ms |
| `ss-chacha20` | 1519.1 MB/s (1341–1546) | 1236.4 MB/s (1062–1273) | +22.9% | 2131.9 MB/s (1860–2328) | 1917.1 MB/s (1763–1969) | +11.2% | 2.36 / 3.05 ms |
| `ss-2022` | 3276.9 MB/s (2884–3409) | 2519.7 MB/s (2173–2549) | +30.1% | 3772.5 MB/s (3588–3948) | 3512.6 MB/s (3439–3642) | +7.4% | 2.60 / 2.06 ms |
| `ss-2022-multi` | 2924.0 MB/s (2857–3241) | 2624.1 MB/s (2145–2839) | +11.4% | 3710.3 MB/s (3282–3843) | 3558.0 MB/s (3446–3688) | +4.3% | 2.62 / 2.30 ms |
| `vless-plain` | 2049.7 MB/s (1603–5336) | 2606.5 MB/s (2488–2736) | -21.4% | 5848.5 MB/s (5540–6362) | 4191.8 MB/s (3902–4410) | +39.5% | 2.25 / 2.58 ms |
| `vless-tls-vision` | 2659.2 MB/s (2514–2771) | 1833.6 MB/s (1654–1963) | +45.0% | 3460.9 MB/s (3231–3578) | 2339.4 MB/s (2250–2597) | +47.9% | 4.11 / 8.76 ms |
| `vless-reality-vision` | 1475.9 MB/s (1398–1707) | N/A | N/A | 3064.1 MB/s (2963–3160) | N/A | N/A | 5.67 / N/A ms |
| `trojan-tls` | 2675.8 MB/s (2614–2791) | 2387.4 MB/s (2302–2441) | +12.1% | 3596.2 MB/s (3460–3651) | 3224.5 MB/s (3081–3262) | +11.5% | 3.24 / 5.10 ms |
| `hysteria2` | 740.5 MB/s (671–891) | 805.0 MB/s (739–852) | -8.0% | 781.1 MB/s (715–785) | 755.5 MB/s (698–782) | +3.4% | 2.46 / 1.96 ms |
| `snell-v6` | 2605.5 MB/s (2529–2628) | 1758.6 MB/s (1532–2218) | +48.2% | 3329.0 MB/s (3268–3490) | 2857.0 MB/s (2704–2931) | +16.5% | 2.39 / 3.18 ms |
| `vmess` | 1717.4 MB/s (1585–2019) | N/A | N/A | 2738.1 MB/s (2691–2924) | N/A | N/A | 2.16 / N/A ms |
| `anytls` | 2085.7 MB/s (1285–2448) | N/A | N/A | 2781.9 MB/s (2421–2904) | N/A | N/A | 2.16 / N/A ms |
| `tuic` | 678.5 MB/s (570–704) | N/A | N/A | 689.6 MB/s (661–720) | N/A | N/A | 2.24 / N/A ms |
| `naive` | 1941.5 MB/s (1735–2046) | N/A | N/A | 2069.2 MB/s (1990–2131) | N/A | N/A | 2.66 / N/A ms |
| `http` | 5377.1 MB/s (5244–5535) | N/A | N/A | 6019.8 MB/s (5293–6183) | N/A | N/A | 3.60 / N/A ms |
| `socks` | 4868.9 MB/s (4045–5590) | N/A | N/A | 5842.4 MB/s (5577–6219) | N/A | N/A | 2.13 / N/A ms |
| `shadowtls` | 3072.0 MB/s (2729–3130) | N/A | N/A | 3622.3 MB/s (3413–3873) | N/A | N/A | 2.54 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2843.9 MB/s (2810–3079) | 880.7 MB/s (870–1009) | +222.9% | 3560.4 MB/s (3139–3709) | 1846.1 MB/s (1704–1967) | +92.9% | 2.34 / 3.13 ms |
| `ss-chacha20` | 1519.1 MB/s (1341–1546) | 768.0 MB/s (742–812) | +97.8% | 2131.9 MB/s (1860–2328) | 1588.9 MB/s (1404–1675) | +34.2% | 2.36 / 2.95 ms |
| `ss-2022` | 3276.9 MB/s (2884–3409) | 1776.8 MB/s (1683–1879) | +84.4% | 3772.5 MB/s (3588–3948) | 2426.2 MB/s (2176–2762) | +55.5% | 2.60 / 3.16 ms |
| `ss-2022-multi` | 2924.0 MB/s (2857–3241) | 1762.8 MB/s (1688–1768) | +65.9% | 3710.3 MB/s (3282–3843) | 2840.4 MB/s (2757–2930) | +30.6% | 2.62 / 3.53 ms |
| `vless-plain` | 2049.7 MB/s (1603–5336) | 5268.7 MB/s (4997–5493) | -61.1% | 5848.5 MB/s (5540–6362) | 6154.8 MB/s (5754–6334) | -5.0% | 2.25 / 1.97 ms |
| `vless-tls-vision` | 2659.2 MB/s (2514–2771) | 1025.3 MB/s (935–1048) | +159.4% | 3460.9 MB/s (3231–3578) | 1919.0 MB/s (1693–2005) | +80.4% | 4.11 / 6.23 ms |
| `vless-reality-vision` | 1475.9 MB/s (1398–1707) | N/A | N/A | 3064.1 MB/s (2963–3160) | N/A | N/A | 5.67 / N/A ms |
| `trojan-tls` | 2675.8 MB/s (2614–2791) | 994.1 MB/s (960–1010) | +169.2% | 3596.2 MB/s (3460–3651) | 1948.9 MB/s (1730–2064) | +84.5% | 3.24 / 9.04 ms |
| `hysteria2` | 740.5 MB/s (671–891) | 556.5 MB/s (507–588) | +33.1% | 781.1 MB/s (715–785) | 510.6 MB/s (504–520) | +53.0% | 2.46 / 2.81 ms |
| `snell-v6` | 2605.5 MB/s (2529–2628) | 877.2 MB/s (758–921) | +197.0% | 3329.0 MB/s (3268–3490) | 1686.8 MB/s (1625–1748) | +97.4% | 2.39 / 4.02 ms |
| `vmess` | 1717.4 MB/s (1585–2019) | 862.9 MB/s (848–950) | +99.0% | 2738.1 MB/s (2691–2924) | 1710.1 MB/s (1606–1837) | +60.1% | 2.16 / 4.54 ms |
| `anytls` | 2085.7 MB/s (1285–2448) | 1783.0 MB/s (1689–1813) | +17.0% | 2781.9 MB/s (2421–2904) | 2330.5 MB/s (2249–2509) | +19.4% | 2.16 / 4.76 ms |
| `tuic` | 678.5 MB/s (570–704) | 468.8 MB/s (456–478) | +44.7% | 689.6 MB/s (661–720) | 492.9 MB/s (481–508) | +39.9% | 2.24 / 2.80 ms |
| `naive` | 1941.5 MB/s (1735–2046) | N/A | N/A | 2069.2 MB/s (1990–2131) | N/A | N/A | 2.66 / N/A ms |
| `http` | 5377.1 MB/s (5244–5535) | 5365.8 MB/s (4477–5786) | +0.2% | 6019.8 MB/s (5293–6183) | 5850.6 MB/s (5403–6200) | +2.9% | 3.60 / 2.87 ms |
| `socks` | 4868.9 MB/s (4045–5590) | 895.6 MB/s (849–1037) | +443.6% | 5842.4 MB/s (5577–6219) | 5266.3 MB/s (1536–5894) | +10.9% | 2.13 / 3.77 ms |
| `shadowtls` | 3072.0 MB/s (2729–3130) | 621.9 MB/s (600–652) | +394.0% | 3622.3 MB/s (3413–3873) | 1003.5 MB/s (942–1009) | +260.9% | 2.54 / 27.46 ms |
