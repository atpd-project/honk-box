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
| `ss-aes256` | **3123.2 MB/s (2833–3167)** | 800.7 MB/s (772–836) | +290.0% | **3475.2 MB/s (3229–3627)** | 1526.5 MB/s (1434–1541) | +127.7% | 2.59 / 3.46 ms |
| `ss-chacha20` | **1522.5 MB/s (1356–1570)** | 672.8 MB/s (666–694) | +126.3% | **1844.7 MB/s (1757–2095)** | 1237.7 MB/s (1153–1324) | +49.0% | 2.49 / 2.81 ms |
| `ss-2022` | **3140.7 MB/s (2902–3314)** | 1680.0 MB/s (1484–1767) | +86.9% | **3751.3 MB/s (3123–3765)** | 2116.6 MB/s (2089–2522) | +77.2% | 2.58 / 3.77 ms |
| `ss-2022-multi` | **3364.6 MB/s (2725–3425)** | 1644.9 MB/s (1454–1731) | +104.5% | **3110.3 MB/s (2246–3833)** | 2213.2 MB/s (2024–2282) | +40.5% | 2.54 / 3.76 ms |
| `vless-plain` | **5715.5 MB/s (5288–5812)** | 3572.2 MB/s (3413–3756) | +60.0% | **6100.2 MB/s (5667–6322)** | 4458.5 MB/s (4091–4814) | +36.8% | 2.50 / 2.86 ms |
| `vless-tls-vision` | **2592.7 MB/s (2419–2794)** | 961.4 MB/s (902–983) | +169.7% | **3224.8 MB/s (2999–3373)** | 1566.8 MB/s (1518–1651) | +105.8% | 3.59 / 10.89 ms |
| `vless-reality-vision` | **2403.7 MB/s (2356–2619)** | 932.3 MB/s (897–938) | +157.8% | **3194.2 MB/s (2964–3223)** | 1491.5 MB/s (1481–1628) | +114.2% | 7.20 / 18.48 ms |
| `trojan-tls` | **2798.6 MB/s (2699–2900)** | 1005.2 MB/s (910–1159) | +178.4% | **3602.5 MB/s (3445–3750)** | 1555.7 MB/s (1490–1713) | +131.6% | 2.83 / 10.35 ms |
| `hysteria2` | **736.0 MB/s (636–838)** | 563.5 MB/s (544–579) | +30.6% | **746.2 MB/s (703–792)** | 514.8 MB/s (490–532) | +45.0% | 3.00 / 3.71 ms |
| `snell-v6` | **2487.6 MB/s (2112–2555)** | 619.0 MB/s (586–640) | +301.9% | **3242.6 MB/s (3097–3493)** | 1208.0 MB/s (1147–1344) | +168.4% | 2.99 / 4.25 ms |
| `vmess` | **1760.1 MB/s (1485–2231)** | 773.2 MB/s (726–805) | +127.6% | **2691.6 MB/s (2610–2734)** | 1397.8 MB/s (1348–1452) | +92.6% | 2.22 / 4.38 ms |
| `anytls` | **1685.8 MB/s (1298–2117)** | 1087.4 MB/s (1035–1308) | +55.0% | **2498.3 MB/s (2432–2776)** | 1927.8 MB/s (1669–2118) | +29.6% | 2.65 / 3.46 ms |
| `tuic` | **626.7 MB/s (587–640)** | 551.8 MB/s (528–624) | +13.6% | **683.1 MB/s (670–690)** | 521.8 MB/s (508–539) | +30.9% | 2.92 / 3.48 ms |
| `naive` | **2053.8 MB/s (1885–2146)** | 650.5 MB/s (641–664) | +215.7% | **1831.1 MB/s (1677–1965)** | 761.7 MB/s (737–785) | +140.4% | 2.85 / 5.81 ms |
| `http` | **5535.9 MB/s (5368–5609)** | 5271.8 MB/s (5030–5498) | +5.0% | **5663.8 MB/s (5562–6205)** | 5581.3 MB/s (5234–5774) | +1.5% | 2.51 / 2.76 ms |
| `socks` | **5390.2 MB/s (5250–5532)** | 5307.8 MB/s (5296–5502) | +1.6% | **6005.1 MB/s (5740–6269)** | 5827.3 MB/s (5601–5937) | +3.0% | 2.38 / 3.16 ms |
| `shadowtls` | **2955.2 MB/s (2706–3208)** | 451.3 MB/s (425–471) | +554.9% | **3561.6 MB/s (3479–3819)** | 746.1 MB/s (723–768) | +377.4% | 2.74 / 21.76 ms |
| `shadowtls-ss2022` | **3088.0 MB/s (2853–3374)** | 611.9 MB/s (577–665) | +404.6% | **3819.3 MB/s (3178–3921)** | 990.0 MB/s (926–1041) | +285.8% | 2.70 / 22.35 ms |
| `shadowtls-snell-v6` | **2501.7 MB/s (2130–2587)** | 463.9 MB/s (453–482) | +439.3% | **3393.8 MB/s (2818–3419)** | 850.4 MB/s (815–867) | +299.1% | 2.95 / 22.31 ms |
| `shadowtls-vless-plain` | **5305.3 MB/s (5066–5698)** | 721.5 MB/s (706–742) | +635.3% | **3869.2 MB/s (3411–6057)** | 1272.3 MB/s (1223–1369) | +204.1% | 2.59 / 20.80 ms |
| `shadowtls-vmess` | **1637.5 MB/s (1460–1996)** | 444.0 MB/s (430–490) | +268.8% | **2769.4 MB/s (2659–2854)** | 722.5 MB/s (708–804) | +283.3% | 2.69 / 20.67 ms |
| `shadowtls-trojan` | **2899.5 MB/s (2576–2976)** | 558.9 MB/s (518–588) | +418.8% | **3372.0 MB/s (2880–3622)** | 933.3 MB/s (810–959) | +261.3% | 4.91 / 27.43 ms |
| `trusttunnel-h2` | **1536.9 MB/s (1474–1569)** | - | - | **2407.5 MB/s (2239–2466)** | - | - | 2.56 / - ms |
| `trusttunnel-h3` | **674.5 MB/s (586–677)** | - | - | **1090.0 MB/s (1082–1121)** | - | - | 2.81 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3123.2 MB/s (2833–3167) | 1177.9 MB/s (1158–1388) | +165.1% | 3475.2 MB/s (3229–3627) | 2690.8 MB/s (2511–2862) | +29.2% |
| `ss-chacha20` | 1522.5 MB/s (1356–1570) | 831.9 MB/s (821–946) | +83.0% | 1844.7 MB/s (1757–2095) | 1698.2 MB/s (1643–1827) | +8.6% |
| `ss-2022` | 3140.7 MB/s (2902–3314) | 1825.5 MB/s (1623–1856) | +72.1% | 3751.3 MB/s (3123–3765) | 3035.5 MB/s (2876–3084) | +23.6% |
| `ss-2022-multi` | 3364.6 MB/s (2725–3425) | N/A | N/A | 3110.3 MB/s (2246–3833) | N/A | N/A |
| `vless-plain` | 5715.5 MB/s (5288–5812) | 3016.0 MB/s (2857–3337) | +89.5% | 6100.2 MB/s (5667–6322) | 4741.4 MB/s (4529–5299) | +28.7% |
| `vless-tls-vision` | 2592.7 MB/s (2419–2794) | 1831.0 MB/s (1651–1985) | +41.6% | 3224.8 MB/s (2999–3373) | 2888.8 MB/s (2800–3005) | +11.6% |
| `vless-reality-vision` | 2403.7 MB/s (2356–2619) | 1497.4 MB/s (1356–1743) | +60.5% | 3194.2 MB/s (2964–3223) | 2522.3 MB/s (2450–2894) | +26.6% |
| `trojan-tls` | 2798.6 MB/s (2699–2900) | 1887.6 MB/s (1769–2094) | +48.3% | 3602.5 MB/s (3445–3750) | 3344.8 MB/s (3093–3405) | +7.7% |
| `hysteria2` | 736.0 MB/s (636–838) | 623.7 MB/s (593–642) | +18.0% | 746.2 MB/s (703–792) | 687.1 MB/s (667–714) | +8.6% |
| `snell-v6` | 2487.6 MB/s (2112–2555) | 1261.6 MB/s (1190–1384) | +97.2% | 3242.6 MB/s (3097–3493) | 2536.3 MB/s (2402–2686) | +27.8% |
| `vmess` | 1760.1 MB/s (1485–2231) | N/A | N/A | 2691.6 MB/s (2610–2734) | N/A | N/A |
| `anytls` | 1685.8 MB/s (1298–2117) | N/A | N/A | 2498.3 MB/s (2432–2776) | N/A | N/A |
| `tuic` | 626.7 MB/s (587–640) | N/A | N/A | 683.1 MB/s (670–690) | N/A | N/A |
| `naive` | 2053.8 MB/s (1885–2146) | N/A | N/A | 1831.1 MB/s (1677–1965) | N/A | N/A |
| `http` | 5535.9 MB/s (5368–5609) | N/A | N/A | 5663.8 MB/s (5562–6205) | N/A | N/A |
| `socks` | 5390.2 MB/s (5250–5532) | N/A | N/A | 6005.1 MB/s (5740–6269) | N/A | N/A |
| `shadowtls` | 2955.2 MB/s (2706–3208) | N/A | N/A | 3561.6 MB/s (3479–3819) | N/A | N/A |
| `shadowtls-ss2022` | 3088.0 MB/s (2853–3374) | N/A | N/A | 3819.3 MB/s (3178–3921) | N/A | N/A |
| `shadowtls-snell-v6` | 2501.7 MB/s (2130–2587) | N/A | N/A | 3393.8 MB/s (2818–3419) | N/A | N/A |
| `shadowtls-vless-plain` | 5305.3 MB/s (5066–5698) | N/A | N/A | 3869.2 MB/s (3411–6057) | N/A | N/A |
| `shadowtls-vmess` | 1637.5 MB/s (1460–1996) | N/A | N/A | 2769.4 MB/s (2659–2854) | N/A | N/A |
| `shadowtls-trojan` | 2899.5 MB/s (2576–2976) | N/A | N/A | 3372.0 MB/s (2880–3622) | N/A | N/A |
| `trusttunnel-h2` | 1536.9 MB/s (1474–1569) | N/A | N/A | 2407.5 MB/s (2239–2466) | N/A | N/A |
| `trusttunnel-h3` | 674.5 MB/s (586–677) | N/A | N/A | 1090.0 MB/s (1082–1121) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1536.9 MB/s (1474–1569) | 617.2 MB/s (594–631) | +149.0% | 2407.5 MB/s (2239–2466) | 794.3 MB/s (747–847) | +203.1% | 2.56 / 3.04 ms | 0.469 / 2.406 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3123.2 MB/s (2833–3167) | 1780.9 MB/s (1686–1802) | +75.4% | 3475.2 MB/s (3229–3627) | 2980.0 MB/s (2787–3045) | +16.6% | 2.59 / 2.98 ms |
| `ss-chacha20` | 1522.5 MB/s (1356–1570) | 1187.4 MB/s (1138–1238) | +28.2% | 1844.7 MB/s (1757–2095) | 1852.4 MB/s (1741–1966) | -0.4% | 2.49 / 3.24 ms |
| `ss-2022` | 3140.7 MB/s (2902–3314) | 2432.4 MB/s (2396–2770) | +29.1% | 3751.3 MB/s (3123–3765) | 3427.1 MB/s (3252–3432) | +9.5% | 2.58 / 2.61 ms |
| `ss-2022-multi` | 3364.6 MB/s (2725–3425) | 2674.2 MB/s (2565–2722) | +25.8% | 3110.3 MB/s (2246–3833) | 3443.6 MB/s (3410–3541) | -9.7% | 2.54 / 2.98 ms |
| `vless-plain` | 5715.5 MB/s (5288–5812) | 1096.9 MB/s (907–1138) | +421.0% | 6100.2 MB/s (5667–6322) | 3309.1 MB/s (2105–3763) | +84.3% | 2.50 / 2.46 ms |
| `vless-tls-vision` | 2592.7 MB/s (2419–2794) | 1689.0 MB/s (1579–1856) | +53.5% | 3224.8 MB/s (2999–3373) | 2818.1 MB/s (2727–2966) | +14.4% | 3.59 / 6.64 ms |
| `vless-reality-vision` | 2403.7 MB/s (2356–2619) | N/A | N/A | 3194.2 MB/s (2964–3223) | N/A | N/A | 7.20 / N/A ms |
| `trojan-tls` | 2798.6 MB/s (2699–2900) | 2211.7 MB/s (2171–2320) | +26.5% | 3602.5 MB/s (3445–3750) | 3193.3 MB/s (3121–3325) | +12.8% | 2.83 / 4.69 ms |
| `hysteria2` | 736.0 MB/s (636–838) | 773.5 MB/s (670–801) | -4.9% | 746.2 MB/s (703–792) | 723.0 MB/s (711–727) | +3.2% | 3.00 / 2.41 ms |
| `snell-v6` | 2487.6 MB/s (2112–2555) | 1783.8 MB/s (1698–1960) | +39.5% | 3242.6 MB/s (3097–3493) | 2755.3 MB/s (2673–2814) | +17.7% | 2.99 / 2.92 ms |
| `vmess` | 1760.1 MB/s (1485–2231) | N/A | N/A | 2691.6 MB/s (2610–2734) | N/A | N/A | 2.22 / N/A ms |
| `anytls` | 1685.8 MB/s (1298–2117) | N/A | N/A | 2498.3 MB/s (2432–2776) | N/A | N/A | 2.65 / N/A ms |
| `tuic` | 626.7 MB/s (587–640) | N/A | N/A | 683.1 MB/s (670–690) | N/A | N/A | 2.92 / N/A ms |
| `naive` | 2053.8 MB/s (1885–2146) | N/A | N/A | 1831.1 MB/s (1677–1965) | N/A | N/A | 2.85 / N/A ms |
| `http` | 5535.9 MB/s (5368–5609) | N/A | N/A | 5663.8 MB/s (5562–6205) | N/A | N/A | 2.51 / N/A ms |
| `socks` | 5390.2 MB/s (5250–5532) | N/A | N/A | 6005.1 MB/s (5740–6269) | N/A | N/A | 2.38 / N/A ms |
| `shadowtls` | 2955.2 MB/s (2706–3208) | N/A | N/A | 3561.6 MB/s (3479–3819) | N/A | N/A | 2.74 / N/A ms |
| `shadowtls-ss2022` | 3088.0 MB/s (2853–3374) | N/A | N/A | 3819.3 MB/s (3178–3921) | N/A | N/A | 2.70 / N/A ms |
| `shadowtls-snell-v6` | 2501.7 MB/s (2130–2587) | N/A | N/A | 3393.8 MB/s (2818–3419) | N/A | N/A | 2.95 / N/A ms |
| `shadowtls-vless-plain` | 5305.3 MB/s (5066–5698) | N/A | N/A | 3869.2 MB/s (3411–6057) | N/A | N/A | 2.59 / N/A ms |
| `shadowtls-vmess` | 1637.5 MB/s (1460–1996) | N/A | N/A | 2769.4 MB/s (2659–2854) | N/A | N/A | 2.69 / N/A ms |
| `shadowtls-trojan` | 2899.5 MB/s (2576–2976) | N/A | N/A | 3372.0 MB/s (2880–3622) | N/A | N/A | 4.91 / N/A ms |
| `trusttunnel-h2` | 1536.9 MB/s (1474–1569) | N/A | N/A | 2407.5 MB/s (2239–2466) | N/A | N/A | 2.56 / N/A ms |
| `trusttunnel-h3` | 674.5 MB/s (586–677) | N/A | N/A | 1090.0 MB/s (1082–1121) | N/A | N/A | 2.81 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 3123.2 MB/s (2833–3167) | 849.3 MB/s (785–858) | +267.7% | 3475.2 MB/s (3229–3627) | 1774.9 MB/s (1674–1879) | +95.8% | 2.59 / 2.60 ms |
| `ss-chacha20` | 1522.5 MB/s (1356–1570) | 764.9 MB/s (753–800) | +99.1% | 1844.7 MB/s (1757–2095) | 1438.1 MB/s (1354–1691) | +28.3% | 2.49 / 2.75 ms |
| `ss-2022` | 3140.7 MB/s (2902–3314) | 1740.5 MB/s (1694–1895) | +80.5% | 3751.3 MB/s (3123–3765) | 2689.4 MB/s (2467–2966) | +39.5% | 2.58 / 2.82 ms |
| `ss-2022-multi` | 3364.6 MB/s (2725–3425) | 1675.5 MB/s (1546–1766) | +100.8% | 3110.3 MB/s (2246–3833) | 2685.4 MB/s (2485–2719) | +15.8% | 2.54 / 2.25 ms |
| `vless-plain` | 5715.5 MB/s (5288–5812) | 4922.6 MB/s (4577–5373) | +16.1% | 6100.2 MB/s (5667–6322) | 3162.3 MB/s (1812–3453) | +92.9% | 2.50 / 2.64 ms |
| `vless-tls-vision` | 2592.7 MB/s (2419–2794) | 1005.8 MB/s (998–1083) | +157.8% | 3224.8 MB/s (2999–3373) | 1955.3 MB/s (1922–2012) | +64.9% | 3.59 / 7.67 ms |
| `vless-reality-vision` | 2403.7 MB/s (2356–2619) | N/A | N/A | 3194.2 MB/s (2964–3223) | N/A | N/A | 7.20 / N/A ms |
| `trojan-tls` | 2798.6 MB/s (2699–2900) | 1031.3 MB/s (941–1050) | +171.4% | 3602.5 MB/s (3445–3750) | 1770.8 MB/s (1618–2067) | +103.4% | 2.83 / 5.85 ms |
| `hysteria2` | 736.0 MB/s (636–838) | 573.8 MB/s (558–582) | +28.3% | 746.2 MB/s (703–792) | 504.8 MB/s (495–534) | +47.8% | 3.00 / 2.79 ms |
| `snell-v6` | 2487.6 MB/s (2112–2555) | 738.4 MB/s (708–903) | +236.9% | 3242.6 MB/s (3097–3493) | 1659.4 MB/s (1583–1751) | +95.4% | 2.99 / 4.01 ms |
| `vmess` | 1760.1 MB/s (1485–2231) | 762.3 MB/s (745–916) | +130.9% | 2691.6 MB/s (2610–2734) | 1600.8 MB/s (1512–1716) | +68.1% | 2.22 / 3.77 ms |
| `anytls` | 1685.8 MB/s (1298–2117) | 1740.6 MB/s (1708–1775) | -3.1% | 2498.3 MB/s (2432–2776) | 2286.9 MB/s (2143–2349) | +9.2% | 2.65 / 3.33 ms |
| `tuic` | 626.7 MB/s (587–640) | 452.7 MB/s (438–477) | +38.4% | 683.1 MB/s (670–690) | 466.4 MB/s (445–488) | +46.5% | 2.92 / 3.10 ms |
| `naive` | 2053.8 MB/s (1885–2146) | N/A | N/A | 1831.1 MB/s (1677–1965) | N/A | N/A | 2.85 / N/A ms |
| `http` | 5535.9 MB/s (5368–5609) | 5548.2 MB/s (4867–5623) | -0.2% | 5663.8 MB/s (5562–6205) | 5922.6 MB/s (3057–6076) | -4.4% | 2.51 / 3.09 ms |
| `socks` | 5390.2 MB/s (5250–5532) | 4793.7 MB/s (4548–5413) | +12.4% | 6005.1 MB/s (5740–6269) | 5793.9 MB/s (5679–5863) | +3.6% | 2.38 / 3.04 ms |
| `shadowtls` | 2955.2 MB/s (2706–3208) | 606.6 MB/s (597–666) | +387.2% | 3561.6 MB/s (3479–3819) | 1038.7 MB/s (953–1068) | +242.9% | 2.74 / 19.62 ms |
| `shadowtls-ss2022` | 3088.0 MB/s (2853–3374) | 755.6 MB/s (729–817) | +308.7% | 3819.3 MB/s (3178–3921) | 1124.3 MB/s (1069–1174) | +239.7% | 2.70 / 20.54 ms |
| `shadowtls-snell-v6` | 2501.7 MB/s (2130–2587) | 586.5 MB/s (567–606) | +326.5% | 3393.8 MB/s (2818–3419) | 970.0 MB/s (945–1001) | +249.9% | 2.95 / 18.60 ms |
| `shadowtls-vless-plain` | 5305.3 MB/s (5066–5698) | 680.9 MB/s (620–694) | +679.1% | 3869.2 MB/s (3411–6057) | 1169.0 MB/s (1159–1258) | +231.0% | 2.59 / 19.15 ms |
| `shadowtls-vmess` | 1637.5 MB/s (1460–1996) | 586.4 MB/s (570–593) | +179.2% | 2769.4 MB/s (2659–2854) | 990.4 MB/s (910–1005) | +179.6% | 2.69 / 18.66 ms |
| `shadowtls-trojan` | 2899.5 MB/s (2576–2976) | 598.4 MB/s (573–621) | +384.5% | 3372.0 MB/s (2880–3622) | 991.2 MB/s (966–1032) | +240.2% | 4.91 / 17.63 ms |
| `trusttunnel-h2` | 1536.9 MB/s (1474–1569) | N/A | N/A | 2407.5 MB/s (2239–2466) | N/A | N/A | 2.56 / N/A ms |
| `trusttunnel-h3` | 674.5 MB/s (586–677) | N/A | N/A | 1090.0 MB/s (1082–1121) | N/A | N/A | 2.81 / N/A ms |
