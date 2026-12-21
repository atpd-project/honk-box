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
| `ss-aes256` | **3223.5 MB/s (2915–3383)** | 832.3 MB/s (799–835) | +287.3% | **3432.6 MB/s (3198–3616)** | 1527.5 MB/s (1495–1578) | +124.7% | 1.88 / 2.91 ms |
| `ss-chacha20` | **1518.3 MB/s (1364–1568)** | 717.4 MB/s (714–752) | +111.7% | **1937.4 MB/s (1858–2187)** | 1366.7 MB/s (1321–1408) | +41.8% | 2.16 / 3.07 ms |
| `ss-2022` | **3371.0 MB/s (3018–3447)** | 1713.9 MB/s (1672–1844) | +96.7% | **3684.2 MB/s (3498–4124)** | 2402.8 MB/s (2333–2445) | +53.3% | 3.08 / 3.43 ms |
| `ss-2022-multi` | **3222.6 MB/s (3030–3248)** | 1746.8 MB/s (1465–1776) | +84.5% | **3512.7 MB/s (3422–3845)** | 2278.9 MB/s (2146–2444) | +54.1% | 2.15 / 2.59 ms |
| `vless-plain` | **5980.3 MB/s (5590–6199)** | 3759.2 MB/s (3526–3794) | +59.1% | **6272.6 MB/s (5802–6784)** | 4264.2 MB/s (4122–4463) | +47.1% | 2.36 / 3.67 ms |
| `vless-tls-vision` | **2600.2 MB/s (2486–2716)** | 983.1 MB/s (967–1037) | +164.5% | **3308.1 MB/s (3263–3482)** | 1654.1 MB/s (1532–1760) | +100.0% | 5.25 / 7.97 ms |
| `vless-reality-vision` | **2636.2 MB/s (2544–2679)** | 1016.8 MB/s (941–1076) | +159.3% | **3430.8 MB/s (3215–3553)** | 1552.9 MB/s (1530–1596) | +120.9% | 5.12 / 24.57 ms |
| `trojan-tls` | **2964.8 MB/s (2726–3030)** | 1007.3 MB/s (1005–1091) | +194.3% | **3746.0 MB/s (3540–4003)** | 1673.8 MB/s (1602–1833) | +123.8% | 4.81 / 9.73 ms |
| `hysteria2` | **792.7 MB/s (711–858)** | 600.5 MB/s (583–635) | +32.0% | **781.4 MB/s (769–806)** | 556.1 MB/s (537–559) | +40.5% | 2.34 / 3.30 ms |
| `snell-v6` | **2635.4 MB/s (2493–2688)** | 605.7 MB/s (599–678) | +335.1% | **3289.4 MB/s (3125–3438)** | 1266.5 MB/s (1208–1313) | +159.7% | 2.35 / 3.73 ms |
| `vmess` | **1700.3 MB/s (1494–2185)** | 843.0 MB/s (800–903) | +101.7% | **2827.4 MB/s (2720–3083)** | 1572.1 MB/s (1216–1642) | +79.9% | 2.52 / 3.48 ms |
| `anytls` | **2041.4 MB/s (1418–2761)** | 1088.6 MB/s (937–1165) | +87.5% | **2927.4 MB/s (2165–3016)** | 1889.0 MB/s (1617–2093) | +55.0% | 2.48 / 5.62 ms |
| `tuic` | **650.6 MB/s (591–708)** | 609.5 MB/s (583–640) | +6.7% | **697.8 MB/s (659–702)** | 575.7 MB/s (547–591) | +21.2% | 2.30 / 2.85 ms |
| `naive` | **2100.9 MB/s (1924–2126)** | 632.0 MB/s (604–658) | +232.4% | **2006.7 MB/s (1921–2051)** | 804.5 MB/s (785–807) | +149.4% | 2.76 / 3.80 ms |
| `http` | **5690.4 MB/s (5147–6080)** | 5589.6 MB/s (4405–5681) | +1.8% | **6410.2 MB/s (6385–6770)** | 5039.5 MB/s (4865–5267) | +27.2% | 2.73 / 2.68 ms |
| `socks` | **5387.1 MB/s (4958–5674)** | 5421.9 MB/s (5343–5762) | -0.6% | **6338.9 MB/s (6146–6528)** | 5193.6 MB/s (4325–5489) | +22.1% | 2.45 / 3.12 ms |
| `shadowtls` | **3259.2 MB/s (3100–3354)** | 465.2 MB/s (435–476) | +600.6% | **3909.2 MB/s (3629–4166)** | 775.7 MB/s (691–827) | +404.0% | 2.42 / 10.67 ms |
| `shadowtls-ss2022` | **3191.0 MB/s (3052–3364)** | 617.9 MB/s (585–670) | +416.4% | **3841.9 MB/s (3668–4100)** | 1019.3 MB/s (933–1065) | +276.9% | 2.69 / 19.38 ms |
| `shadowtls-snell-v6` | **2377.5 MB/s (2371–2918)** | 503.8 MB/s (473–513) | +371.9% | **3383.7 MB/s (3357–3522)** | 881.3 MB/s (854–908) | +284.0% | 2.58 / 18.14 ms |
| `shadowtls-vless-plain` | **5580.5 MB/s (5242–5832)** | 722.8 MB/s (710–741) | +672.0% | **6460.4 MB/s (6148–6734)** | 1277.8 MB/s (1239–1337) | +405.6% | 2.09 / 13.93 ms |
| `shadowtls-vmess` | **1859.7 MB/s (1670–2345)** | 462.9 MB/s (440–483) | +301.8% | **2939.1 MB/s (2870–3018)** | 796.9 MB/s (764–852) | +268.8% | 2.88 / 17.20 ms |
| `shadowtls-trojan` | **2728.6 MB/s (2650–3107)** | 561.9 MB/s (536–589) | +385.6% | **3796.5 MB/s (3744–3871)** | 972.5 MB/s (892–995) | +290.4% | 3.76 / 22.45 ms |
| `trusttunnel-h2` | **1550.3 MB/s (1486–1658)** | - | - | **2464.7 MB/s (2402–2570)** | - | - | 2.43 / - ms |
| `trusttunnel-h3` | **684.3 MB/s (603–715)** | - | - | **1151.1 MB/s (890–1225)** | - | - | 2.47 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3223.5 MB/s (2915–3383) | 1286.2 MB/s (1273–1289) | +150.6% | 3432.6 MB/s (3198–3616) | 2639.0 MB/s (2535–2861) | +30.1% |
| `ss-chacha20` | 1518.3 MB/s (1364–1568) | 898.6 MB/s (883–975) | +69.0% | 1937.4 MB/s (1858–2187) | 1732.5 MB/s (1719–1863) | +11.8% |
| `ss-2022` | 3371.0 MB/s (3018–3447) | 1959.4 MB/s (1661–2015) | +72.0% | 3684.2 MB/s (3498–4124) | 3393.0 MB/s (3153–3417) | +8.6% |
| `ss-2022-multi` | 3222.6 MB/s (3030–3248) | N/A | N/A | 3512.7 MB/s (3422–3845) | N/A | N/A |
| `vless-plain` | 5980.3 MB/s (5590–6199) | 3388.0 MB/s (3035–3612) | +76.5% | 6272.6 MB/s (5802–6784) | 5089.4 MB/s (4825–5345) | +23.2% |
| `vless-tls-vision` | 2600.2 MB/s (2486–2716) | 2104.7 MB/s (1771–2250) | +23.5% | 3308.1 MB/s (3263–3482) | 3091.1 MB/s (2930–3263) | +7.0% |
| `vless-reality-vision` | 2636.2 MB/s (2544–2679) | 1625.3 MB/s (1529–1787) | +62.2% | 3430.8 MB/s (3215–3553) | 2701.2 MB/s (2636–2860) | +27.0% |
| `trojan-tls` | 2964.8 MB/s (2726–3030) | 2028.8 MB/s (1844–2241) | +46.1% | 3746.0 MB/s (3540–4003) | 3369.6 MB/s (3139–3464) | +11.2% |
| `hysteria2` | 792.7 MB/s (711–858) | 633.2 MB/s (613–665) | +25.2% | 781.4 MB/s (769–806) | 719.9 MB/s (704–724) | +8.5% |
| `snell-v6` | 2635.4 MB/s (2493–2688) | 1407.6 MB/s (1391–1655) | +87.2% | 3289.4 MB/s (3125–3438) | 2671.4 MB/s (2491–2744) | +23.1% |
| `vmess` | 1700.3 MB/s (1494–2185) | N/A | N/A | 2827.4 MB/s (2720–3083) | N/A | N/A |
| `anytls` | 2041.4 MB/s (1418–2761) | N/A | N/A | 2927.4 MB/s (2165–3016) | N/A | N/A |
| `tuic` | 650.6 MB/s (591–708) | N/A | N/A | 697.8 MB/s (659–702) | N/A | N/A |
| `naive` | 2100.9 MB/s (1924–2126) | N/A | N/A | 2006.7 MB/s (1921–2051) | N/A | N/A |
| `http` | 5690.4 MB/s (5147–6080) | N/A | N/A | 6410.2 MB/s (6385–6770) | N/A | N/A |
| `socks` | 5387.1 MB/s (4958–5674) | N/A | N/A | 6338.9 MB/s (6146–6528) | N/A | N/A |
| `shadowtls` | 3259.2 MB/s (3100–3354) | N/A | N/A | 3909.2 MB/s (3629–4166) | N/A | N/A |
| `shadowtls-ss2022` | 3191.0 MB/s (3052–3364) | N/A | N/A | 3841.9 MB/s (3668–4100) | N/A | N/A |
| `shadowtls-snell-v6` | 2377.5 MB/s (2371–2918) | N/A | N/A | 3383.7 MB/s (3357–3522) | N/A | N/A |
| `shadowtls-vless-plain` | 5580.5 MB/s (5242–5832) | N/A | N/A | 6460.4 MB/s (6148–6734) | N/A | N/A |
| `shadowtls-vmess` | 1859.7 MB/s (1670–2345) | N/A | N/A | 2939.1 MB/s (2870–3018) | N/A | N/A |
| `shadowtls-trojan` | 2728.6 MB/s (2650–3107) | N/A | N/A | 3796.5 MB/s (3744–3871) | N/A | N/A |
| `trusttunnel-h2` | 1550.3 MB/s (1486–1658) | N/A | N/A | 2464.7 MB/s (2402–2570) | N/A | N/A |
| `trusttunnel-h3` | 684.3 MB/s (603–715) | N/A | N/A | 1151.1 MB/s (890–1225) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1550.3 MB/s (1486–1658) | 630.0 MB/s (603–663) | +146.1% | 2464.7 MB/s (2402–2570) | 828.4 MB/s (794–898) | +197.5% | 2.43 / 3.20 ms | 0.406 / 2.406 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3223.5 MB/s (2915–3383) | 1826.9 MB/s (1720–1841) | +76.4% | 3432.6 MB/s (3198–3616) | 3001.4 MB/s (2768–3152) | +14.4% | 1.88 / 2.93 ms |
| `ss-chacha20` | 1518.3 MB/s (1364–1568) | 1188.5 MB/s (1144–1205) | +27.7% | 1937.4 MB/s (1858–2187) | 1901.1 MB/s (1831–1950) | +1.9% | 2.16 / 2.21 ms |
| `ss-2022` | 3371.0 MB/s (3018–3447) | 2671.2 MB/s (2239–2719) | +26.2% | 3684.2 MB/s (3498–4124) | 3589.0 MB/s (3427–3748) | +2.7% | 3.08 / 2.70 ms |
| `ss-2022-multi` | 3222.6 MB/s (3030–3248) | 2511.8 MB/s (2102–2833) | +28.3% | 3512.7 MB/s (3422–3845) | 3756.7 MB/s (3508–3819) | -6.5% | 2.15 / 2.09 ms |
| `vless-plain` | 5980.3 MB/s (5590–6199) | 2800.6 MB/s (2326–2840) | +113.5% | 6272.6 MB/s (5802–6784) | 4118.4 MB/s (3939–4420) | +52.3% | 2.36 / 2.76 ms |
| `vless-tls-vision` | 2600.2 MB/s (2486–2716) | 1825.5 MB/s (1663–1954) | +42.4% | 3308.1 MB/s (3263–3482) | 2910.6 MB/s (2726–2989) | +13.7% | 5.25 / 4.85 ms |
| `vless-reality-vision` | 2636.2 MB/s (2544–2679) | N/A | N/A | 3430.8 MB/s (3215–3553) | N/A | N/A | 5.12 / N/A ms |
| `trojan-tls` | 2964.8 MB/s (2726–3030) | 2282.1 MB/s (2204–2427) | +29.9% | 3746.0 MB/s (3540–4003) | 3292.1 MB/s (2913–3431) | +13.8% | 4.81 / 6.95 ms |
| `hysteria2` | 792.7 MB/s (711–858) | 836.7 MB/s (735–868) | -5.3% | 781.4 MB/s (769–806) | 761.6 MB/s (740–770) | +2.6% | 2.34 / 2.56 ms |
| `snell-v6` | 2635.4 MB/s (2493–2688) | 1775.0 MB/s (1743–1991) | +48.5% | 3289.4 MB/s (3125–3438) | 2897.2 MB/s (2785–3048) | +13.5% | 2.35 / 3.24 ms |
| `vmess` | 1700.3 MB/s (1494–2185) | N/A | N/A | 2827.4 MB/s (2720–3083) | N/A | N/A | 2.52 / N/A ms |
| `anytls` | 2041.4 MB/s (1418–2761) | N/A | N/A | 2927.4 MB/s (2165–3016) | N/A | N/A | 2.48 / N/A ms |
| `tuic` | 650.6 MB/s (591–708) | N/A | N/A | 697.8 MB/s (659–702) | N/A | N/A | 2.30 / N/A ms |
| `naive` | 2100.9 MB/s (1924–2126) | N/A | N/A | 2006.7 MB/s (1921–2051) | N/A | N/A | 2.76 / N/A ms |
| `http` | 5690.4 MB/s (5147–6080) | N/A | N/A | 6410.2 MB/s (6385–6770) | N/A | N/A | 2.73 / N/A ms |
| `socks` | 5387.1 MB/s (4958–5674) | N/A | N/A | 6338.9 MB/s (6146–6528) | N/A | N/A | 2.45 / N/A ms |
| `shadowtls` | 3259.2 MB/s (3100–3354) | N/A | N/A | 3909.2 MB/s (3629–4166) | N/A | N/A | 2.42 / N/A ms |
| `shadowtls-ss2022` | 3191.0 MB/s (3052–3364) | N/A | N/A | 3841.9 MB/s (3668–4100) | N/A | N/A | 2.69 / N/A ms |
| `shadowtls-snell-v6` | 2377.5 MB/s (2371–2918) | N/A | N/A | 3383.7 MB/s (3357–3522) | N/A | N/A | 2.58 / N/A ms |
| `shadowtls-vless-plain` | 5580.5 MB/s (5242–5832) | N/A | N/A | 6460.4 MB/s (6148–6734) | N/A | N/A | 2.09 / N/A ms |
| `shadowtls-vmess` | 1859.7 MB/s (1670–2345) | N/A | N/A | 2939.1 MB/s (2870–3018) | N/A | N/A | 2.88 / N/A ms |
| `shadowtls-trojan` | 2728.6 MB/s (2650–3107) | N/A | N/A | 3796.5 MB/s (3744–3871) | N/A | N/A | 3.76 / N/A ms |
| `trusttunnel-h2` | 1550.3 MB/s (1486–1658) | N/A | N/A | 2464.7 MB/s (2402–2570) | N/A | N/A | 2.43 / N/A ms |
| `trusttunnel-h3` | 684.3 MB/s (603–715) | N/A | N/A | 1151.1 MB/s (890–1225) | N/A | N/A | 2.47 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3223.5 MB/s (2915–3383) | 950.2 MB/s (883–1022) | +239.2% | 3432.6 MB/s (3198–3616) | 1877.8 MB/s (1702–2007) | +82.8% | 1.88 / 3.63 ms |
| `ss-chacha20` | 1518.3 MB/s (1364–1568) | 768.4 MB/s (760–803) | +97.6% | 1937.4 MB/s (1858–2187) | 1460.9 MB/s (1317–1643) | +32.6% | 2.16 / 2.61 ms |
| `ss-2022` | 3371.0 MB/s (3018–3447) | 1646.2 MB/s (1607–1865) | +104.8% | 3684.2 MB/s (3498–4124) | 2864.5 MB/s (2794–2894) | +28.6% | 3.08 / 3.27 ms |
| `ss-2022-multi` | 3222.6 MB/s (3030–3248) | 1688.7 MB/s (1631–1799) | +90.8% | 3512.7 MB/s (3422–3845) | 2813.0 MB/s (2269–2949) | +24.9% | 2.15 / 2.49 ms |
| `vless-plain` | 5980.3 MB/s (5590–6199) | 5577.9 MB/s (4512–6038) | +7.2% | 6272.6 MB/s (5802–6784) | 5990.2 MB/s (5627–6312) | +4.7% | 2.36 / 2.79 ms |
| `vless-tls-vision` | 2600.2 MB/s (2486–2716) | 1058.1 MB/s (974–1078) | +145.7% | 3308.1 MB/s (3263–3482) | 2083.9 MB/s (1862–2096) | +58.7% | 5.25 / 4.85 ms |
| `vless-reality-vision` | 2636.2 MB/s (2544–2679) | N/A | N/A | 3430.8 MB/s (3215–3553) | N/A | N/A | 5.12 / N/A ms |
| `trojan-tls` | 2964.8 MB/s (2726–3030) | 1020.3 MB/s (964–1110) | +190.6% | 3746.0 MB/s (3540–4003) | 2022.2 MB/s (1849–2248) | +85.2% | 4.81 / 5.57 ms |
| `hysteria2` | 792.7 MB/s (711–858) | 596.8 MB/s (530–619) | +32.8% | 781.4 MB/s (769–806) | 529.7 MB/s (491–551) | +47.5% | 2.34 / 2.93 ms |
| `snell-v6` | 2635.4 MB/s (2493–2688) | 864.9 MB/s (756–956) | +204.7% | 3289.4 MB/s (3125–3438) | 1733.6 MB/s (1443–1830) | +89.7% | 2.35 / 3.93 ms |
| `vmess` | 1700.3 MB/s (1494–2185) | 940.7 MB/s (877–967) | +80.7% | 2827.4 MB/s (2720–3083) | 1730.1 MB/s (1621–1891) | +63.4% | 2.52 / 3.86 ms |
| `anytls` | 2041.4 MB/s (1418–2761) | 1731.8 MB/s (1704–1818) | +17.9% | 2927.4 MB/s (2165–3016) | 2382.4 MB/s (2320–2528) | +22.9% | 2.48 / 6.19 ms |
| `tuic` | 650.6 MB/s (591–708) | 462.0 MB/s (460–473) | +40.8% | 697.8 MB/s (659–702) | 484.5 MB/s (477–493) | +44.0% | 2.30 / 2.91 ms |
| `naive` | 2100.9 MB/s (1924–2126) | N/A | N/A | 2006.7 MB/s (1921–2051) | N/A | N/A | 2.76 / N/A ms |
| `http` | 5690.4 MB/s (5147–6080) | 5266.9 MB/s (4990–5729) | +8.0% | 6410.2 MB/s (6385–6770) | 6266.6 MB/s (5943–6593) | +2.3% | 2.73 / 3.14 ms |
| `socks` | 5387.1 MB/s (4958–5674) | 5522.7 MB/s (4671–5688) | -2.5% | 6338.9 MB/s (6146–6528) | 3182.6 MB/s (1939–6404) | +99.2% | 2.45 / 3.15 ms |
| `shadowtls` | 3259.2 MB/s (3100–3354) | 634.3 MB/s (611–644) | +413.8% | 3909.2 MB/s (3629–4166) | 1029.2 MB/s (999–1107) | +279.8% | 2.42 / 17.78 ms |
| `shadowtls-ss2022` | 3191.0 MB/s (3052–3364) | 816.4 MB/s (805–822) | +290.8% | 3841.9 MB/s (3668–4100) | 1185.2 MB/s (1160–1219) | +224.2% | 2.69 / 17.93 ms |
| `shadowtls-snell-v6` | 2377.5 MB/s (2371–2918) | 597.8 MB/s (575–612) | +297.7% | 3383.7 MB/s (3357–3522) | 996.4 MB/s (979–1008) | +239.6% | 2.58 / 19.82 ms |
| `shadowtls-vless-plain` | 5580.5 MB/s (5242–5832) | 714.6 MB/s (704–729) | +681.0% | 6460.4 MB/s (6148–6734) | 1145.0 MB/s (1080–1206) | +464.2% | 2.09 / 16.17 ms |
| `shadowtls-vmess` | 1859.7 MB/s (1670–2345) | 609.2 MB/s (582–648) | +205.3% | 2939.1 MB/s (2870–3018) | 1033.7 MB/s (971–1035) | +184.3% | 2.88 / 15.82 ms |
| `shadowtls-trojan` | 2728.6 MB/s (2650–3107) | 622.8 MB/s (593–636) | +338.1% | 3796.5 MB/s (3744–3871) | 1044.9 MB/s (993–1078) | +263.3% | 3.76 / 13.47 ms |
| `trusttunnel-h2` | 1550.3 MB/s (1486–1658) | N/A | N/A | 2464.7 MB/s (2402–2570) | N/A | N/A | 2.43 / N/A ms |
| `trusttunnel-h3` | 684.3 MB/s (603–715) | N/A | N/A | 1151.1 MB/s (890–1225) | N/A | N/A | 2.47 / N/A ms |
