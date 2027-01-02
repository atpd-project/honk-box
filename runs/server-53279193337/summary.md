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
| `ss-aes256` | **2061.6 MB/s (1866–2228)** | 571.6 MB/s (519–609) | +260.7% | **2476.7 MB/s (2310–2602)** | 1058.5 MB/s (943–1129) | +134.0% | 3.57 / 4.70 ms |
| `ss-chacha20` | **1208.2 MB/s (1000–1285)** | 528.9 MB/s (488–628) | +128.5% | **1411.2 MB/s (1279–1652)** | 883.5 MB/s (844–973) | +59.7% | 3.61 / 4.58 ms |
| `ss-2022` | **1914.9 MB/s (1913–2188)** | 1110.4 MB/s (1095–1209) | +72.5% | **2788.9 MB/s (2645–2907)** | 1740.6 MB/s (1698–1820) | +60.2% | 4.19 / 4.40 ms |
| `ss-2022-multi` | **2203.2 MB/s (2141–2356)** | 1253.4 MB/s (1061–1288) | +75.8% | **2794.5 MB/s (2756–2927)** | 1712.2 MB/s (1554–1738) | +63.2% | 3.78 / 4.97 ms |
| `vless-plain` | **4191.3 MB/s (4050–4447)** | 2713.9 MB/s (2550–2809) | +54.4% | **4952.1 MB/s (4804–5177)** | 3246.2 MB/s (2937–3363) | +52.5% | 3.08 / 5.10 ms |
| `vless-tls-vision` | **2056.9 MB/s (1847–2103)** | 736.0 MB/s (656–749) | +179.5% | **2644.9 MB/s (2574–2724)** | 1125.1 MB/s (1114–1177) | +135.1% | 7.23 / 6.60 ms |
| `vless-reality-vision` | **1729.4 MB/s (1688–1851)** | 681.2 MB/s (667–733) | +153.9% | **2313.6 MB/s (2255–2362)** | 1069.1 MB/s (1036–1121) | +116.4% | 10.61 / 23.83 ms |
| `trojan-tls` | **2004.9 MB/s (1897–2083)** | 755.6 MB/s (705–805) | +165.3% | **2530.2 MB/s (2479–2712)** | 1201.8 MB/s (1105–1311) | +110.5% | 10.18 / 11.77 ms |
| `hysteria2` | **483.0 MB/s (442–521)** | 399.8 MB/s (378–409) | +20.8% | **498.7 MB/s (492–522)** | 382.4 MB/s (369–396) | +30.4% | 3.66 / 4.03 ms |
| `snell-v6` | **1644.9 MB/s (1533–1722)** | 485.6 MB/s (471–533) | +238.7% | **2385.8 MB/s (2230–2404)** | 928.1 MB/s (891–948) | +157.1% | 5.07 / 5.21 ms |
| `vmess` | **1333.1 MB/s (1064–1352)** | 583.1 MB/s (572–636) | +128.6% | **1850.3 MB/s (1804–1945)** | 1100.5 MB/s (1023–1117) | +68.1% | 4.25 / 4.63 ms |
| `anytls` | **1439.2 MB/s (1012–2159)** | 802.3 MB/s (766–827) | +79.4% | **2164.4 MB/s (1995–2288)** | 1201.6 MB/s (1182–1428) | +80.1% | 3.14 / 11.89 ms |
| `tuic` | **437.7 MB/s (401–440)** | 414.1 MB/s (395–419) | +5.7% | **474.2 MB/s (456–484)** | 380.5 MB/s (373–394) | +24.6% | 2.87 / 4.27 ms |
| `naive` | **1178.5 MB/s (1110–1272)** | 470.9 MB/s (452–474) | +150.3% | **1356.6 MB/s (1314–1419)** | 590.2 MB/s (571–598) | +129.8% | 3.23 / 6.64 ms |
| `http` | **4385.9 MB/s (4291–4525)** | 4294.7 MB/s (4266–4384) | +2.1% | **4997.0 MB/s (4779–5214)** | 4134.9 MB/s (4070–4417) | +20.8% | 3.93 / 4.88 ms |
| `socks` | **4260.0 MB/s (4075–4501)** | 4093.1 MB/s (3929–4320) | +4.1% | **4921.9 MB/s (4866–5208)** | 4221.6 MB/s (4023–4306) | +16.6% | 4.12 / 4.47 ms |
| `shadowtls` | **651.8 MB/s (648–702)** | 336.7 MB/s (317–340) | +93.6% | **1061.3 MB/s (981–1078)** | 576.0 MB/s (553–615) | +84.3% | 24.57 / 24.82 ms |
| `shadowtls-ss2022` | **678.1 MB/s (659–734)** | 480.0 MB/s (461–499) | +41.3% | **1029.6 MB/s (993–1054)** | 804.5 MB/s (751–819) | +28.0% | 19.83 / 25.09 ms |
| `shadowtls-snell-v6` | **639.8 MB/s (630–684)** | 378.4 MB/s (357–399) | +69.1% | **1037.9 MB/s (992–1057)** | 665.1 MB/s (637–701) | +56.0% | 21.22 / 22.43 ms |
| `shadowtls-vless-plain` | **618.4 MB/s (605–627)** | 558.7 MB/s (541–569) | +10.7% | **1007.2 MB/s (938–1054)** | 1004.0 MB/s (959–1030) | +0.3% | 19.84 / 24.65 ms |
| `shadowtls-vmess` | **678.8 MB/s (644–705)** | 352.3 MB/s (345–386) | +92.7% | **974.8 MB/s (910–991)** | 624.5 MB/s (595–648) | +56.1% | 23.07 / 27.40 ms |
| `shadowtls-trojan` | **638.2 MB/s (630–644)** | 425.5 MB/s (398–437) | +50.0% | **1045.0 MB/s (1009–1096)** | 697.8 MB/s (669–704) | +49.7% | 22.76 / 29.92 ms |
| `trusttunnel-h2` | **1047.0 MB/s (1019–1077)** | - | - | **1688.4 MB/s (1673–1699)** | - | - | 3.48 / - ms |
| `trusttunnel-h3` | **510.5 MB/s (423–552)** | - | - | **507.4 MB/s (500–517)** | - | - | 3.79 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2061.6 MB/s (1866–2228) | 787.8 MB/s (755–997) | +161.7% | 2476.7 MB/s (2310–2602) | 1805.6 MB/s (1778–1912) | +37.2% |
| `ss-chacha20` | 1208.2 MB/s (1000–1285) | 790.7 MB/s (689–811) | +52.8% | 1411.2 MB/s (1279–1652) | 1344.5 MB/s (1290–1431) | +5.0% |
| `ss-2022` | 1914.9 MB/s (1913–2188) | 1275.4 MB/s (1198–1391) | +50.1% | 2788.9 MB/s (2645–2907) | 2358.3 MB/s (2220–2446) | +18.3% |
| `ss-2022-multi` | 2203.2 MB/s (2141–2356) | N/A | N/A | 2794.5 MB/s (2756–2927) | N/A | N/A |
| `vless-plain` | 4191.3 MB/s (4050–4447) | 2655.4 MB/s (2549–3049) | +57.8% | 4952.1 MB/s (4804–5177) | 4055.4 MB/s (3910–4151) | +22.1% |
| `vless-tls-vision` | 2056.9 MB/s (1847–2103) | 1334.2 MB/s (1290–1463) | +54.2% | 2644.9 MB/s (2574–2724) | 2230.2 MB/s (2114–2401) | +18.6% |
| `vless-reality-vision` | 1729.4 MB/s (1688–1851) | 1168.7 MB/s (1118–1305) | +48.0% | 2313.6 MB/s (2255–2362) | 1877.6 MB/s (1767–2033) | +23.2% |
| `trojan-tls` | 2004.9 MB/s (1897–2083) | 1242.4 MB/s (1173–1424) | +61.4% | 2530.2 MB/s (2479–2712) | 2370.0 MB/s (2287–2393) | +6.8% |
| `hysteria2` | 483.0 MB/s (442–521) | 436.1 MB/s (401–440) | +10.7% | 498.7 MB/s (492–522) | 485.8 MB/s (481–494) | +2.7% |
| `snell-v6` | 1644.9 MB/s (1533–1722) | 967.5 MB/s (907–1042) | +70.0% | 2385.8 MB/s (2230–2404) | 1920.5 MB/s (1866–2054) | +24.2% |
| `vmess` | 1333.1 MB/s (1064–1352) | N/A | N/A | 1850.3 MB/s (1804–1945) | N/A | N/A |
| `anytls` | 1439.2 MB/s (1012–2159) | N/A | N/A | 2164.4 MB/s (1995–2288) | N/A | N/A |
| `tuic` | 437.7 MB/s (401–440) | N/A | N/A | 474.2 MB/s (456–484) | N/A | N/A |
| `naive` | 1178.5 MB/s (1110–1272) | N/A | N/A | 1356.6 MB/s (1314–1419) | N/A | N/A |
| `http` | 4385.9 MB/s (4291–4525) | N/A | N/A | 4997.0 MB/s (4779–5214) | N/A | N/A |
| `socks` | 4260.0 MB/s (4075–4501) | N/A | N/A | 4921.9 MB/s (4866–5208) | N/A | N/A |
| `shadowtls` | 651.8 MB/s (648–702) | N/A | N/A | 1061.3 MB/s (981–1078) | N/A | N/A |
| `shadowtls-ss2022` | 678.1 MB/s (659–734) | N/A | N/A | 1029.6 MB/s (993–1054) | N/A | N/A |
| `shadowtls-snell-v6` | 639.8 MB/s (630–684) | N/A | N/A | 1037.9 MB/s (992–1057) | N/A | N/A |
| `shadowtls-vless-plain` | 618.4 MB/s (605–627) | N/A | N/A | 1007.2 MB/s (938–1054) | N/A | N/A |
| `shadowtls-vmess` | 678.8 MB/s (644–705) | N/A | N/A | 974.8 MB/s (910–991) | N/A | N/A |
| `shadowtls-trojan` | 638.2 MB/s (630–644) | N/A | N/A | 1045.0 MB/s (1009–1096) | N/A | N/A |
| `trusttunnel-h2` | 1047.0 MB/s (1019–1077) | N/A | N/A | 1688.4 MB/s (1673–1699) | N/A | N/A |
| `trusttunnel-h3` | 510.5 MB/s (423–552) | N/A | N/A | 507.4 MB/s (500–517) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1047.0 MB/s (1019–1077) | 469.2 MB/s (432–521) | +123.2% | 1688.4 MB/s (1673–1699) | 612.8 MB/s (584–618) | +175.5% | 3.48 / 3.67 ms | 0.656 / 3.156 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2061.6 MB/s (1866–2228) | 1255.1 MB/s (1178–1352) | +64.3% | 2476.7 MB/s (2310–2602) | 2099.5 MB/s (2058–2231) | +18.0% | 3.57 / 3.30 ms |
| `ss-chacha20` | 1208.2 MB/s (1000–1285) | 967.0 MB/s (802–992) | +24.9% | 1411.2 MB/s (1279–1652) | 1332.7 MB/s (1318–1410) | +5.9% | 3.61 / 3.60 ms |
| `ss-2022` | 1914.9 MB/s (1913–2188) | 1653.8 MB/s (1434–1955) | +15.8% | 2788.9 MB/s (2645–2907) | 2539.8 MB/s (2498–2720) | +9.8% | 4.19 / 3.54 ms |
| `ss-2022-multi` | 2203.2 MB/s (2141–2356) | 1822.8 MB/s (1529–1956) | +20.9% | 2794.5 MB/s (2756–2927) | 2508.7 MB/s (2380–2570) | +11.4% | 3.78 / 2.61 ms |
| `vless-plain` | 4191.3 MB/s (4050–4447) | 1831.3 MB/s (1739–2150) | +128.9% | 4952.1 MB/s (4804–5177) | 3504.9 MB/s (3358–3640) | +41.3% | 3.08 / 3.99 ms |
| `vless-tls-vision` | 2056.9 MB/s (1847–2103) | 1199.0 MB/s (1122–1270) | +71.5% | 2644.9 MB/s (2574–2724) | 1985.9 MB/s (1936–2102) | +33.2% | 7.23 / 8.12 ms |
| `vless-reality-vision` | 1729.4 MB/s (1688–1851) | N/A | N/A | 2313.6 MB/s (2255–2362) | N/A | N/A | 10.61 / N/A ms |
| `trojan-tls` | 2004.9 MB/s (1897–2083) | 1586.3 MB/s (1535–1615) | +26.4% | 2530.2 MB/s (2479–2712) | 2322.2 MB/s (2223–2420) | +9.0% | 10.18 / 5.20 ms |
| `hysteria2` | 483.0 MB/s (442–521) | 513.8 MB/s (442–540) | -6.0% | 498.7 MB/s (492–522) | 485.4 MB/s (483–497) | +2.7% | 3.66 / 3.73 ms |
| `snell-v6` | 1644.9 MB/s (1533–1722) | 1214.1 MB/s (1153–1380) | +35.5% | 2385.8 MB/s (2230–2404) | 1990.3 MB/s (1864–2033) | +19.9% | 5.07 / 4.16 ms |
| `vmess` | 1333.1 MB/s (1064–1352) | N/A | N/A | 1850.3 MB/s (1804–1945) | N/A | N/A | 4.25 / N/A ms |
| `anytls` | 1439.2 MB/s (1012–2159) | N/A | N/A | 2164.4 MB/s (1995–2288) | N/A | N/A | 3.14 / N/A ms |
| `tuic` | 437.7 MB/s (401–440) | N/A | N/A | 474.2 MB/s (456–484) | N/A | N/A | 2.87 / N/A ms |
| `naive` | 1178.5 MB/s (1110–1272) | N/A | N/A | 1356.6 MB/s (1314–1419) | N/A | N/A | 3.23 / N/A ms |
| `http` | 4385.9 MB/s (4291–4525) | N/A | N/A | 4997.0 MB/s (4779–5214) | N/A | N/A | 3.93 / N/A ms |
| `socks` | 4260.0 MB/s (4075–4501) | N/A | N/A | 4921.9 MB/s (4866–5208) | N/A | N/A | 4.12 / N/A ms |
| `shadowtls` | 651.8 MB/s (648–702) | N/A | N/A | 1061.3 MB/s (981–1078) | N/A | N/A | 24.57 / N/A ms |
| `shadowtls-ss2022` | 678.1 MB/s (659–734) | N/A | N/A | 1029.6 MB/s (993–1054) | N/A | N/A | 19.83 / N/A ms |
| `shadowtls-snell-v6` | 639.8 MB/s (630–684) | N/A | N/A | 1037.9 MB/s (992–1057) | N/A | N/A | 21.22 / N/A ms |
| `shadowtls-vless-plain` | 618.4 MB/s (605–627) | N/A | N/A | 1007.2 MB/s (938–1054) | N/A | N/A | 19.84 / N/A ms |
| `shadowtls-vmess` | 678.8 MB/s (644–705) | N/A | N/A | 974.8 MB/s (910–991) | N/A | N/A | 23.07 / N/A ms |
| `shadowtls-trojan` | 638.2 MB/s (630–644) | N/A | N/A | 1045.0 MB/s (1009–1096) | N/A | N/A | 22.76 / N/A ms |
| `trusttunnel-h2` | 1047.0 MB/s (1019–1077) | N/A | N/A | 1688.4 MB/s (1673–1699) | N/A | N/A | 3.48 / N/A ms |
| `trusttunnel-h3` | 510.5 MB/s (423–552) | N/A | N/A | 507.4 MB/s (500–517) | N/A | N/A | 3.79 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2061.6 MB/s (1866–2228) | 663.0 MB/s (606–763) | +210.9% | 2476.7 MB/s (2310–2602) | 1432.1 MB/s (1310–1447) | +72.9% | 3.57 / 4.79 ms |
| `ss-chacha20` | 1208.2 MB/s (1000–1285) | 606.0 MB/s (599–649) | +99.4% | 1411.2 MB/s (1279–1652) | 1148.3 MB/s (1082–1161) | +22.9% | 3.61 / 3.96 ms |
| `ss-2022` | 1914.9 MB/s (1913–2188) | 1278.0 MB/s (1194–1327) | +49.8% | 2788.9 MB/s (2645–2907) | 2015.0 MB/s (1991–2077) | +38.4% | 4.19 / 4.93 ms |
| `ss-2022-multi` | 2203.2 MB/s (2141–2356) | 1225.0 MB/s (1073–1304) | +79.9% | 2794.5 MB/s (2756–2927) | 2093.4 MB/s (1749–2141) | +33.5% | 3.78 / 3.79 ms |
| `vless-plain` | 4191.3 MB/s (4050–4447) | 4131.8 MB/s (3930–4200) | +1.4% | 4952.1 MB/s (4804–5177) | 4778.7 MB/s (4766–5005) | +3.6% | 3.08 / 3.67 ms |
| `vless-tls-vision` | 2056.9 MB/s (1847–2103) | 748.5 MB/s (712–783) | +174.8% | 2644.9 MB/s (2574–2724) | 1460.4 MB/s (1334–1501) | +81.1% | 7.23 / 8.22 ms |
| `vless-reality-vision` | 1729.4 MB/s (1688–1851) | 720.1 MB/s (693–768) | +140.2% | 2313.6 MB/s (2255–2362) | 1494.4 MB/s (1412–1587) | +54.8% | 10.61 / 16.73 ms |
| `trojan-tls` | 2004.9 MB/s (1897–2083) | 764.2 MB/s (718–785) | +162.4% | 2530.2 MB/s (2479–2712) | 1431.7 MB/s (1308–1464) | +76.7% | 10.18 / 11.04 ms |
| `hysteria2` | 483.0 MB/s (442–521) | 393.4 MB/s (390–408) | +22.8% | 498.7 MB/s (492–522) | 355.3 MB/s (351–367) | +40.4% | 3.66 / 3.48 ms |
| `snell-v6` | 1644.9 MB/s (1533–1722) | 637.4 MB/s (615–708) | +158.1% | 2385.8 MB/s (2230–2404) | 1268.6 MB/s (1203–1283) | +88.1% | 5.07 / 4.68 ms |
| `vmess` | 1333.1 MB/s (1064–1352) | 683.2 MB/s (548–722) | +95.1% | 1850.3 MB/s (1804–1945) | 1287.9 MB/s (1117–1338) | +43.7% | 4.25 / 4.74 ms |
| `anytls` | 1439.2 MB/s (1012–2159) | 1245.0 MB/s (1175–1270) | +15.6% | 2164.4 MB/s (1995–2288) | 1691.3 MB/s (1606–1841) | +28.0% | 3.14 / 6.82 ms |
| `tuic` | 437.7 MB/s (401–440) | 314.2 MB/s (302–316) | +39.3% | 474.2 MB/s (456–484) | 344.8 MB/s (337–349) | +37.5% | 2.87 / 4.28 ms |
| `naive` | 1178.5 MB/s (1110–1272) | 732.6 MB/s (649–775) | +60.9% | 1356.6 MB/s (1314–1419) | 680.1 MB/s (594–801) | +99.5% | 3.23 / 5.60 ms |
| `http` | 4385.9 MB/s (4291–4525) | 4138.4 MB/s (3899–4257) | +6.0% | 4997.0 MB/s (4779–5214) | 4741.2 MB/s (4527–4978) | +5.4% | 3.93 / 4.71 ms |
| `socks` | 4260.0 MB/s (4075–4501) | 4184.7 MB/s (4050–4351) | +1.8% | 4921.9 MB/s (4866–5208) | 2595.1 MB/s (2352–4797) | +89.7% | 4.12 / 4.21 ms |
| `shadowtls` | 651.8 MB/s (648–702) | 478.4 MB/s (472–487) | +36.3% | 1061.3 MB/s (981–1078) | 796.1 MB/s (756–812) | +33.3% | 24.57 / 25.61 ms |
| `shadowtls-ss2022` | 678.1 MB/s (659–734) | 612.9 MB/s (591–621) | +10.6% | 1029.6 MB/s (993–1054) | 931.5 MB/s (900–936) | +10.5% | 19.83 / 19.91 ms |
| `shadowtls-snell-v6` | 639.8 MB/s (630–684) | 459.0 MB/s (445–461) | +39.4% | 1037.9 MB/s (992–1057) | 755.5 MB/s (729–775) | +37.4% | 21.22 / 26.64 ms |
| `shadowtls-vless-plain` | 618.4 MB/s (605–627) | 551.2 MB/s (535–555) | +12.2% | 1007.2 MB/s (938–1054) | 864.1 MB/s (856–886) | +16.6% | 19.84 / 22.72 ms |
| `shadowtls-vmess` | 678.8 MB/s (644–705) | 459.0 MB/s (454–476) | +47.9% | 974.8 MB/s (910–991) | 761.7 MB/s (748–776) | +28.0% | 23.07 / 22.90 ms |
| `shadowtls-trojan` | 638.2 MB/s (630–644) | 460.8 MB/s (458–478) | +38.5% | 1045.0 MB/s (1009–1096) | 770.8 MB/s (753–773) | +35.6% | 22.76 / 31.69 ms |
| `trusttunnel-h2` | 1047.0 MB/s (1019–1077) | N/A | N/A | 1688.4 MB/s (1673–1699) | N/A | N/A | 3.48 / N/A ms |
| `trusttunnel-h3` | 510.5 MB/s (423–552) | N/A | N/A | 507.4 MB/s (500–517) | N/A | N/A | 3.79 / N/A ms |
