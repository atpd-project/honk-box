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
| `ss-aes256` | **2754.2 MB/s (2652–3070)** | 804.2 MB/s (728–811) | +242.5% | **3150.3 MB/s (2717–3423)** | 1450.6 MB/s (1324–1495) | +117.2% | 2.92 / 3.39 ms |
| `ss-chacha20` | **1517.6 MB/s (1508–1583)** | 704.4 MB/s (669–709) | +115.4% | **1935.8 MB/s (1760–2213)** | 1222.9 MB/s (1055–1242) | +58.3% | 2.64 / 3.04 ms |
| `ss-2022` | **3140.6 MB/s (3118–3297)** | 1603.7 MB/s (1420–1720) | +95.8% | **3628.9 MB/s (3561–3936)** | 2228.5 MB/s (2114–2317) | +62.8% | 2.23 / 3.14 ms |
| `ss-2022-multi` | **3134.6 MB/s (3058–3414)** | 1502.1 MB/s (1420–1715) | +108.7% | **3877.4 MB/s (3830–4031)** | 2144.0 MB/s (2015–2290) | +80.8% | 2.80 / 3.18 ms |
| `vless-plain` | **5593.6 MB/s (4974–5762)** | 3541.5 MB/s (3427–3613) | +57.9% | **6412.6 MB/s (6301–6695)** | 4283.0 MB/s (3999–4853) | +49.7% | 2.53 / 3.06 ms |
| `vless-tls-vision` | **2581.2 MB/s (2428–2630)** | 961.3 MB/s (933–1019) | +168.5% | **3384.1 MB/s (3217–3466)** | 1486.0 MB/s (1380–1656) | +127.7% | 3.72 / 9.13 ms |
| `vless-reality-vision` | **1666.3 MB/s (1455–1711)** | 868.3 MB/s (852–911) | +91.9% | **2942.4 MB/s (2538–3011)** | 1341.7 MB/s (1250–1407) | +119.3% | 5.18 / 21.89 ms |
| `trojan-tls` | **2881.5 MB/s (2694–3073)** | 980.2 MB/s (918–1008) | +194.0% | **3605.6 MB/s (3507–3658)** | 1655.6 MB/s (1496–1737) | +117.8% | 5.51 / 9.99 ms |
| `hysteria2` | **788.1 MB/s (720–836)** | 563.0 MB/s (550–605) | +40.0% | **748.0 MB/s (724–769)** | 539.1 MB/s (497–552) | +38.7% | 2.40 / 2.73 ms |
| `snell-v6` | **2318.8 MB/s (2161–2476)** | 604.6 MB/s (575–645) | +283.5% | **3290.0 MB/s (2837–3346)** | 1161.2 MB/s (1144–1217) | +183.3% | 2.17 / 3.96 ms |
| `vmess` | **1679.3 MB/s (1553–2089)** | 761.1 MB/s (714–788) | +120.7% | **2686.2 MB/s (2525–2795)** | 1469.8 MB/s (1411–1506) | +82.8% | 2.84 / 4.16 ms |
| `anytls` | **1739.8 MB/s (600–2177)** | 1074.1 MB/s (1025–1080) | +62.0% | **2678.5 MB/s (2542–2844)** | 1935.0 MB/s (1627–1980) | +38.4% | 2.60 / 4.32 ms |
| `tuic` | **657.4 MB/s (592–707)** | 593.2 MB/s (554–622) | +10.8% | **689.5 MB/s (648–696)** | 546.8 MB/s (520–573) | +26.1% | 2.49 / 2.40 ms |
| `naive` | **1985.3 MB/s (1618–2097)** | 625.5 MB/s (597–650) | +217.4% | **1934.5 MB/s (1870–2006)** | 782.3 MB/s (760–912) | +147.3% | 2.66 / 4.63 ms |
| `http` | **5576.7 MB/s (5043–5986)** | 5662.4 MB/s (5208–5783) | -1.5% | **6369.3 MB/s (6237–6466)** | 5685.5 MB/s (5420–6002) | +12.0% | 2.22 / 2.89 ms |
| `socks` | **5169.2 MB/s (4955–5690)** | 4701.3 MB/s (4210–4875) | +10.0% | **6049.7 MB/s (5553–6271)** | 4921.2 MB/s (4588–5260) | +22.9% | 3.12 / 4.06 ms |
| `shadowtls` | **2969.8 MB/s (2777–3150)** | 431.8 MB/s (428–464) | +587.7% | **3666.8 MB/s (3388–3892)** | 753.5 MB/s (680–757) | +386.7% | 2.41 / 30.49 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2754.2 MB/s (2652–3070) | 1466.5 MB/s (1460–1476) | +87.8% | 3150.3 MB/s (2717–3423) | 2638.4 MB/s (2521–2715) | +19.4% |
| `ss-chacha20` | 1517.6 MB/s (1508–1583) | 869.8 MB/s (831–940) | +74.5% | 1935.8 MB/s (1760–2213) | 1821.9 MB/s (1717–1882) | +6.3% |
| `ss-2022` | 3140.6 MB/s (3118–3297) | 1612.5 MB/s (1581–1853) | +94.8% | 3628.9 MB/s (3561–3936) | 3208.2 MB/s (2901–3324) | +13.1% |
| `ss-2022-multi` | 3134.6 MB/s (3058–3414) | N/A | N/A | 3877.4 MB/s (3830–4031) | N/A | N/A |
| `vless-plain` | 5593.6 MB/s (4974–5762) | 3256.0 MB/s (2889–3564) | +71.8% | 6412.6 MB/s (6301–6695) | 4961.5 MB/s (4836–5067) | +29.2% |
| `vless-tls-vision` | 2581.2 MB/s (2428–2630) | 1820.4 MB/s (1732–2031) | +41.8% | 3384.1 MB/s (3217–3466) | 2938.5 MB/s (2663–3034) | +15.2% |
| `vless-reality-vision` | 1666.3 MB/s (1455–1711) | N/A | N/A | 2942.4 MB/s (2538–3011) | N/A | N/A |
| `trojan-tls` | 2881.5 MB/s (2694–3073) | 2048.3 MB/s (1767–2069) | +40.7% | 3605.6 MB/s (3507–3658) | 2974.1 MB/s (2847–3364) | +21.2% |
| `hysteria2` | 788.1 MB/s (720–836) | 612.1 MB/s (520–622) | +28.7% | 748.0 MB/s (724–769) | 689.9 MB/s (675–704) | +8.4% |
| `snell-v6` | 2318.8 MB/s (2161–2476) | 1319.5 MB/s (1308–1444) | +75.7% | 3290.0 MB/s (2837–3346) | 2531.9 MB/s (2414–2752) | +29.9% |
| `vmess` | 1679.3 MB/s (1553–2089) | N/A | N/A | 2686.2 MB/s (2525–2795) | N/A | N/A |
| `anytls` | 1739.8 MB/s (600–2177) | N/A | N/A | 2678.5 MB/s (2542–2844) | N/A | N/A |
| `tuic` | 657.4 MB/s (592–707) | N/A | N/A | 689.5 MB/s (648–696) | N/A | N/A |
| `naive` | 1985.3 MB/s (1618–2097) | N/A | N/A | 1934.5 MB/s (1870–2006) | N/A | N/A |
| `http` | 5576.7 MB/s (5043–5986) | N/A | N/A | 6369.3 MB/s (6237–6466) | N/A | N/A |
| `socks` | 5169.2 MB/s (4955–5690) | N/A | N/A | 6049.7 MB/s (5553–6271) | N/A | N/A |
| `shadowtls` | 2969.8 MB/s (2777–3150) | N/A | N/A | 3666.8 MB/s (3388–3892) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2754.2 MB/s (2652–3070) | 1781.2 MB/s (1699–1804) | +54.6% | 3150.3 MB/s (2717–3423) | 2961.9 MB/s (2744–3076) | +6.4% | 2.92 / 2.84 ms |
| `ss-chacha20` | 1517.6 MB/s (1508–1583) | 1160.4 MB/s (1105–1236) | +30.8% | 1935.8 MB/s (1760–2213) | 1768.6 MB/s (1683–1823) | +9.5% | 2.64 / 2.79 ms |
| `ss-2022` | 3140.6 MB/s (3118–3297) | 2505.2 MB/s (2332–2664) | +25.4% | 3628.9 MB/s (3561–3936) | 3273.5 MB/s (3160–3285) | +10.9% | 2.23 / 3.23 ms |
| `ss-2022-multi` | 3134.6 MB/s (3058–3414) | 2468.3 MB/s (2327–2519) | +27.0% | 3877.4 MB/s (3830–4031) | 3202.0 MB/s (2964–3445) | +21.1% | 2.80 / 3.79 ms |
| `vless-plain` | 5593.6 MB/s (4974–5762) | 2485.5 MB/s (2417–2513) | +125.1% | 6412.6 MB/s (6301–6695) | 3897.8 MB/s (3810–4074) | +64.5% | 2.53 / 2.34 ms |
| `vless-tls-vision` | 2581.2 MB/s (2428–2630) | 1656.9 MB/s (1618–1880) | +55.8% | 3384.1 MB/s (3217–3466) | 2528.7 MB/s (2403–2704) | +33.8% | 3.72 / 5.74 ms |
| `vless-reality-vision` | 1666.3 MB/s (1455–1711) | N/A | N/A | 2942.4 MB/s (2538–3011) | N/A | N/A | 5.18 / N/A ms |
| `trojan-tls` | 2881.5 MB/s (2694–3073) | 2051.8 MB/s (1951–2109) | +40.4% | 3605.6 MB/s (3507–3658) | 2772.3 MB/s (2568–2849) | +30.1% | 5.51 / 3.08 ms |
| `hysteria2` | 788.1 MB/s (720–836) | 761.3 MB/s (670–831) | +3.5% | 748.0 MB/s (724–769) | 742.0 MB/s (720–752) | +0.8% | 2.40 / 2.31 ms |
| `snell-v6` | 2318.8 MB/s (2161–2476) | 1890.3 MB/s (1751–1950) | +22.7% | 3290.0 MB/s (2837–3346) | 2719.6 MB/s (2662–2793) | +21.0% | 2.17 / 3.79 ms |
| `vmess` | 1679.3 MB/s (1553–2089) | N/A | N/A | 2686.2 MB/s (2525–2795) | N/A | N/A | 2.84 / N/A ms |
| `anytls` | 1739.8 MB/s (600–2177) | N/A | N/A | 2678.5 MB/s (2542–2844) | N/A | N/A | 2.60 / N/A ms |
| `tuic` | 657.4 MB/s (592–707) | N/A | N/A | 689.5 MB/s (648–696) | N/A | N/A | 2.49 / N/A ms |
| `naive` | 1985.3 MB/s (1618–2097) | N/A | N/A | 1934.5 MB/s (1870–2006) | N/A | N/A | 2.66 / N/A ms |
| `http` | 5576.7 MB/s (5043–5986) | N/A | N/A | 6369.3 MB/s (6237–6466) | N/A | N/A | 2.22 / N/A ms |
| `socks` | 5169.2 MB/s (4955–5690) | N/A | N/A | 6049.7 MB/s (5553–6271) | N/A | N/A | 3.12 / N/A ms |
| `shadowtls` | 2969.8 MB/s (2777–3150) | N/A | N/A | 3666.8 MB/s (3388–3892) | N/A | N/A | 2.41 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2754.2 MB/s (2652–3070) | 857.2 MB/s (813–1032) | +221.3% | 3150.3 MB/s (2717–3423) | 1817.1 MB/s (1767–1902) | +73.4% | 2.92 / 2.94 ms |
| `ss-chacha20` | 1517.6 MB/s (1508–1583) | 755.7 MB/s (438–799) | +100.8% | 1935.8 MB/s (1760–2213) | 1465.4 MB/s (1355–1517) | +32.1% | 2.64 / 2.88 ms |
| `ss-2022` | 3140.6 MB/s (3118–3297) | 1613.2 MB/s (1587–1654) | +94.7% | 3628.9 MB/s (3561–3936) | 2611.8 MB/s (2480–2834) | +38.9% | 2.23 / 2.34 ms |
| `ss-2022-multi` | 3134.6 MB/s (3058–3414) | 1595.0 MB/s (1391–1643) | +96.5% | 3877.4 MB/s (3830–4031) | 2561.6 MB/s (2274–2676) | +51.4% | 2.80 / 2.71 ms |
| `vless-plain` | 5593.6 MB/s (4974–5762) | 4944.8 MB/s (4526–5150) | +13.1% | 6412.6 MB/s (6301–6695) | 5790.9 MB/s (5384–5838) | +10.7% | 2.53 / 3.42 ms |
| `vless-tls-vision` | 2581.2 MB/s (2428–2630) | 895.0 MB/s (883–975) | +188.4% | 3384.1 MB/s (3217–3466) | 1690.6 MB/s (1667–1770) | +100.2% | 3.72 / 6.89 ms |
| `vless-reality-vision` | 1666.3 MB/s (1455–1711) | N/A | N/A | 2942.4 MB/s (2538–3011) | N/A | N/A | 5.18 / N/A ms |
| `trojan-tls` | 2881.5 MB/s (2694–3073) | 902.7 MB/s (890–1002) | +219.2% | 3605.6 MB/s (3507–3658) | 1759.7 MB/s (1585–1973) | +104.9% | 5.51 / 7.80 ms |
| `hysteria2` | 788.1 MB/s (720–836) | 541.5 MB/s (477–578) | +45.5% | 748.0 MB/s (724–769) | 483.1 MB/s (479–496) | +54.8% | 2.40 / 3.01 ms |
| `snell-v6` | 2318.8 MB/s (2161–2476) | 737.8 MB/s (698–910) | +214.3% | 3290.0 MB/s (2837–3346) | 1466.7 MB/s (1383–1696) | +124.3% | 2.17 / 4.53 ms |
| `vmess` | 1679.3 MB/s (1553–2089) | 797.3 MB/s (721–926) | +110.6% | 2686.2 MB/s (2525–2795) | 1619.2 MB/s (1392–1773) | +65.9% | 2.84 / 3.87 ms |
| `anytls` | 1739.8 MB/s (600–2177) | 1699.5 MB/s (1526–1771) | +2.4% | 2678.5 MB/s (2542–2844) | 2248.4 MB/s (2184–2329) | +19.1% | 2.60 / 4.43 ms |
| `tuic` | 657.4 MB/s (592–707) | 465.1 MB/s (455–472) | +41.3% | 689.5 MB/s (648–696) | 481.1 MB/s (469–495) | +43.3% | 2.49 / 2.61 ms |
| `naive` | 1985.3 MB/s (1618–2097) | N/A | N/A | 1934.5 MB/s (1870–2006) | N/A | N/A | 2.66 / N/A ms |
| `http` | 5576.7 MB/s (5043–5986) | 4785.5 MB/s (4536–5432) | +16.5% | 6369.3 MB/s (6237–6466) | 5909.0 MB/s (5621–6237) | +7.8% | 2.22 / 3.37 ms |
| `socks` | 5169.2 MB/s (4955–5690) | 5287.1 MB/s (4616–5491) | -2.2% | 6049.7 MB/s (5553–6271) | 2910.7 MB/s (2160–6179) | +107.8% | 3.12 / 3.10 ms |
| `shadowtls` | 2969.8 MB/s (2777–3150) | 610.0 MB/s (598–618) | +386.8% | 3666.8 MB/s (3388–3892) | 1000.4 MB/s (981–1043) | +266.5% | 2.41 / 24.96 ms |
