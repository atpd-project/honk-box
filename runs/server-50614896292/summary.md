## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2109.4 MB/s (1728–2206)** | 568.0 MB/s (540–618) | +271.4% | **2513.5 MB/s (2334–2793)** | 1079.4 MB/s (957–1153) | +132.9% | 3.56 / 5.24 ms |
| `ss-chacha20` | **1202.8 MB/s (968–1318)** | 550.7 MB/s (522–578) | +118.4% | **1550.8 MB/s (1317–1621)** | 949.1 MB/s (863–957) | +63.4% | 3.48 / 5.39 ms |
| `ss-2022` | **2092.6 MB/s (1845–2173)** | 1164.7 MB/s (1063–1331) | +79.7% | **2576.9 MB/s (2351–2809)** | 1722.8 MB/s (1666–1770) | +49.6% | 3.05 / 6.37 ms |
| `ss-2022-multi` | **1837.4 MB/s (1814–2264)** | 1306.2 MB/s (1218–1358) | +40.7% | **2690.5 MB/s (2396–2964)** | 1720.1 MB/s (1685–1797) | +56.4% | 3.35 / 3.84 ms |
| `vless-plain` | **4261.6 MB/s (4191–4559)** | 2792.2 MB/s (2726–2802) | +52.6% | **5022.6 MB/s (4881–5355)** | 3571.3 MB/s (3355–3831) | +40.6% | 3.35 / 3.50 ms |
| `vless-tls-vision` | **1790.5 MB/s (1689–1878)** | 725.2 MB/s (701–757) | +146.9% | **2470.8 MB/s (2430–2594)** | 1144.6 MB/s (1068–1245) | +115.9% | 8.49 / 15.66 ms |
| `vless-reality-vision` | **1258.5 MB/s (959–1280)** | 692.2 MB/s (672–766) | +81.8% | **2328.6 MB/s (2242–2413)** | 1084.8 MB/s (975–1180) | +114.6% | 11.93 / 30.72 ms |
| `trojan-tls` | **2045.5 MB/s (1978–2117)** | 770.8 MB/s (738–864) | +165.4% | **2673.3 MB/s (2535–2719)** | 1212.7 MB/s (1183–1266) | +120.4% | 5.06 / 10.60 ms |
| `hysteria2` | **540.7 MB/s (488–588)** | 401.5 MB/s (385–433) | +34.7% | **535.6 MB/s (525–553)** | 372.3 MB/s (366–382) | +43.8% | 3.14 / 3.96 ms |
| `snell-v6` | **1544.1 MB/s (1523–1561)** | 487.9 MB/s (453–519) | +216.5% | **2352.2 MB/s (2307–2439)** | 985.1 MB/s (900–1023) | +138.8% | 3.47 / 4.95 ms |
| `vmess` | **1142.4 MB/s (1120–1216)** | 628.0 MB/s (616–660) | +81.9% | **2079.6 MB/s (2036–2131)** | 1124.1 MB/s (1091–1174) | +85.0% | 3.11 / 4.68 ms |
| `anytls` | **1503.6 MB/s (1085–1551)** | 838.5 MB/s (776–1023) | +79.3% | **2128.2 MB/s (1825–2261)** | 1297.4 MB/s (1199–1439) | +64.0% | 2.99 / 9.24 ms |
| `tuic` | **436.1 MB/s (406–441)** | 413.5 MB/s (390–417) | +5.5% | **477.1 MB/s (472–483)** | 395.7 MB/s (384–410) | +20.6% | 2.86 / 3.54 ms |
| `naive` | **1255.3 MB/s (1071–1329)** | 457.3 MB/s (426–462) | +174.5% | **1438.6 MB/s (1382–1496)** | 576.0 MB/s (571–585) | +149.7% | 3.32 / 5.11 ms |
| `http` | **4189.9 MB/s (4088–4337)** | 4236.9 MB/s (3724–4319) | -1.1% | **4767.1 MB/s (4624–4984)** | 4841.7 MB/s (4711–4985) | -1.5% | 3.09 / 4.58 ms |
| `socks` | **4487.2 MB/s (4158–4584)** | 4140.9 MB/s (3955–4388) | +8.4% | **4839.1 MB/s (4472–5418)** | 4762.7 MB/s (4613–4861) | +1.6% | 3.85 / 3.62 ms |
| `shadowtls` | **1943.7 MB/s (1758–2201)** | 337.6 MB/s (320–344) | +475.7% | **2733.2 MB/s (2642–2745)** | 558.7 MB/s (537–577) | +389.2% | 3.29 / 37.99 ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2109.4 MB/s (1728–2206) | 915.7 MB/s (763–1031) | +130.4% | 2513.5 MB/s (2334–2793) | 1906.6 MB/s (1840–1990) | +31.8% |
| `ss-chacha20` | 1202.8 MB/s (968–1318) | 672.8 MB/s (600–793) | +78.8% | 1550.8 MB/s (1317–1621) | 1312.2 MB/s (1292–1350) | +18.2% |
| `ss-2022` | 2092.6 MB/s (1845–2173) | 1330.0 MB/s (1214–1400) | +57.3% | 2576.9 MB/s (2351–2809) | 2413.4 MB/s (2303–2476) | +6.8% |
| `ss-2022-multi` | 1837.4 MB/s (1814–2264) | N/A | N/A | 2690.5 MB/s (2396–2964) | N/A | N/A |
| `vless-plain` | 4261.6 MB/s (4191–4559) | 2919.1 MB/s (2783–3153) | +46.0% | 5022.6 MB/s (4881–5355) | 4146.1 MB/s (3828–4498) | +21.1% |
| `vless-tls-vision` | 1790.5 MB/s (1689–1878) | 1257.5 MB/s (1234–1661) | +42.4% | 2470.8 MB/s (2430–2594) | 2157.7 MB/s (2055–2294) | +14.5% |
| `vless-reality-vision` | 1258.5 MB/s (959–1280) | N/A | N/A | 2328.6 MB/s (2242–2413) | N/A | N/A |
| `trojan-tls` | 2045.5 MB/s (1978–2117) | 1318.5 MB/s (1240–1478) | +55.1% | 2673.3 MB/s (2535–2719) | 2287.9 MB/s (2247–2379) | +16.8% |
| `hysteria2` | 540.7 MB/s (488–588) | 424.8 MB/s (400–438) | +27.3% | 535.6 MB/s (525–553) | 491.4 MB/s (480–502) | +9.0% |
| `snell-v6` | 1544.1 MB/s (1523–1561) | 991.8 MB/s (946–1171) | +55.7% | 2352.2 MB/s (2307–2439) | 1951.6 MB/s (1855–2065) | +20.5% |
| `vmess` | 1142.4 MB/s (1120–1216) | N/A | N/A | 2079.6 MB/s (2036–2131) | N/A | N/A |
| `anytls` | 1503.6 MB/s (1085–1551) | N/A | N/A | 2128.2 MB/s (1825–2261) | N/A | N/A |
| `tuic` | 436.1 MB/s (406–441) | N/A | N/A | 477.1 MB/s (472–483) | N/A | N/A |
| `naive` | 1255.3 MB/s (1071–1329) | N/A | N/A | 1438.6 MB/s (1382–1496) | N/A | N/A |
| `http` | 4189.9 MB/s (4088–4337) | N/A | N/A | 4767.1 MB/s (4624–4984) | N/A | N/A |
| `socks` | 4487.2 MB/s (4158–4584) | N/A | N/A | 4839.1 MB/s (4472–5418) | N/A | N/A |
| `shadowtls` | 1943.7 MB/s (1758–2201) | N/A | N/A | 2733.2 MB/s (2642–2745) | N/A | N/A |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2109.4 MB/s (1728–2206) | 1377.1 MB/s (1270–1432) | +53.2% | 2513.5 MB/s (2334–2793) | 2230.5 MB/s (2184–2310) | +12.7% | 3.56 / 3.67 ms |
| `ss-chacha20` | 1202.8 MB/s (968–1318) | 814.3 MB/s (798–992) | +47.7% | 1550.8 MB/s (1317–1621) | 1440.2 MB/s (1326–1481) | +7.7% | 3.48 / 3.57 ms |
| `ss-2022` | 2092.6 MB/s (1845–2173) | 1922.7 MB/s (1508–1960) | +8.8% | 2576.9 MB/s (2351–2809) | 2654.5 MB/s (2465–2696) | -2.9% | 3.05 / 3.29 ms |
| `ss-2022-multi` | 1837.4 MB/s (1814–2264) | 1636.8 MB/s (1563–1929) | +12.3% | 2690.5 MB/s (2396–2964) | 2596.4 MB/s (2553–2678) | +3.6% | 3.35 / 3.36 ms |
| `vless-plain` | 4261.6 MB/s (4191–4559) | 2042.1 MB/s (1953–2206) | +108.7% | 5022.6 MB/s (4881–5355) | 3415.3 MB/s (3234–3522) | +47.1% | 3.35 / 3.34 ms |
| `vless-tls-vision` | 1790.5 MB/s (1689–1878) | 1246.4 MB/s (1148–1279) | +43.6% | 2470.8 MB/s (2430–2594) | 2043.8 MB/s (1982–2133) | +20.9% | 8.49 / 6.52 ms |
| `vless-reality-vision` | 1258.5 MB/s (959–1280) | N/A | N/A | 2328.6 MB/s (2242–2413) | N/A | N/A | 11.93 / N/A ms |
| `trojan-tls` | 2045.5 MB/s (1978–2117) | 1640.2 MB/s (1533–1690) | +24.7% | 2673.3 MB/s (2535–2719) | 2320.2 MB/s (2267–2363) | +15.2% | 5.06 / 7.17 ms |
| `hysteria2` | 540.7 MB/s (488–588) | 512.7 MB/s (503–534) | +5.5% | 535.6 MB/s (525–553) | 522.2 MB/s (512–543) | +2.6% | 3.14 / 3.53 ms |
| `snell-v6` | 1544.1 MB/s (1523–1561) | 1365.7 MB/s (1288–1385) | +13.1% | 2352.2 MB/s (2307–2439) | 1978.3 MB/s (1915–2053) | +18.9% | 3.47 / 4.48 ms |
| `vmess` | 1142.4 MB/s (1120–1216) | N/A | N/A | 2079.6 MB/s (2036–2131) | N/A | N/A | 3.11 / N/A ms |
| `anytls` | 1503.6 MB/s (1085–1551) | N/A | N/A | 2128.2 MB/s (1825–2261) | N/A | N/A | 2.99 / N/A ms |
| `tuic` | 436.1 MB/s (406–441) | N/A | N/A | 477.1 MB/s (472–483) | N/A | N/A | 2.86 / N/A ms |
| `naive` | 1255.3 MB/s (1071–1329) | N/A | N/A | 1438.6 MB/s (1382–1496) | N/A | N/A | 3.32 / N/A ms |
| `http` | 4189.9 MB/s (4088–4337) | N/A | N/A | 4767.1 MB/s (4624–4984) | N/A | N/A | 3.09 / N/A ms |
| `socks` | 4487.2 MB/s (4158–4584) | N/A | N/A | 4839.1 MB/s (4472–5418) | N/A | N/A | 3.85 / N/A ms |
| `shadowtls` | 1943.7 MB/s (1758–2201) | N/A | N/A | 2733.2 MB/s (2642–2745) | N/A | N/A | 3.29 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2109.4 MB/s (1728–2206) | 685.1 MB/s (645–693) | +207.9% | 2513.5 MB/s (2334–2793) | 1429.2 MB/s (1174–1500) | +75.9% | 3.56 / 4.04 ms |
| `ss-chacha20` | 1202.8 MB/s (968–1318) | 616.0 MB/s (575–662) | +95.3% | 1550.8 MB/s (1317–1621) | 1130.0 MB/s (1087–1148) | +37.2% | 3.48 / 4.06 ms |
| `ss-2022` | 2092.6 MB/s (1845–2173) | 1208.4 MB/s (1123–1312) | +73.2% | 2576.9 MB/s (2351–2809) | 2106.0 MB/s (1826–2219) | +22.4% | 3.05 / 3.43 ms |
| `ss-2022-multi` | 1837.4 MB/s (1814–2264) | 1252.2 MB/s (1242–1285) | +46.7% | 2690.5 MB/s (2396–2964) | 2043.6 MB/s (1837–2106) | +31.7% | 3.35 / 3.69 ms |
| `vless-plain` | 4261.6 MB/s (4191–4559) | 4188.6 MB/s (4061–4560) | +1.7% | 5022.6 MB/s (4881–5355) | 4957.1 MB/s (4815–5138) | +1.3% | 3.35 / 3.99 ms |
| `vless-tls-vision` | 1790.5 MB/s (1689–1878) | 726.9 MB/s (710–836) | +146.3% | 2470.8 MB/s (2430–2594) | 1511.3 MB/s (1422–1590) | +63.5% | 8.49 / 11.32 ms |
| `vless-reality-vision` | 1258.5 MB/s (959–1280) | N/A | N/A | 2328.6 MB/s (2242–2413) | N/A | N/A | 11.93 / N/A ms |
| `trojan-tls` | 2045.5 MB/s (1978–2117) | 757.8 MB/s (732–797) | +169.9% | 2673.3 MB/s (2535–2719) | 1567.3 MB/s (1377–1662) | +70.6% | 5.06 / 5.29 ms |
| `hysteria2` | 540.7 MB/s (488–588) | 411.4 MB/s (398–430) | +31.4% | 535.6 MB/s (525–553) | 382.2 MB/s (367–407) | +40.1% | 3.14 / 3.86 ms |
| `snell-v6` | 1544.1 MB/s (1523–1561) | 693.8 MB/s (643–710) | +122.5% | 2352.2 MB/s (2307–2439) | 1253.4 MB/s (1187–1320) | +87.7% | 3.47 / 4.50 ms |
| `vmess` | 1142.4 MB/s (1120–1216) | 637.7 MB/s (629–690) | +79.2% | 2079.6 MB/s (2036–2131) | 1291.8 MB/s (1263–1308) | +61.0% | 3.11 / 5.56 ms |
| `anytls` | 1503.6 MB/s (1085–1551) | 1235.7 MB/s (1012–1280) | +21.7% | 2128.2 MB/s (1825–2261) | 1746.9 MB/s (1612–1776) | +21.8% | 2.99 / 3.10 ms |
| `tuic` | 436.1 MB/s (406–441) | 325.2 MB/s (319–330) | +34.1% | 477.1 MB/s (472–483) | 342.7 MB/s (338–351) | +39.2% | 2.86 / 3.64 ms |
| `naive` | 1255.3 MB/s (1071–1329) | N/A | N/A | 1438.6 MB/s (1382–1496) | N/A | N/A | 3.32 / N/A ms |
| `http` | 4189.9 MB/s (4088–4337) | 4120.8 MB/s (3951–4332) | +1.7% | 4767.1 MB/s (4624–4984) | 4911.8 MB/s (4766–5074) | -2.9% | 3.09 / 3.42 ms |
| `socks` | 4487.2 MB/s (4158–4584) | 4342.9 MB/s (4197–4504) | +3.3% | 4839.1 MB/s (4472–5418) | 2531.0 MB/s (1509–2628) | +91.2% | 3.85 / 3.91 ms |
| `shadowtls` | 1943.7 MB/s (1758–2201) | 469.5 MB/s (453–491) | +314.0% | 2733.2 MB/s (2642–2745) | 775.5 MB/s (742–797) | +252.5% | 3.29 / 41.15 ms |
