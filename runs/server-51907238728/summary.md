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
| `ss-aes256` | **2619.0 MB/s (2600–2830)** | 764.4 MB/s (753–812) | +242.6% | **3248.3 MB/s (2850–3288)** | 1416.6 MB/s (1318–1452) | +129.3% | 2.72 / 4.81 ms |
| `ss-chacha20` | **1366.0 MB/s (1225–1417)** | 651.9 MB/s (634–675) | +109.6% | **1795.6 MB/s (1683–2042)** | 1240.8 MB/s (1192–1263) | +44.7% | 2.73 / 5.03 ms |
| `ss-2022` | **2901.8 MB/s (2718–2980)** | 1432.9 MB/s (1371–1682) | +102.5% | **3387.2 MB/s (3230–3811)** | 2125.3 MB/s (1935–2189) | +59.4% | 2.46 / 3.91 ms |
| `ss-2022-multi` | **2632.1 MB/s (2512–2918)** | 1441.3 MB/s (1343–1631) | +82.6% | **3382.5 MB/s (3296–3572)** | 2130.8 MB/s (2031–2231) | +58.7% | 2.45 / 2.99 ms |
| `vless-plain` | **5034.3 MB/s (4693–5593)** | 3470.5 MB/s (3237–3587) | +45.1% | **5670.3 MB/s (5479–6004)** | 4243.6 MB/s (3872–4781) | +33.6% | 2.15 / 3.87 ms |
| `vless-tls-vision` | **2589.8 MB/s (2460–2682)** | 921.1 MB/s (869–931) | +181.2% | **3362.0 MB/s (3148–3492)** | 1408.8 MB/s (1340–1433) | +138.6% | 5.71 / 5.55 ms |
| `vless-reality-vision` | **2374.5 MB/s (2313–2517)** | 861.3 MB/s (836–959) | +175.7% | **3096.4 MB/s (2769–3255)** | 1329.1 MB/s (1322–1390) | +133.0% | 5.88 / 23.12 ms |
| `trojan-tls` | **2613.8 MB/s (2576–2662)** | 942.7 MB/s (905–989) | +177.3% | **3263.6 MB/s (3149–3589)** | 1531.9 MB/s (1404–1601) | +113.0% | 4.15 / 10.36 ms |
| `hysteria2` | **678.5 MB/s (552–802)** | 534.6 MB/s (507–591) | +26.9% | **624.2 MB/s (616–645)** | 509.7 MB/s (507–540) | +22.5% | 2.66 / 2.98 ms |
| `snell-v6` | **2132.1 MB/s (1965–2383)** | 584.4 MB/s (563–587) | +264.8% | **3010.6 MB/s (2967–3313)** | 1170.5 MB/s (1135–1232) | +157.2% | 2.82 / 5.11 ms |
| `vmess` | **1416.8 MB/s (1387–1748)** | 739.2 MB/s (705–811) | +91.7% | **2473.8 MB/s (2307–2498)** | 1353.8 MB/s (1225–1417) | +82.7% | 2.35 / 4.74 ms |
| `anytls` | **1881.2 MB/s (1239–2807)** | 985.2 MB/s (904–1383) | +90.9% | **2498.6 MB/s (2414–2768)** | 1772.9 MB/s (1503–1907) | +40.9% | 3.03 / 4.39 ms |
| `tuic` | **559.3 MB/s (507–576)** | 531.8 MB/s (522–571) | +5.2% | **626.6 MB/s (614–640)** | 515.2 MB/s (491–520) | +21.6% | 3.27 / 3.02 ms |
| `naive` | **1666.0 MB/s (1512–1922)** | 588.0 MB/s (556–597) | +183.3% | **1442.0 MB/s (1298–1486)** | 709.3 MB/s (699–720) | +103.3% | 2.79 / 4.57 ms |
| `http` | **5025.4 MB/s (4880–5233)** | 4896.4 MB/s (4411–5036) | +2.6% | **5582.9 MB/s (5414–5845)** | 5187.2 MB/s (4565–5510) | +7.6% | 2.96 / 3.68 ms |
| `socks` | **5180.8 MB/s (4720–5327)** | 4538.0 MB/s (4122–5100) | +14.2% | **5677.7 MB/s (5297–5916)** | 5234.5 MB/s (4844–5417) | +8.5% | 3.19 / 3.62 ms |
| `shadowtls` | **785.0 MB/s (750–795)** | 415.2 MB/s (395–445) | +89.1% | **1272.7 MB/s (1267–1314)** | 711.2 MB/s (680–740) | +79.0% | 18.71 / 16.94 ms |
| `shadowtls-ss2022` | **737.4 MB/s (718–921)** | 564.5 MB/s (542–605) | +30.6% | **1260.4 MB/s (1215–1307)** | 925.6 MB/s (921–976) | +36.2% | 17.24 / 22.50 ms |
| `shadowtls-snell-v6` | **741.8 MB/s (738–758)** | 463.0 MB/s (457–474) | +60.2% | **1216.3 MB/s (1136–1259)** | 798.3 MB/s (754–816) | +52.4% | 20.06 / 22.46 ms |
| `shadowtls-vless-plain` | **695.6 MB/s (683–707)** | 672.2 MB/s (630–717) | +3.5% | **1185.5 MB/s (1149–1206)** | 1184.0 MB/s (1107–1259) | +0.1% | 18.41 / 21.25 ms |
| `shadowtls-vmess` | **765.4 MB/s (748–811)** | 438.2 MB/s (407–487) | +74.7% | **1212.3 MB/s (1147–1267)** | 735.2 MB/s (729–761) | +64.9% | 19.36 / 19.49 ms |
| `shadowtls-trojan` | **732.1 MB/s (727–771)** | 526.1 MB/s (520–546) | +39.2% | **1276.5 MB/s (1219–1336)** | 874.0 MB/s (822–897) | +46.1% | 21.35 / 25.78 ms |
| `trusttunnel-h2` | **1381.1 MB/s (1286–1460)** | - | - | **2137.7 MB/s (2053–2184)** | - | - | 3.15 / - ms |
| `trusttunnel-h3` | **581.9 MB/s (538–616)** | - | - | **1060.8 MB/s (1043–1131)** | - | - | 2.70 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2619.0 MB/s (2600–2830) | 1121.3 MB/s (1108–1185) | +133.6% | 3248.3 MB/s (2850–3288) | 2546.9 MB/s (2293–2576) | +27.5% |
| `ss-chacha20` | 1366.0 MB/s (1225–1417) | 760.8 MB/s (726–948) | +79.6% | 1795.6 MB/s (1683–2042) | 1427.5 MB/s (1251–1706) | +25.8% |
| `ss-2022` | 2901.8 MB/s (2718–2980) | 1785.6 MB/s (1486–1798) | +62.5% | 3387.2 MB/s (3230–3811) | 2943.3 MB/s (2867–3056) | +15.1% |
| `ss-2022-multi` | 2632.1 MB/s (2512–2918) | N/A | N/A | 3382.5 MB/s (3296–3572) | N/A | N/A |
| `vless-plain` | 5034.3 MB/s (4693–5593) | 2966.5 MB/s (2515–3181) | +69.7% | 5670.3 MB/s (5479–6004) | 4448.7 MB/s (4095–4888) | +27.5% |
| `vless-tls-vision` | 2589.8 MB/s (2460–2682) | 1765.2 MB/s (1638–1780) | +46.7% | 3362.0 MB/s (3148–3492) | 3078.6 MB/s (2663–3166) | +9.2% |
| `vless-reality-vision` | 2374.5 MB/s (2313–2517) | 1387.4 MB/s (1358–1900) | +71.1% | 3096.4 MB/s (2769–3255) | 2518.8 MB/s (2380–2563) | +22.9% |
| `trojan-tls` | 2613.8 MB/s (2576–2662) | 1678.2 MB/s (1590–1867) | +55.7% | 3263.6 MB/s (3149–3589) | 3015.1 MB/s (2873–3060) | +8.2% |
| `hysteria2` | 678.5 MB/s (552–802) | 568.6 MB/s (568–581) | +19.3% | 624.2 MB/s (616–645) | 645.4 MB/s (643–652) | -3.3% |
| `snell-v6` | 2132.1 MB/s (1965–2383) | 1181.8 MB/s (1113–1339) | +80.4% | 3010.6 MB/s (2967–3313) | 2397.8 MB/s (2277–2443) | +25.6% |
| `vmess` | 1416.8 MB/s (1387–1748) | N/A | N/A | 2473.8 MB/s (2307–2498) | N/A | N/A |
| `anytls` | 1881.2 MB/s (1239–2807) | N/A | N/A | 2498.6 MB/s (2414–2768) | N/A | N/A |
| `tuic` | 559.3 MB/s (507–576) | N/A | N/A | 626.6 MB/s (614–640) | N/A | N/A |
| `naive` | 1666.0 MB/s (1512–1922) | N/A | N/A | 1442.0 MB/s (1298–1486) | N/A | N/A |
| `http` | 5025.4 MB/s (4880–5233) | N/A | N/A | 5582.9 MB/s (5414–5845) | N/A | N/A |
| `socks` | 5180.8 MB/s (4720–5327) | N/A | N/A | 5677.7 MB/s (5297–5916) | N/A | N/A |
| `shadowtls` | 785.0 MB/s (750–795) | N/A | N/A | 1272.7 MB/s (1267–1314) | N/A | N/A |
| `shadowtls-ss2022` | 737.4 MB/s (718–921) | N/A | N/A | 1260.4 MB/s (1215–1307) | N/A | N/A |
| `shadowtls-snell-v6` | 741.8 MB/s (738–758) | N/A | N/A | 1216.3 MB/s (1136–1259) | N/A | N/A |
| `shadowtls-vless-plain` | 695.6 MB/s (683–707) | N/A | N/A | 1185.5 MB/s (1149–1206) | N/A | N/A |
| `shadowtls-vmess` | 765.4 MB/s (748–811) | N/A | N/A | 1212.3 MB/s (1147–1267) | N/A | N/A |
| `shadowtls-trojan` | 732.1 MB/s (727–771) | N/A | N/A | 1276.5 MB/s (1219–1336) | N/A | N/A |
| `trusttunnel-h2` | 1381.1 MB/s (1286–1460) | N/A | N/A | 2137.7 MB/s (2053–2184) | N/A | N/A |
| `trusttunnel-h3` | 581.9 MB/s (538–616) | N/A | N/A | 1060.8 MB/s (1043–1131) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1381.1 MB/s (1286–1460) | 580.1 MB/s (570–594) | +138.1% | 2137.7 MB/s (2053–2184) | 767.5 MB/s (711–773) | +178.5% | 3.15 / 3.03 ms | 0.469 / 2.656 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2619.0 MB/s (2600–2830) | 1643.5 MB/s (1548–1732) | +59.4% | 3248.3 MB/s (2850–3288) | 2799.1 MB/s (2692–2806) | +16.0% | 2.72 / 2.97 ms |
| `ss-chacha20` | 1366.0 MB/s (1225–1417) | 1020.8 MB/s (964–1047) | +33.8% | 1795.6 MB/s (1683–2042) | 1647.5 MB/s (1543–1695) | +9.0% | 2.73 / 2.66 ms |
| `ss-2022` | 2901.8 MB/s (2718–2980) | 2197.1 MB/s (1845–2249) | +32.1% | 3387.2 MB/s (3230–3811) | 3215.9 MB/s (2948–3421) | +5.3% | 2.46 / 3.24 ms |
| `ss-2022-multi` | 2632.1 MB/s (2512–2918) | 2444.9 MB/s (2316–2524) | +7.7% | 3382.5 MB/s (3296–3572) | 3288.7 MB/s (3088–3470) | +2.9% | 2.45 / 3.75 ms |
| `vless-plain` | 5034.3 MB/s (4693–5593) | 2358.3 MB/s (2309–2432) | +113.5% | 5670.3 MB/s (5479–6004) | 4143.4 MB/s (3882–4291) | +36.9% | 2.15 / 2.49 ms |
| `vless-tls-vision` | 2589.8 MB/s (2460–2682) | 1661.5 MB/s (1593–1685) | +55.9% | 3362.0 MB/s (3148–3492) | 2662.0 MB/s (2528–2805) | +26.3% | 5.71 / 5.06 ms |
| `vless-reality-vision` | 2374.5 MB/s (2313–2517) | N/A | N/A | 3096.4 MB/s (2769–3255) | N/A | N/A | 5.88 / N/A ms |
| `trojan-tls` | 2613.8 MB/s (2576–2662) | 2045.3 MB/s (1933–2076) | +27.8% | 3263.6 MB/s (3149–3589) | 2797.0 MB/s (2646–3039) | +16.7% | 4.15 / 6.37 ms |
| `hysteria2` | 678.5 MB/s (552–802) | 647.4 MB/s (589–675) | +4.8% | 624.2 MB/s (616–645) | 595.3 MB/s (580–607) | +4.9% | 2.66 / 3.22 ms |
| `snell-v6` | 2132.1 MB/s (1965–2383) | 1701.1 MB/s (1620–1897) | +25.3% | 3010.6 MB/s (2967–3313) | 2496.7 MB/s (2389–2606) | +20.6% | 2.82 / 3.48 ms |
| `vmess` | 1416.8 MB/s (1387–1748) | N/A | N/A | 2473.8 MB/s (2307–2498) | N/A | N/A | 2.35 / N/A ms |
| `anytls` | 1881.2 MB/s (1239–2807) | N/A | N/A | 2498.6 MB/s (2414–2768) | N/A | N/A | 3.03 / N/A ms |
| `tuic` | 559.3 MB/s (507–576) | N/A | N/A | 626.6 MB/s (614–640) | N/A | N/A | 3.27 / N/A ms |
| `naive` | 1666.0 MB/s (1512–1922) | N/A | N/A | 1442.0 MB/s (1298–1486) | N/A | N/A | 2.79 / N/A ms |
| `http` | 5025.4 MB/s (4880–5233) | N/A | N/A | 5582.9 MB/s (5414–5845) | N/A | N/A | 2.96 / N/A ms |
| `socks` | 5180.8 MB/s (4720–5327) | N/A | N/A | 5677.7 MB/s (5297–5916) | N/A | N/A | 3.19 / N/A ms |
| `shadowtls` | 785.0 MB/s (750–795) | N/A | N/A | 1272.7 MB/s (1267–1314) | N/A | N/A | 18.71 / N/A ms |
| `shadowtls-ss2022` | 737.4 MB/s (718–921) | N/A | N/A | 1260.4 MB/s (1215–1307) | N/A | N/A | 17.24 / N/A ms |
| `shadowtls-snell-v6` | 741.8 MB/s (738–758) | N/A | N/A | 1216.3 MB/s (1136–1259) | N/A | N/A | 20.06 / N/A ms |
| `shadowtls-vless-plain` | 695.6 MB/s (683–707) | N/A | N/A | 1185.5 MB/s (1149–1206) | N/A | N/A | 18.41 / N/A ms |
| `shadowtls-vmess` | 765.4 MB/s (748–811) | N/A | N/A | 1212.3 MB/s (1147–1267) | N/A | N/A | 19.36 / N/A ms |
| `shadowtls-trojan` | 732.1 MB/s (727–771) | N/A | N/A | 1276.5 MB/s (1219–1336) | N/A | N/A | 21.35 / N/A ms |
| `trusttunnel-h2` | 1381.1 MB/s (1286–1460) | N/A | N/A | 2137.7 MB/s (2053–2184) | N/A | N/A | 3.15 / N/A ms |
| `trusttunnel-h3` | 581.9 MB/s (538–616) | N/A | N/A | 1060.8 MB/s (1043–1131) | N/A | N/A | 2.70 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2619.0 MB/s (2600–2830) | 890.6 MB/s (767–933) | +194.1% | 3248.3 MB/s (2850–3288) | 1460.0 MB/s (1356–1764) | +122.5% | 2.72 / 2.87 ms |
| `ss-chacha20` | 1366.0 MB/s (1225–1417) | 694.9 MB/s (676–743) | +96.6% | 1795.6 MB/s (1683–2042) | 1373.4 MB/s (1217–1446) | +30.7% | 2.73 / 2.86 ms |
| `ss-2022` | 2901.8 MB/s (2718–2980) | 1598.4 MB/s (1536–1614) | +81.5% | 3387.2 MB/s (3230–3811) | 2608.2 MB/s (2456–2633) | +29.9% | 2.46 / 3.21 ms |
| `ss-2022-multi` | 2632.1 MB/s (2512–2918) | 1548.2 MB/s (1439–1678) | +70.0% | 3382.5 MB/s (3296–3572) | 2642.4 MB/s (2620–2806) | +28.0% | 2.45 / 3.06 ms |
| `vless-plain` | 5034.3 MB/s (4693–5593) | 5422.8 MB/s (5133–5578) | -7.2% | 5670.3 MB/s (5479–6004) | 5655.3 MB/s (5395–5685) | +0.3% | 2.15 / 2.78 ms |
| `vless-tls-vision` | 2589.8 MB/s (2460–2682) | 899.1 MB/s (838–1039) | +188.0% | 3362.0 MB/s (3148–3492) | 1842.4 MB/s (1504–1919) | +82.5% | 5.71 / 8.86 ms |
| `vless-reality-vision` | 2374.5 MB/s (2313–2517) | 904.0 MB/s (890–963) | +162.7% | 3096.4 MB/s (2769–3255) | 1780.0 MB/s (1637–1958) | +74.0% | 5.88 / 9.26 ms |
| `trojan-tls` | 2613.8 MB/s (2576–2662) | 927.2 MB/s (868–943) | +181.9% | 3263.6 MB/s (3149–3589) | 1826.0 MB/s (1589–1918) | +78.7% | 4.15 / 8.02 ms |
| `hysteria2` | 678.5 MB/s (552–802) | 481.0 MB/s (473–515) | +41.1% | 624.2 MB/s (616–645) | 433.1 MB/s (432–450) | +44.1% | 2.66 / 3.47 ms |
| `snell-v6` | 2132.1 MB/s (1965–2383) | 700.8 MB/s (690–866) | +204.2% | 3010.6 MB/s (2967–3313) | 1546.5 MB/s (1347–1638) | +94.7% | 2.82 / 2.31 ms |
| `vmess` | 1416.8 MB/s (1387–1748) | 767.9 MB/s (689–840) | +84.5% | 2473.8 MB/s (2307–2498) | 1470.9 MB/s (1377–1628) | +68.2% | 2.35 / 4.22 ms |
| `anytls` | 1881.2 MB/s (1239–2807) | 1658.1 MB/s (1342–1680) | +13.5% | 2498.6 MB/s (2414–2768) | 2214.5 MB/s (2156–2240) | +12.8% | 3.03 / 3.54 ms |
| `tuic` | 559.3 MB/s (507–576) | 409.1 MB/s (405–424) | +36.7% | 626.6 MB/s (614–640) | 429.5 MB/s (425–442) | +45.9% | 3.27 / 3.67 ms |
| `naive` | 1666.0 MB/s (1512–1922) | 954.8 MB/s (819–1011) | +74.5% | 1442.0 MB/s (1298–1486) | 940.6 MB/s (375–1048) | +53.3% | 2.79 / 5.65 ms |
| `http` | 5025.4 MB/s (4880–5233) | 5246.4 MB/s (5071–5521) | -4.2% | 5582.9 MB/s (5414–5845) | 5445.2 MB/s (5231–5729) | +2.5% | 2.96 / 3.52 ms |
| `socks` | 5180.8 MB/s (4720–5327) | 5064.6 MB/s (5046–5251) | +2.3% | 5677.7 MB/s (5297–5916) | 5728.7 MB/s (5135–6009) | -0.9% | 3.19 / 4.46 ms |
| `shadowtls` | 785.0 MB/s (750–795) | 571.4 MB/s (552–601) | +37.4% | 1272.7 MB/s (1267–1314) | 955.6 MB/s (930–991) | +33.2% | 18.71 / 20.88 ms |
| `shadowtls-ss2022` | 737.4 MB/s (718–921) | 730.0 MB/s (709–759) | +1.0% | 1260.4 MB/s (1215–1307) | 1119.1 MB/s (1029–1139) | +12.6% | 17.24 / 20.48 ms |
| `shadowtls-snell-v6` | 741.8 MB/s (738–758) | 544.6 MB/s (521–565) | +36.2% | 1216.3 MB/s (1136–1259) | 902.4 MB/s (871–917) | +34.8% | 20.06 / 21.44 ms |
| `shadowtls-vless-plain` | 695.6 MB/s (683–707) | 644.2 MB/s (619–655) | +8.0% | 1185.5 MB/s (1149–1206) | 1098.6 MB/s (1026–1147) | +7.9% | 18.41 / 19.47 ms |
| `shadowtls-vmess` | 765.4 MB/s (748–811) | 560.8 MB/s (538–570) | +36.5% | 1212.3 MB/s (1147–1267) | 929.3 MB/s (836–948) | +30.5% | 19.36 / 20.36 ms |
| `shadowtls-trojan` | 732.1 MB/s (727–771) | 562.3 MB/s (532–575) | +30.2% | 1276.5 MB/s (1219–1336) | 964.1 MB/s (934–970) | +32.4% | 21.35 / 26.12 ms |
| `trusttunnel-h2` | 1381.1 MB/s (1286–1460) | N/A | N/A | 2137.7 MB/s (2053–2184) | N/A | N/A | 3.15 / N/A ms |
| `trusttunnel-h3` | 581.9 MB/s (538–616) | N/A | N/A | 1060.8 MB/s (1043–1131) | N/A | N/A | 2.70 / N/A ms |
