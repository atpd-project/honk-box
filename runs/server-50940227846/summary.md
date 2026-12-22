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
| `ss-aes256` | **1951.3 MB/s (1800–1998)** | 571.5 MB/s (544–626) | +241.4% | **2477.8 MB/s (1999–2735)** | 1095.3 MB/s (1036–1143) | +126.2% | 3.35 / 3.22 ms |
| `ss-chacha20` | **1245.5 MB/s (1132–1270)** | 518.6 MB/s (506–565) | +140.2% | **1495.3 MB/s (1294–1582)** | 904.4 MB/s (852–958) | +65.3% | 3.59 / 4.62 ms |
| `ss-2022` | **2226.4 MB/s (1847–2245)** | 1092.1 MB/s (1024–1252) | +103.9% | **2664.7 MB/s (2460–2877)** | 1725.5 MB/s (1627–1791) | +54.4% | 3.83 / 5.64 ms |
| `ss-2022-multi` | **1865.7 MB/s (1794–2210)** | 1222.1 MB/s (1072–1264) | +52.7% | **2729.7 MB/s (2487–2751)** | 1713.5 MB/s (1581–1820) | +59.3% | 3.43 / 4.15 ms |
| `vless-plain` | **4380.5 MB/s (4187–4461)** | 2835.4 MB/s (2644–2882) | +54.5% | **4932.0 MB/s (4698–5190)** | 3383.5 MB/s (3203–3805) | +45.8% | 3.40 / 4.04 ms |
| `vless-tls-vision` | **1808.4 MB/s (1703–2006)** | 714.9 MB/s (693–732) | +152.9% | **2394.1 MB/s (2369–2443)** | 1155.0 MB/s (1111–1173) | +107.3% | 6.89 / 10.22 ms |
| `vless-reality-vision` | **1793.8 MB/s (1676–2044)** | 677.4 MB/s (673–732) | +164.8% | **2370.9 MB/s (2313–2432)** | 1075.1 MB/s (1051–1114) | +120.5% | 8.76 / 23.16 ms |
| `trojan-tls` | **1977.5 MB/s (1850–2139)** | 754.3 MB/s (713–807) | +162.2% | **2612.8 MB/s (2509–2730)** | 1146.9 MB/s (1087–1237) | +127.8% | 6.57 / 14.70 ms |
| `hysteria2` | **554.5 MB/s (484–568)** | 404.0 MB/s (395–427) | +37.2% | **526.1 MB/s (524–537)** | 381.0 MB/s (372–401) | +38.1% | 3.43 / 3.98 ms |
| `snell-v6` | **1546.4 MB/s (1274–1582)** | 499.6 MB/s (456–534) | +209.5% | **2323.8 MB/s (2233–2508)** | 941.8 MB/s (891–963) | +146.7% | 3.99 / 5.59 ms |
| `vmess` | **1309.3 MB/s (1219–1408)** | 618.8 MB/s (608–629) | +111.6% | **2025.5 MB/s (2000–2121)** | 1077.8 MB/s (1012–1172) | +87.9% | 3.66 / 5.39 ms |
| `anytls` | **1589.8 MB/s (1006–1790)** | 868.2 MB/s (728–930) | +83.1% | **2065.7 MB/s (1541–2137)** | 1399.8 MB/s (1344–1420) | +47.6% | 2.77 / 8.90 ms |
| `tuic` | **427.6 MB/s (400–489)** | 404.5 MB/s (386–424) | +5.7% | **480.9 MB/s (458–489)** | 388.5 MB/s (382–421) | +23.8% | 3.31 / 3.49 ms |
| `naive` | **1268.7 MB/s (1048–1282)** | 456.6 MB/s (442–472) | +177.9% | **1445.3 MB/s (1394–1478)** | 582.1 MB/s (549–808) | +148.3% | 3.20 / 7.15 ms |
| `http` | **4204.5 MB/s (3970–4253)** | 4333.3 MB/s (4271–4406) | -3.0% | **4912.0 MB/s (4259–5232)** | 4886.8 MB/s (4646–5063) | +0.5% | 4.02 / 3.42 ms |
| `socks` | **4207.4 MB/s (4115–4380)** | 4372.1 MB/s (4180–4498) | -3.8% | **5087.5 MB/s (4597–5289)** | 4659.8 MB/s (4548–4948) | +9.2% | 3.95 / 4.12 ms |
| `shadowtls` | **2090.5 MB/s (1776–2173)** | 339.6 MB/s (328–370) | +515.6% | **2660.5 MB/s (2367–2705)** | 569.9 MB/s (526–594) | +366.8% | 2.92 / 22.23 ms |
| `shadowtls-ss2022` | **2238.7 MB/s (1865–2317)** | 468.6 MB/s (456–489) | +377.7% | **2720.6 MB/s (2581–2871)** | 805.1 MB/s (652–856) | +237.9% | 3.05 / 18.64 ms |
| `shadowtls-snell-v6` | **1523.0 MB/s (1511–1625)** | 370.3 MB/s (356–374) | +311.3% | **2324.5 MB/s (2178–2409)** | 675.8 MB/s (657–701) | +244.0% | 3.09 / 22.65 ms |
| `shadowtls-vless-plain` | **2470.2 MB/s (2114–2795)** | 572.7 MB/s (542–581) | +331.3% | **4628.7 MB/s (2737–4835)** | 1025.5 MB/s (999–1130) | +351.4% | 3.70 / 22.08 ms |
| `shadowtls-vmess` | **1185.6 MB/s (1119–1544)** | 364.9 MB/s (355–370) | +225.0% | **2079.2 MB/s (1979–2105)** | 624.7 MB/s (575–629) | +232.9% | 3.35 / 26.53 ms |
| `shadowtls-trojan` | **1868.1 MB/s (1769–2021)** | 429.7 MB/s (414–435) | +334.8% | **2697.8 MB/s (2561–2795)** | 715.1 MB/s (701–727) | +277.2% | 5.68 / 30.92 ms |
| `trusttunnel-h2` | **1090.0 MB/s (1054–1103)** | - | - | **1790.3 MB/s (1719–1850)** | - | - | 2.84 / - ms |
| `trusttunnel-h3` | **474.8 MB/s (402–497)** | - | - | **859.7 MB/s (769–878)** | - | - | 3.30 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1951.3 MB/s (1800–1998) | 1074.6 MB/s (775–1097) | +81.6% | 2477.8 MB/s (1999–2735) | 2029.1 MB/s (1913–2145) | +22.1% |
| `ss-chacha20` | 1245.5 MB/s (1132–1270) | 686.8 MB/s (594–723) | +81.3% | 1495.3 MB/s (1294–1582) | 1343.8 MB/s (1266–1416) | +11.3% |
| `ss-2022` | 2226.4 MB/s (1847–2245) | 1334.9 MB/s (1317–1522) | +66.8% | 2664.7 MB/s (2460–2877) | 2332.0 MB/s (2280–2420) | +14.3% |
| `ss-2022-multi` | 1865.7 MB/s (1794–2210) | N/A | N/A | 2729.7 MB/s (2487–2751) | N/A | N/A |
| `vless-plain` | 4380.5 MB/s (4187–4461) | 2806.8 MB/s (2717–2863) | +56.1% | 4932.0 MB/s (4698–5190) | 4133.3 MB/s (3904–4394) | +19.3% |
| `vless-tls-vision` | 1808.4 MB/s (1703–2006) | 1346.2 MB/s (1177–1537) | +34.3% | 2394.1 MB/s (2369–2443) | 2200.6 MB/s (2126–2334) | +8.8% |
| `vless-reality-vision` | 1793.8 MB/s (1676–2044) | 1211.6 MB/s (1031–1244) | +48.1% | 2370.9 MB/s (2313–2432) | 1943.3 MB/s (1921–1974) | +22.0% |
| `trojan-tls` | 1977.5 MB/s (1850–2139) | 1395.3 MB/s (1333–1477) | +41.7% | 2612.8 MB/s (2509–2730) | 2317.0 MB/s (2216–2466) | +12.8% |
| `hysteria2` | 554.5 MB/s (484–568) | 419.6 MB/s (398–424) | +32.1% | 526.1 MB/s (524–537) | 476.0 MB/s (470–493) | +10.5% |
| `snell-v6` | 1546.4 MB/s (1274–1582) | 985.9 MB/s (952–1195) | +56.9% | 2323.8 MB/s (2233–2508) | 1971.0 MB/s (1872–2042) | +17.9% |
| `vmess` | 1309.3 MB/s (1219–1408) | N/A | N/A | 2025.5 MB/s (2000–2121) | N/A | N/A |
| `anytls` | 1589.8 MB/s (1006–1790) | N/A | N/A | 2065.7 MB/s (1541–2137) | N/A | N/A |
| `tuic` | 427.6 MB/s (400–489) | N/A | N/A | 480.9 MB/s (458–489) | N/A | N/A |
| `naive` | 1268.7 MB/s (1048–1282) | N/A | N/A | 1445.3 MB/s (1394–1478) | N/A | N/A |
| `http` | 4204.5 MB/s (3970–4253) | N/A | N/A | 4912.0 MB/s (4259–5232) | N/A | N/A |
| `socks` | 4207.4 MB/s (4115–4380) | N/A | N/A | 5087.5 MB/s (4597–5289) | N/A | N/A |
| `shadowtls` | 2090.5 MB/s (1776–2173) | N/A | N/A | 2660.5 MB/s (2367–2705) | N/A | N/A |
| `shadowtls-ss2022` | 2238.7 MB/s (1865–2317) | N/A | N/A | 2720.6 MB/s (2581–2871) | N/A | N/A |
| `shadowtls-snell-v6` | 1523.0 MB/s (1511–1625) | N/A | N/A | 2324.5 MB/s (2178–2409) | N/A | N/A |
| `shadowtls-vless-plain` | 2470.2 MB/s (2114–2795) | N/A | N/A | 4628.7 MB/s (2737–4835) | N/A | N/A |
| `shadowtls-vmess` | 1185.6 MB/s (1119–1544) | N/A | N/A | 2079.2 MB/s (1979–2105) | N/A | N/A |
| `shadowtls-trojan` | 1868.1 MB/s (1769–2021) | N/A | N/A | 2697.8 MB/s (2561–2795) | N/A | N/A |
| `trusttunnel-h2` | 1090.0 MB/s (1054–1103) | N/A | N/A | 1790.3 MB/s (1719–1850) | N/A | N/A |
| `trusttunnel-h3` | 474.8 MB/s (402–497) | N/A | N/A | 859.7 MB/s (769–878) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1090.0 MB/s (1054–1103) | 472.9 MB/s (437–504) | +130.5% | 1790.3 MB/s (1719–1850) | 602.6 MB/s (561–612) | +197.1% | 2.84 / 3.54 ms | 0.625 / 3.250 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1951.3 MB/s (1800–1998) | 1308.9 MB/s (1289–1459) | +49.1% | 2477.8 MB/s (1999–2735) | 2151.7 MB/s (2070–2194) | +15.2% | 3.35 / 4.49 ms |
| `ss-chacha20` | 1245.5 MB/s (1132–1270) | 783.0 MB/s (752–789) | +59.1% | 1495.3 MB/s (1294–1582) | 1392.5 MB/s (1332–1404) | +7.4% | 3.59 / 3.29 ms |
| `ss-2022` | 2226.4 MB/s (1847–2245) | 1609.0 MB/s (1426–1640) | +38.4% | 2664.7 MB/s (2460–2877) | 2502.6 MB/s (2375–2583) | +6.5% | 3.83 / 3.25 ms |
| `ss-2022-multi` | 1865.7 MB/s (1794–2210) | 1820.7 MB/s (1598–1965) | +2.5% | 2729.7 MB/s (2487–2751) | 2540.8 MB/s (2354–2689) | +7.4% | 3.43 / 3.97 ms |
| `vless-plain` | 4380.5 MB/s (4187–4461) | 2003.6 MB/s (1751–2143) | +118.6% | 4932.0 MB/s (4698–5190) | 2445.2 MB/s (1773–2985) | +101.7% | 3.40 / 3.59 ms |
| `vless-tls-vision` | 1808.4 MB/s (1703–2006) | 1230.0 MB/s (1149–1258) | +47.0% | 2394.1 MB/s (2369–2443) | 2049.4 MB/s (1982–2097) | +16.8% | 6.89 / 7.65 ms |
| `vless-reality-vision` | 1793.8 MB/s (1676–2044) | N/A | N/A | 2370.9 MB/s (2313–2432) | N/A | N/A | 8.76 / N/A ms |
| `trojan-tls` | 1977.5 MB/s (1850–2139) | 1649.7 MB/s (1484–1653) | +19.9% | 2612.8 MB/s (2509–2730) | 2259.9 MB/s (2108–2335) | +15.6% | 6.57 / 6.26 ms |
| `hysteria2` | 554.5 MB/s (484–568) | 549.3 MB/s (506–591) | +0.9% | 526.1 MB/s (524–537) | 525.2 MB/s (508–531) | +0.2% | 3.43 / 3.42 ms |
| `snell-v6` | 1546.4 MB/s (1274–1582) | 1312.1 MB/s (1112–1419) | +17.9% | 2323.8 MB/s (2233–2508) | 2034.1 MB/s (1975–2139) | +14.2% | 3.99 / 3.73 ms |
| `vmess` | 1309.3 MB/s (1219–1408) | N/A | N/A | 2025.5 MB/s (2000–2121) | N/A | N/A | 3.66 / N/A ms |
| `anytls` | 1589.8 MB/s (1006–1790) | N/A | N/A | 2065.7 MB/s (1541–2137) | N/A | N/A | 2.77 / N/A ms |
| `tuic` | 427.6 MB/s (400–489) | N/A | N/A | 480.9 MB/s (458–489) | N/A | N/A | 3.31 / N/A ms |
| `naive` | 1268.7 MB/s (1048–1282) | N/A | N/A | 1445.3 MB/s (1394–1478) | N/A | N/A | 3.20 / N/A ms |
| `http` | 4204.5 MB/s (3970–4253) | N/A | N/A | 4912.0 MB/s (4259–5232) | N/A | N/A | 4.02 / N/A ms |
| `socks` | 4207.4 MB/s (4115–4380) | N/A | N/A | 5087.5 MB/s (4597–5289) | N/A | N/A | 3.95 / N/A ms |
| `shadowtls` | 2090.5 MB/s (1776–2173) | N/A | N/A | 2660.5 MB/s (2367–2705) | N/A | N/A | 2.92 / N/A ms |
| `shadowtls-ss2022` | 2238.7 MB/s (1865–2317) | N/A | N/A | 2720.6 MB/s (2581–2871) | N/A | N/A | 3.05 / N/A ms |
| `shadowtls-snell-v6` | 1523.0 MB/s (1511–1625) | N/A | N/A | 2324.5 MB/s (2178–2409) | N/A | N/A | 3.09 / N/A ms |
| `shadowtls-vless-plain` | 2470.2 MB/s (2114–2795) | N/A | N/A | 4628.7 MB/s (2737–4835) | N/A | N/A | 3.70 / N/A ms |
| `shadowtls-vmess` | 1185.6 MB/s (1119–1544) | N/A | N/A | 2079.2 MB/s (1979–2105) | N/A | N/A | 3.35 / N/A ms |
| `shadowtls-trojan` | 1868.1 MB/s (1769–2021) | N/A | N/A | 2697.8 MB/s (2561–2795) | N/A | N/A | 5.68 / N/A ms |
| `trusttunnel-h2` | 1090.0 MB/s (1054–1103) | N/A | N/A | 1790.3 MB/s (1719–1850) | N/A | N/A | 2.84 / N/A ms |
| `trusttunnel-h3` | 474.8 MB/s (402–497) | N/A | N/A | 859.7 MB/s (769–878) | N/A | N/A | 3.30 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1951.3 MB/s (1800–1998) | 732.9 MB/s (662–753) | +166.2% | 2477.8 MB/s (1999–2735) | 1362.2 MB/s (1326–1622) | +81.9% | 3.35 / 3.73 ms |
| `ss-chacha20` | 1245.5 MB/s (1132–1270) | 610.8 MB/s (588–647) | +103.9% | 1495.3 MB/s (1294–1582) | 1082.2 MB/s (1040–1165) | +38.2% | 3.59 / 3.64 ms |
| `ss-2022` | 2226.4 MB/s (1847–2245) | 1214.4 MB/s (1146–1257) | +83.3% | 2664.7 MB/s (2460–2877) | 2176.8 MB/s (1857–2261) | +22.4% | 3.83 / 3.72 ms |
| `ss-2022-multi` | 1865.7 MB/s (1794–2210) | 1169.5 MB/s (1131–1359) | +59.5% | 2729.7 MB/s (2487–2751) | 2057.6 MB/s (2030–2252) | +32.7% | 3.43 / 3.69 ms |
| `vless-plain` | 4380.5 MB/s (4187–4461) | 4155.2 MB/s (3972–4332) | +5.4% | 4932.0 MB/s (4698–5190) | 2602.1 MB/s (1599–2731) | +89.5% | 3.40 / 2.90 ms |
| `vless-tls-vision` | 1808.4 MB/s (1703–2006) | 751.2 MB/s (698–766) | +140.7% | 2394.1 MB/s (2369–2443) | 1428.6 MB/s (1347–1599) | +67.6% | 6.89 / 10.35 ms |
| `vless-reality-vision` | 1793.8 MB/s (1676–2044) | 726.0 MB/s (688–838) | +147.1% | 2370.9 MB/s (2313–2432) | 1418.3 MB/s (1337–1550) | +67.2% | 8.76 / 10.56 ms |
| `trojan-tls` | 1977.5 MB/s (1850–2139) | 754.9 MB/s (730–805) | +162.0% | 2612.8 MB/s (2509–2730) | 1517.7 MB/s (1488–1604) | +72.2% | 6.57 / 9.47 ms |
| `hysteria2` | 554.5 MB/s (484–568) | 419.2 MB/s (411–424) | +32.3% | 526.1 MB/s (524–537) | 375.7 MB/s (368–392) | +40.0% | 3.43 / 3.26 ms |
| `snell-v6` | 1546.4 MB/s (1274–1582) | 715.8 MB/s (611–723) | +116.1% | 2323.8 MB/s (2233–2508) | 1258.7 MB/s (1148–1351) | +84.6% | 3.99 / 5.07 ms |
| `vmess` | 1309.3 MB/s (1219–1408) | 672.4 MB/s (585–677) | +94.7% | 2025.5 MB/s (2000–2121) | 1288.5 MB/s (1197–1448) | +57.2% | 3.66 / 4.03 ms |
| `anytls` | 1589.8 MB/s (1006–1790) | 1234.2 MB/s (1127–1262) | +28.8% | 2065.7 MB/s (1541–2137) | 1727.0 MB/s (1677–1843) | +19.6% | 2.77 / 8.01 ms |
| `tuic` | 427.6 MB/s (400–489) | 322.9 MB/s (321–326) | +32.4% | 480.9 MB/s (458–489) | 352.5 MB/s (349–357) | +36.4% | 3.31 / 3.33 ms |
| `naive` | 1268.7 MB/s (1048–1282) | **FAIL** | timed out | 1445.3 MB/s (1394–1478) | **FAIL** | — | 3.20 / FAIL |
| `http` | 4204.5 MB/s (3970–4253) | 2772.6 MB/s (2434–3045) | +51.6% | 4912.0 MB/s (4259–5232) | 4427.3 MB/s (2845–4836) | +10.9% | 4.02 / 4.57 ms |
| `socks` | 4207.4 MB/s (4115–4380) | 4375.9 MB/s (4051–4565) | -3.9% | 5087.5 MB/s (4597–5289) | 2582.3 MB/s (2265–4629) | +97.0% | 3.95 / 3.62 ms |
| `shadowtls` | 2090.5 MB/s (1776–2173) | 483.8 MB/s (468–499) | +332.1% | 2660.5 MB/s (2367–2705) | 813.5 MB/s (786–831) | +227.0% | 2.92 / 21.03 ms |
| `shadowtls-ss2022` | 2238.7 MB/s (1865–2317) | 602.7 MB/s (595–636) | +271.4% | 2720.6 MB/s (2581–2871) | 924.9 MB/s (890–958) | +194.2% | 3.05 / 20.77 ms |
| `shadowtls-snell-v6` | 1523.0 MB/s (1511–1625) | 450.1 MB/s (432–473) | +238.4% | 2324.5 MB/s (2178–2409) | 757.2 MB/s (750–783) | +207.0% | 3.09 / 24.15 ms |
| `shadowtls-vless-plain` | 2470.2 MB/s (2114–2795) | 552.4 MB/s (536–570) | +347.2% | 4628.7 MB/s (2737–4835) | 892.2 MB/s (879–914) | +418.8% | 3.70 / 24.60 ms |
| `shadowtls-vmess` | 1185.6 MB/s (1119–1544) | 467.5 MB/s (450–488) | +153.6% | 2079.2 MB/s (1979–2105) | 778.0 MB/s (769–779) | +167.3% | 3.35 / 25.43 ms |
| `shadowtls-trojan` | 1868.1 MB/s (1769–2021) | 470.6 MB/s (459–484) | +296.9% | 2697.8 MB/s (2561–2795) | 796.2 MB/s (777–823) | +238.8% | 5.68 / 30.35 ms |
| `trusttunnel-h2` | 1090.0 MB/s (1054–1103) | N/A | N/A | 1790.3 MB/s (1719–1850) | N/A | N/A | 2.84 / N/A ms |
| `trusttunnel-h3` | 474.8 MB/s (402–497) | N/A | N/A | 859.7 MB/s (769–878) | N/A | N/A | 3.30 / N/A ms |
