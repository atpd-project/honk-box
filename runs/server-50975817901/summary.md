## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **2145.8 MB/s (1928–2200)** | 838.2 MB/s (741–892) | +156.0% | **2554.1 MB/s (2134–2648)** | 1427.7 MB/s (1228–1476) | +78.9% | 2.99 / 4.37 ms |
| `ss-chacha20` | **1120.8 MB/s (988–1156)** | 609.9 MB/s (600–703) | +83.8% | **1362.3 MB/s (1227–1411)** | 1031.4 MB/s (995–1056) | +32.1% | 3.03 / 4.56 ms |
| `ss-2022` | **2025.2 MB/s (1961–2227)** | 1368.2 MB/s (1272–1509) | +48.0% | **2666.5 MB/s (2606–2733)** | 1875.2 MB/s (1815–2043) | +42.2% | 3.22 / 5.41 ms |
| `ss-2022-multi` | **2142.4 MB/s (1923–2256)** | 1356.1 MB/s (1261–1538) | +58.0% | **2541.4 MB/s (2462–2748)** | 1836.5 MB/s (1761–1993) | +38.4% | 3.21 / 4.51 ms |
| `vless-plain` | **3943.0 MB/s (3282–3969)** | 2531.7 MB/s (2385–2596) | +55.7% | **4931.3 MB/s (4540–5141)** | 3381.8 MB/s (2835–3683) | +45.8% | 3.74 / 4.16 ms |
| `vless-tls-vision` | **1883.9 MB/s (1796–2011)** | 861.7 MB/s (818–970) | +118.6% | **2322.1 MB/s (2141–2331)** | 1393.4 MB/s (1321–1509) | +66.7% | 9.27 / 12.95 ms |
| `vless-reality-vision` | **1922.4 MB/s (1727–2029)** | 811.8 MB/s (763–915) | +136.8% | **2332.7 MB/s (2170–2397)** | 1250.1 MB/s (1209–1326) | +86.6% | 9.00 / 25.52 ms |
| `trojan-tls` | **2002.2 MB/s (1882–2113)** | 927.3 MB/s (920–1007) | +115.9% | **2536.2 MB/s (2467–2570)** | 1401.4 MB/s (1299–1508) | +81.0% | 4.48 / 11.63 ms |
| `hysteria2` | **545.6 MB/s (408–620)** | 427.6 MB/s (387–439) | +27.6% | **634.0 MB/s (611–642)** | 392.3 MB/s (380–420) | +61.6% | 3.40 / 3.73 ms |
| `snell-v6` | **1722.5 MB/s (1716–1783)** | 709.5 MB/s (642–792) | +142.8% | **2303.3 MB/s (2221–2386)** | 1180.7 MB/s (1102–1348) | +95.1% | 3.47 / 3.52 ms |
| `vmess` | **1440.5 MB/s (1267–1511)** | 834.5 MB/s (810–845) | +72.6% | **1967.0 MB/s (1886–2140)** | 1456.7 MB/s (1386–1599) | +35.0% | 3.72 / 5.56 ms |
| `anytls` | **1321.5 MB/s (873–1715)** | 1016.0 MB/s (947–1097) | +30.1% | **1784.0 MB/s (1553–1987)** | 1532.5 MB/s (1382–1766) | +16.4% | 3.24 / 7.59 ms |
| `tuic` | **477.6 MB/s (407–531)** | 453.3 MB/s (430–463) | +5.3% | **513.7 MB/s (503–520)** | 412.2 MB/s (404–438) | +24.6% | 3.17 / 3.47 ms |
| `naive` | **1355.1 MB/s (1038–1402)** | 623.8 MB/s (574–638) | +117.2% | **1299.7 MB/s (1222–1435)** | 732.6 MB/s (709–807) | +77.4% | 3.54 / 5.13 ms |
| `http` | **3561.9 MB/s (3346–4050)** | 3535.2 MB/s (3395–3616) | +0.8% | **4702.2 MB/s (4322–4722)** | 4731.2 MB/s (4416–4977) | -0.6% | 3.04 / 3.53 ms |
| `socks` | **3573.1 MB/s (3476–3831)** | 3389.3 MB/s (3355–3627) | +5.4% | **4678.2 MB/s (4458–5062)** | 4514.9 MB/s (4275–4886) | +3.6% | 3.49 / 5.32 ms |
| `shadowtls` | **718.3 MB/s (673–802)** | 427.0 MB/s (418–458) | +68.2% | **962.8 MB/s (933–977)** | 680.0 MB/s (672–691) | +41.6% | 20.87 / 30.94 ms |
| `shadowtls-ss2022` | **691.6 MB/s (663–736)** | 493.9 MB/s (42–534) | +40.0% | **960.4 MB/s (923–990)** | 779.0 MB/s (706–858) | +23.3% | 24.21 / 26.71 ms |
| `shadowtls-snell-v6` | **674.4 MB/s (640–702)** | 447.5 MB/s (398–473) | +50.7% | **888.6 MB/s (878–914)** | 698.7 MB/s (634–724) | +27.2% | 22.46 / 29.03 ms |
| `shadowtls-vless-plain` | **644.3 MB/s (621–695)** | 577.2 MB/s (533–662) | +11.6% | **962.7 MB/s (924–1020)** | 812.9 MB/s (770–894) | +18.4% | 22.13 / 20.17 ms |
| `shadowtls-vmess` | **695.3 MB/s (662–721)** | 409.6 MB/s (393–453) | +69.7% | **912.2 MB/s (895–955)** | 659.8 MB/s (646–710) | +38.3% | 21.45 / 26.87 ms |
| `shadowtls-trojan` | **694.5 MB/s (675–768)** | 449.3 MB/s (439–512) | +54.6% | **918.5 MB/s (894–962)** | 745.9 MB/s (728–777) | +23.1% | 25.66 / 37.93 ms |
| `trusttunnel-h2` | **1304.7 MB/s (1235–1365)** | - | - | **1848.0 MB/s (1798–2005)** | - | - | 3.03 / - ms |
| `trusttunnel-h3` | **523.1 MB/s (441–559)** | - | - | **883.7 MB/s (848–891)** | - | - | 3.59 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2145.8 MB/s (1928–2200) | 1098.4 MB/s (1089–1114) | +95.4% | 2554.1 MB/s (2134–2648) | 2099.0 MB/s (2016–2139) | +21.7% |
| `ss-chacha20` | 1120.8 MB/s (988–1156) | 682.4 MB/s (560–746) | +64.3% | 1362.3 MB/s (1227–1411) | 1292.7 MB/s (1253–1298) | +5.4% |
| `ss-2022` | 2025.2 MB/s (1961–2227) | 1325.9 MB/s (1035–1543) | +52.7% | 2666.5 MB/s (2606–2733) | 2409.1 MB/s (2244–2545) | +10.7% |
| `ss-2022-multi` | 2142.4 MB/s (1923–2256) | N/A | N/A | 2541.4 MB/s (2462–2748) | N/A | N/A |
| `vless-plain` | 3943.0 MB/s (3282–3969) | 3251.7 MB/s (3034–3445) | +21.3% | 4931.3 MB/s (4540–5141) | 4208.4 MB/s (3902–4503) | +17.2% |
| `vless-tls-vision` | 1883.9 MB/s (1796–2011) | 1267.7 MB/s (1108–1543) | +48.6% | 2322.1 MB/s (2141–2331) | 2124.2 MB/s (2016–2156) | +9.3% |
| `vless-reality-vision` | 1922.4 MB/s (1727–2029) | 1119.5 MB/s (1001–1224) | +71.7% | 2332.7 MB/s (2170–2397) | 1851.6 MB/s (1779–2044) | +26.0% |
| `trojan-tls` | 2002.2 MB/s (1882–2113) | 1175.0 MB/s (1108–1474) | +70.4% | 2536.2 MB/s (2467–2570) | 2351.4 MB/s (2149–2419) | +7.9% |
| `hysteria2` | 545.6 MB/s (408–620) | 457.7 MB/s (419–474) | +19.2% | 634.0 MB/s (611–642) | 509.6 MB/s (508–533) | +24.4% |
| `snell-v6` | 1722.5 MB/s (1716–1783) | 961.9 MB/s (941–1003) | +79.1% | 2303.3 MB/s (2221–2386) | 1842.5 MB/s (1757–1932) | +25.0% |
| `vmess` | 1440.5 MB/s (1267–1511) | N/A | N/A | 1967.0 MB/s (1886–2140) | N/A | N/A |
| `anytls` | 1321.5 MB/s (873–1715) | N/A | N/A | 1784.0 MB/s (1553–1987) | N/A | N/A |
| `tuic` | 477.6 MB/s (407–531) | N/A | N/A | 513.7 MB/s (503–520) | N/A | N/A |
| `naive` | 1355.1 MB/s (1038–1402) | N/A | N/A | 1299.7 MB/s (1222–1435) | N/A | N/A |
| `http` | 3561.9 MB/s (3346–4050) | N/A | N/A | 4702.2 MB/s (4322–4722) | N/A | N/A |
| `socks` | 3573.1 MB/s (3476–3831) | N/A | N/A | 4678.2 MB/s (4458–5062) | N/A | N/A |
| `shadowtls` | 718.3 MB/s (673–802) | N/A | N/A | 962.8 MB/s (933–977) | N/A | N/A |
| `shadowtls-ss2022` | 691.6 MB/s (663–736) | N/A | N/A | 960.4 MB/s (923–990) | N/A | N/A |
| `shadowtls-snell-v6` | 674.4 MB/s (640–702) | N/A | N/A | 888.6 MB/s (878–914) | N/A | N/A |
| `shadowtls-vless-plain` | 644.3 MB/s (621–695) | N/A | N/A | 962.7 MB/s (924–1020) | N/A | N/A |
| `shadowtls-vmess` | 695.3 MB/s (662–721) | N/A | N/A | 912.2 MB/s (895–955) | N/A | N/A |
| `shadowtls-trojan` | 694.5 MB/s (675–768) | N/A | N/A | 918.5 MB/s (894–962) | N/A | N/A |
| `trusttunnel-h2` | 1304.7 MB/s (1235–1365) | N/A | N/A | 1848.0 MB/s (1798–2005) | N/A | N/A |
| `trusttunnel-h3` | 523.1 MB/s (441–559) | N/A | N/A | 883.7 MB/s (848–891) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1304.7 MB/s (1235–1365) | 569.4 MB/s (530–624) | +129.1% | 1848.0 MB/s (1798–2005) | 716.5 MB/s (704–722) | +157.9% | 3.03 / 3.35 ms | 0.625 / 2.594 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2145.8 MB/s (1928–2200) | 1455.9 MB/s (1300–1648) | +47.4% | 2554.1 MB/s (2134–2648) | 2232.7 MB/s (2180–2268) | +14.4% | 2.99 / 3.32 ms |
| `ss-chacha20` | 1120.8 MB/s (988–1156) | 900.5 MB/s (781–922) | +24.5% | 1362.3 MB/s (1227–1411) | 1282.4 MB/s (1203–1315) | +6.2% | 3.03 / 3.42 ms |
| `ss-2022` | 2025.2 MB/s (1961–2227) | 1825.6 MB/s (1817–1932) | +10.9% | 2666.5 MB/s (2606–2733) | 2615.8 MB/s (2283–2680) | +1.9% | 3.22 / 3.46 ms |
| `ss-2022-multi` | 2142.4 MB/s (1923–2256) | 1847.4 MB/s (1811–1979) | +16.0% | 2541.4 MB/s (2462–2748) | 2490.8 MB/s (2361–2678) | +2.0% | 3.21 / 3.23 ms |
| `vless-plain` | 3943.0 MB/s (3282–3969) | 2032.6 MB/s (1977–2047) | +94.0% | 4931.3 MB/s (4540–5141) | 3456.7 MB/s (3203–3561) | +42.7% | 3.74 / 3.17 ms |
| `vless-tls-vision` | 1883.9 MB/s (1796–2011) | 1397.9 MB/s (1314–1530) | +34.8% | 2322.1 MB/s (2141–2331) | 2137.9 MB/s (1996–2175) | +8.6% | 9.27 / 7.04 ms |
| `vless-reality-vision` | 1922.4 MB/s (1727–2029) | N/A | N/A | 2332.7 MB/s (2170–2397) | N/A | N/A | 9.00 / N/A ms |
| `trojan-tls` | 2002.2 MB/s (1882–2113) | 1742.3 MB/s (1639–1860) | +14.9% | 2536.2 MB/s (2467–2570) | 2276.2 MB/s (2220–2318) | +11.4% | 4.48 / 7.10 ms |
| `hysteria2` | 545.6 MB/s (408–620) | 641.5 MB/s (559–664) | -14.9% | 634.0 MB/s (611–642) | 615.6 MB/s (603–628) | +3.0% | 3.40 / 3.27 ms |
| `snell-v6` | 1722.5 MB/s (1716–1783) | 1313.2 MB/s (1287–1454) | +31.2% | 2303.3 MB/s (2221–2386) | 2024.7 MB/s (1961–2105) | +13.8% | 3.47 / 3.37 ms |
| `vmess` | 1440.5 MB/s (1267–1511) | N/A | N/A | 1967.0 MB/s (1886–2140) | N/A | N/A | 3.72 / N/A ms |
| `anytls` | 1321.5 MB/s (873–1715) | N/A | N/A | 1784.0 MB/s (1553–1987) | N/A | N/A | 3.24 / N/A ms |
| `tuic` | 477.6 MB/s (407–531) | N/A | N/A | 513.7 MB/s (503–520) | N/A | N/A | 3.17 / N/A ms |
| `naive` | 1355.1 MB/s (1038–1402) | N/A | N/A | 1299.7 MB/s (1222–1435) | N/A | N/A | 3.54 / N/A ms |
| `http` | 3561.9 MB/s (3346–4050) | N/A | N/A | 4702.2 MB/s (4322–4722) | N/A | N/A | 3.04 / N/A ms |
| `socks` | 3573.1 MB/s (3476–3831) | N/A | N/A | 4678.2 MB/s (4458–5062) | N/A | N/A | 3.49 / N/A ms |
| `shadowtls` | 718.3 MB/s (673–802) | N/A | N/A | 962.8 MB/s (933–977) | N/A | N/A | 20.87 / N/A ms |
| `shadowtls-ss2022` | 691.6 MB/s (663–736) | N/A | N/A | 960.4 MB/s (923–990) | N/A | N/A | 24.21 / N/A ms |
| `shadowtls-snell-v6` | 674.4 MB/s (640–702) | N/A | N/A | 888.6 MB/s (878–914) | N/A | N/A | 22.46 / N/A ms |
| `shadowtls-vless-plain` | 644.3 MB/s (621–695) | N/A | N/A | 962.7 MB/s (924–1020) | N/A | N/A | 22.13 / N/A ms |
| `shadowtls-vmess` | 695.3 MB/s (662–721) | N/A | N/A | 912.2 MB/s (895–955) | N/A | N/A | 21.45 / N/A ms |
| `shadowtls-trojan` | 694.5 MB/s (675–768) | N/A | N/A | 918.5 MB/s (894–962) | N/A | N/A | 25.66 / N/A ms |
| `trusttunnel-h2` | 1304.7 MB/s (1235–1365) | N/A | N/A | 1848.0 MB/s (1798–2005) | N/A | N/A | 3.03 / N/A ms |
| `trusttunnel-h3` | 523.1 MB/s (441–559) | N/A | N/A | 883.7 MB/s (848–891) | N/A | N/A | 3.59 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2145.8 MB/s (1928–2200) | 933.6 MB/s (736–1033) | +129.8% | 2554.1 MB/s (2134–2648) | 1709.8 MB/s (1616–1842) | +49.4% | 2.99 / 3.39 ms |
| `ss-chacha20` | 1120.8 MB/s (988–1156) | 634.9 MB/s (610–697) | +76.5% | 1362.3 MB/s (1227–1411) | 1150.3 MB/s (1132–1173) | +18.4% | 3.03 / 3.94 ms |
| `ss-2022` | 2025.2 MB/s (1961–2227) | 1481.4 MB/s (1321–1718) | +36.7% | 2666.5 MB/s (2606–2733) | 2186.6 MB/s (2106–2386) | +21.9% | 3.22 / 3.64 ms |
| `ss-2022-multi` | 2142.4 MB/s (1923–2256) | 1672.2 MB/s (1411–1782) | +28.1% | 2541.4 MB/s (2462–2748) | 1938.9 MB/s (1768–2089) | +31.1% | 3.21 / 3.32 ms |
| `vless-plain` | 3943.0 MB/s (3282–3969) | 3606.3 MB/s (3089–3714) | +9.3% | 4931.3 MB/s (4540–5141) | 4598.5 MB/s (4515–4719) | +7.2% | 3.74 / 3.24 ms |
| `vless-tls-vision` | 1883.9 MB/s (1796–2011) | 944.0 MB/s (794–1022) | +99.6% | 2322.1 MB/s (2141–2331) | 1656.5 MB/s (1494–1763) | +40.2% | 9.27 / 10.78 ms |
| `vless-reality-vision` | 1922.4 MB/s (1727–2029) | 910.9 MB/s (779–978) | +111.0% | 2332.7 MB/s (2170–2397) | 1678.8 MB/s (1509–1735) | +39.0% | 9.00 / 13.87 ms |
| `trojan-tls` | 2002.2 MB/s (1882–2113) | 1022.0 MB/s (915–1045) | +95.9% | 2536.2 MB/s (2467–2570) | 1695.8 MB/s (1668–1747) | +49.6% | 4.48 / 9.47 ms |
| `hysteria2` | 545.6 MB/s (408–620) | 467.7 MB/s (422–473) | +16.7% | 634.0 MB/s (611–642) | 428.1 MB/s (412–444) | +48.1% | 3.40 / 3.42 ms |
| `snell-v6` | 1722.5 MB/s (1716–1783) | 810.1 MB/s (711–925) | +112.6% | 2303.3 MB/s (2221–2386) | 1515.8 MB/s (1432–1684) | +52.0% | 3.47 / 3.98 ms |
| `vmess` | 1440.5 MB/s (1267–1511) | 915.8 MB/s (714–932) | +57.3% | 1967.0 MB/s (1886–2140) | 1630.7 MB/s (1491–1663) | +20.6% | 3.72 / 3.57 ms |
| `anytls` | 1321.5 MB/s (873–1715) | 1332.6 MB/s (1055–1388) | -0.8% | 1784.0 MB/s (1553–1987) | 1852.9 MB/s (1730–1864) | -3.7% | 3.24 / 5.34 ms |
| `tuic` | 477.6 MB/s (407–531) | 374.6 MB/s (347–398) | +27.5% | 513.7 MB/s (503–520) | 389.0 MB/s (382–392) | +32.0% | 3.17 / 3.92 ms |
| `naive` | 1355.1 MB/s (1038–1402) | 844.2 MB/s (727–898) | +60.5% | 1299.7 MB/s (1222–1435) | 866.3 MB/s (794–902) | +50.0% | 3.54 / 4.54 ms |
| `http` | 3561.9 MB/s (3346–4050) | 3786.3 MB/s (3651–3889) | -5.9% | 4702.2 MB/s (4322–4722) | 4798.0 MB/s (3528–5056) | -2.0% | 3.04 / 3.60 ms |
| `socks` | 3573.1 MB/s (3476–3831) | 1274.4 MB/s (1232–1471) | +180.4% | 4678.2 MB/s (4458–5062) | 4077.8 MB/s (3360–4257) | +14.7% | 3.49 / 4.30 ms |
| `shadowtls` | 718.3 MB/s (673–802) | 522.1 MB/s (489–529) | +37.6% | 962.8 MB/s (933–977) | 820.1 MB/s (762–829) | +17.4% | 20.87 / 21.22 ms |
| `shadowtls-ss2022` | 691.6 MB/s (663–736) | 624.7 MB/s (622–637) | +10.7% | 960.4 MB/s (923–990) | 885.4 MB/s (839–894) | +8.5% | 24.21 / 20.55 ms |
| `shadowtls-snell-v6` | 674.4 MB/s (640–702) | 500.1 MB/s (452–546) | +34.9% | 888.6 MB/s (878–914) | 760.9 MB/s (726–769) | +16.8% | 22.46 / 25.93 ms |
| `shadowtls-vless-plain` | 644.3 MB/s (621–695) | 609.6 MB/s (566–632) | +5.7% | 962.7 MB/s (924–1020) | 914.2 MB/s (864–921) | +5.3% | 22.13 / 20.05 ms |
| `shadowtls-vmess` | 695.3 MB/s (662–721) | 512.8 MB/s (488–540) | +35.6% | 912.2 MB/s (895–955) | 802.0 MB/s (759–809) | +13.7% | 21.45 / 23.08 ms |
| `shadowtls-trojan` | 694.5 MB/s (675–768) | 499.6 MB/s (496–526) | +39.0% | 918.5 MB/s (894–962) | 768.4 MB/s (749–771) | +19.5% | 25.66 / 27.36 ms |
| `trusttunnel-h2` | 1304.7 MB/s (1235–1365) | N/A | N/A | 1848.0 MB/s (1798–2005) | N/A | N/A | 3.03 / N/A ms |
| `trusttunnel-h3` | 523.1 MB/s (441–559) | N/A | N/A | 883.7 MB/s (848–891) | N/A | N/A | 3.59 / N/A ms |
