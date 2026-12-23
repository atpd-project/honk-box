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
| `ss-aes256` | **2281.3 MB/s (2035–2501)** | 859.9 MB/s (794–984) | +165.3% | **2620.4 MB/s (2606–2945)** | 1566.9 MB/s (1511–1587) | +67.2% | 2.98 / 4.40 ms |
| `ss-chacha20` | **1187.6 MB/s (912–1235)** | 651.8 MB/s (598–749) | +82.2% | **1479.0 MB/s (1371–1557)** | 1132.0 MB/s (1082–1160) | +30.7% | 3.16 / 4.12 ms |
| `ss-2022` | **2426.9 MB/s (2067–2596)** | 1432.7 MB/s (1357–1518) | +69.4% | **3226.1 MB/s (2988–3323)** | 2135.8 MB/s (1968–2283) | +51.0% | 3.01 / 4.03 ms |
| `ss-2022-multi` | **2354.2 MB/s (2261–2570)** | 1727.7 MB/s (1442–1747) | +36.3% | **3080.8 MB/s (2995–3196)** | 2119.4 MB/s (1964–2184) | +45.4% | 2.98 / 4.84 ms |
| `vless-plain` | **3852.3 MB/s (3634–3916)** | 2716.3 MB/s (2583–3253) | +41.8% | **5621.3 MB/s (5197–5973)** | 4004.0 MB/s (3603–4469) | +40.4% | 2.94 / 4.50 ms |
| `vless-tls-vision` | **2160.7 MB/s (2022–2467)** | 989.4 MB/s (960–1024) | +118.4% | **2937.2 MB/s (2694–3033)** | 1524.3 MB/s (1470–1655) | +92.7% | 8.09 / 14.40 ms |
| `vless-reality-vision` | **2121.3 MB/s (1918–2230)** | 859.0 MB/s (803–983) | +147.0% | **2650.6 MB/s (2496–2712)** | 1418.2 MB/s (1403–1484) | +86.9% | 6.25 / 31.05 ms |
| `trojan-tls` | **2134.6 MB/s (2030–2341)** | 993.9 MB/s (809–1193) | +114.8% | **2785.0 MB/s (2731–2879)** | 1562.6 MB/s (1515–1643) | +78.2% | 6.71 / 14.57 ms |
| `hysteria2` | **669.5 MB/s (540–727)** | 469.5 MB/s (435–492) | +42.6% | **671.6 MB/s (653–694)** | 424.1 MB/s (412–436) | +58.4% | 3.09 / 4.49 ms |
| `snell-v6` | **1888.4 MB/s (1841–1936)** | 765.8 MB/s (713–852) | +146.6% | **2619.4 MB/s (2492–2654)** | 1275.3 MB/s (1206–1429) | +105.4% | 3.24 / 4.51 ms |
| `vmess` | **1450.9 MB/s (1430–1615)** | 910.1 MB/s (892–938) | +59.4% | **2241.2 MB/s (2097–2316)** | 1530.9 MB/s (1442–1616) | +46.4% | 2.61 / 5.66 ms |
| `anytls` | **1428.3 MB/s (1119–1810)** | 1183.0 MB/s (956–1294) | +20.7% | **2308.1 MB/s (2038–2406)** | 1789.1 MB/s (1696–1807) | +29.0% | 2.57 / 7.42 ms |
| `tuic` | **514.7 MB/s (427–529)** | 478.9 MB/s (464–485) | +7.5% | **562.4 MB/s (530–576)** | 437.6 MB/s (420–471) | +28.5% | 3.09 / 3.46 ms |
| `naive` | **1438.7 MB/s (1220–1551)** | 667.9 MB/s (584–717) | +115.4% | **1506.8 MB/s (1433–1659)** | 809.8 MB/s (757–822) | +86.1% | 3.24 / 5.45 ms |
| `http` | **3813.2 MB/s (3437–4094)** | 3707.3 MB/s (3555–3826) | +2.9% | **5690.5 MB/s (4877–5932)** | 5231.0 MB/s (5096–5689) | +8.8% | 3.14 / 3.43 ms |
| `socks` | **4146.3 MB/s (3443–4463)** | 3744.2 MB/s (3505–4172) | +10.7% | **5349.3 MB/s (4824–5832)** | 5344.4 MB/s (5067–5637) | +0.1% | 3.12 / 3.92 ms |
| `shadowtls` | **726.6 MB/s (720–822)** | 443.0 MB/s (406–488) | +64.0% | **1053.1 MB/s (1013–1062)** | 714.9 MB/s (665–748) | +47.3% | 18.67 / 25.30 ms |
| `shadowtls-ss2022` | **706.7 MB/s (699–712)** | 577.6 MB/s (502–606) | +22.4% | **1019.3 MB/s (982–1026)** | 894.2 MB/s (848–905) | +14.0% | 20.15 / 25.55 ms |
| `shadowtls-snell-v6` | **699.3 MB/s (687–794)** | 460.8 MB/s (445–505) | +51.8% | **991.6 MB/s (955–995)** | 762.9 MB/s (727–782) | +30.0% | 22.51 / 24.21 ms |
| `shadowtls-vless-plain` | **728.5 MB/s (716–767)** | 597.6 MB/s (589–672) | +21.9% | **1104.9 MB/s (1063–1141)** | 1010.9 MB/s (986–1058) | +9.3% | 20.15 / 25.28 ms |
| `shadowtls-vmess` | **737.1 MB/s (713–802)** | 455.7 MB/s (447–473) | +61.7% | **1007.1 MB/s (984–1016)** | 734.8 MB/s (728–758) | +37.0% | 20.91 / 25.27 ms |
| `shadowtls-trojan` | **773.5 MB/s (696–858)** | 525.1 MB/s (469–533) | +47.3% | **1040.0 MB/s (1013–1057)** | 765.6 MB/s (742–804) | +35.8% | 23.51 / 33.81 ms |
| `trusttunnel-h2` | **1492.2 MB/s (1260–1560)** | - | - | **2113.9 MB/s (2068–2253)** | - | - | 3.41 / - ms |
| `trusttunnel-h3` | **571.7 MB/s (470–600)** | - | - | **961.7 MB/s (900–1016)** | - | - | 3.15 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2281.3 MB/s (2035–2501) | 1210.6 MB/s (1121–1420) | +88.4% | 2620.4 MB/s (2606–2945) | 2256.4 MB/s (2200–2416) | +16.1% |
| `ss-chacha20` | 1187.6 MB/s (912–1235) | 917.6 MB/s (743–926) | +29.4% | 1479.0 MB/s (1371–1557) | 1328.7 MB/s (1293–1420) | +11.3% |
| `ss-2022` | 2426.9 MB/s (2067–2596) | 1481.1 MB/s (1456–1724) | +63.9% | 3226.1 MB/s (2988–3323) | 2647.2 MB/s (2534–2856) | +21.9% |
| `ss-2022-multi` | 2354.2 MB/s (2261–2570) | N/A | N/A | 3080.8 MB/s (2995–3196) | N/A | N/A |
| `vless-plain` | 3852.3 MB/s (3634–3916) | 3221.0 MB/s (2609–3694) | +19.6% | 5621.3 MB/s (5197–5973) | 4659.3 MB/s (4437–5096) | +20.6% |
| `vless-tls-vision` | 2160.7 MB/s (2022–2467) | 1550.1 MB/s (1502–1557) | +39.4% | 2937.2 MB/s (2694–3033) | 2543.9 MB/s (2406–2654) | +15.5% |
| `vless-reality-vision` | 2121.3 MB/s (1918–2230) | 1464.3 MB/s (1225–1544) | +44.9% | 2650.6 MB/s (2496–2712) | 2129.3 MB/s (2068–2218) | +24.5% |
| `trojan-tls` | 2134.6 MB/s (2030–2341) | 1472.7 MB/s (1405–1563) | +44.9% | 2785.0 MB/s (2731–2879) | 2528.1 MB/s (2376–2659) | +10.2% |
| `hysteria2` | 669.5 MB/s (540–727) | 484.2 MB/s (412–508) | +38.3% | 671.6 MB/s (653–694) | 571.6 MB/s (561–583) | +17.5% |
| `snell-v6` | 1888.4 MB/s (1841–1936) | 1018.2 MB/s (947–1127) | +85.5% | 2619.4 MB/s (2492–2654) | 2126.3 MB/s (2057–2204) | +23.2% |
| `vmess` | 1450.9 MB/s (1430–1615) | N/A | N/A | 2241.2 MB/s (2097–2316) | N/A | N/A |
| `anytls` | 1428.3 MB/s (1119–1810) | N/A | N/A | 2308.1 MB/s (2038–2406) | N/A | N/A |
| `tuic` | 514.7 MB/s (427–529) | N/A | N/A | 562.4 MB/s (530–576) | N/A | N/A |
| `naive` | 1438.7 MB/s (1220–1551) | N/A | N/A | 1506.8 MB/s (1433–1659) | N/A | N/A |
| `http` | 3813.2 MB/s (3437–4094) | N/A | N/A | 5690.5 MB/s (4877–5932) | N/A | N/A |
| `socks` | 4146.3 MB/s (3443–4463) | N/A | N/A | 5349.3 MB/s (4824–5832) | N/A | N/A |
| `shadowtls` | 726.6 MB/s (720–822) | N/A | N/A | 1053.1 MB/s (1013–1062) | N/A | N/A |
| `shadowtls-ss2022` | 706.7 MB/s (699–712) | N/A | N/A | 1019.3 MB/s (982–1026) | N/A | N/A |
| `shadowtls-snell-v6` | 699.3 MB/s (687–794) | N/A | N/A | 991.6 MB/s (955–995) | N/A | N/A |
| `shadowtls-vless-plain` | 728.5 MB/s (716–767) | N/A | N/A | 1104.9 MB/s (1063–1141) | N/A | N/A |
| `shadowtls-vmess` | 737.1 MB/s (713–802) | N/A | N/A | 1007.1 MB/s (984–1016) | N/A | N/A |
| `shadowtls-trojan` | 773.5 MB/s (696–858) | N/A | N/A | 1040.0 MB/s (1013–1057) | N/A | N/A |
| `trusttunnel-h2` | 1492.2 MB/s (1260–1560) | N/A | N/A | 2113.9 MB/s (2068–2253) | N/A | N/A |
| `trusttunnel-h3` | 571.7 MB/s (470–600) | N/A | N/A | 961.7 MB/s (900–1016) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1492.2 MB/s (1260–1560) | 624.8 MB/s (602–650) | +138.8% | 2113.9 MB/s (2068–2253) | 764.9 MB/s (698–789) | +176.4% | 3.41 / 3.72 ms | 0.562 / 2.500 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2281.3 MB/s (2035–2501) | 1609.3 MB/s (1451–1766) | +41.8% | 2620.4 MB/s (2606–2945) | 2545.5 MB/s (2523–2608) | +2.9% | 2.98 / 3.32 ms |
| `ss-chacha20` | 1187.6 MB/s (912–1235) | 980.5 MB/s (924–1054) | +21.1% | 1479.0 MB/s (1371–1557) | 1491.2 MB/s (1311–1509) | -0.8% | 3.16 / 2.80 ms |
| `ss-2022` | 2426.9 MB/s (2067–2596) | 1987.6 MB/s (1904–2025) | +22.1% | 3226.1 MB/s (2988–3323) | 2924.4 MB/s (2862–3068) | +10.3% | 3.01 / 3.56 ms |
| `ss-2022-multi` | 2354.2 MB/s (2261–2570) | 2061.3 MB/s (1908–2244) | +14.2% | 3080.8 MB/s (2995–3196) | 3039.9 MB/s (2839–3082) | +1.3% | 2.98 / 3.67 ms |
| `vless-plain` | 3852.3 MB/s (3634–3916) | 2252.7 MB/s (1993–2461) | +71.0% | 5621.3 MB/s (5197–5973) | 3725.3 MB/s (3448–3934) | +50.9% | 2.94 / 3.17 ms |
| `vless-tls-vision` | 2160.7 MB/s (2022–2467) | 1606.2 MB/s (1503–1703) | +34.5% | 2937.2 MB/s (2694–3033) | 2421.8 MB/s (2391–2561) | +21.3% | 8.09 / 5.78 ms |
| `vless-reality-vision` | 2121.3 MB/s (1918–2230) | N/A | N/A | 2650.6 MB/s (2496–2712) | N/A | N/A | 6.25 / N/A ms |
| `trojan-tls` | 2134.6 MB/s (2030–2341) | 1929.9 MB/s (1672–2142) | +10.6% | 2785.0 MB/s (2731–2879) | 2546.0 MB/s (2307–2588) | +9.4% | 6.71 / 6.08 ms |
| `hysteria2` | 669.5 MB/s (540–727) | 667.4 MB/s (548–697) | +0.3% | 671.6 MB/s (653–694) | 686.9 MB/s (668–716) | -2.2% | 3.09 / 2.82 ms |
| `snell-v6` | 1888.4 MB/s (1841–1936) | 1639.8 MB/s (1461–1730) | +15.2% | 2619.4 MB/s (2492–2654) | 2263.5 MB/s (2109–2451) | +15.7% | 3.24 / 3.12 ms |
| `vmess` | 1450.9 MB/s (1430–1615) | N/A | N/A | 2241.2 MB/s (2097–2316) | N/A | N/A | 2.61 / N/A ms |
| `anytls` | 1428.3 MB/s (1119–1810) | N/A | N/A | 2308.1 MB/s (2038–2406) | N/A | N/A | 2.57 / N/A ms |
| `tuic` | 514.7 MB/s (427–529) | N/A | N/A | 562.4 MB/s (530–576) | N/A | N/A | 3.09 / N/A ms |
| `naive` | 1438.7 MB/s (1220–1551) | N/A | N/A | 1506.8 MB/s (1433–1659) | N/A | N/A | 3.24 / N/A ms |
| `http` | 3813.2 MB/s (3437–4094) | N/A | N/A | 5690.5 MB/s (4877–5932) | N/A | N/A | 3.14 / N/A ms |
| `socks` | 4146.3 MB/s (3443–4463) | N/A | N/A | 5349.3 MB/s (4824–5832) | N/A | N/A | 3.12 / N/A ms |
| `shadowtls` | 726.6 MB/s (720–822) | N/A | N/A | 1053.1 MB/s (1013–1062) | N/A | N/A | 18.67 / N/A ms |
| `shadowtls-ss2022` | 706.7 MB/s (699–712) | N/A | N/A | 1019.3 MB/s (982–1026) | N/A | N/A | 20.15 / N/A ms |
| `shadowtls-snell-v6` | 699.3 MB/s (687–794) | N/A | N/A | 991.6 MB/s (955–995) | N/A | N/A | 22.51 / N/A ms |
| `shadowtls-vless-plain` | 728.5 MB/s (716–767) | N/A | N/A | 1104.9 MB/s (1063–1141) | N/A | N/A | 20.15 / N/A ms |
| `shadowtls-vmess` | 737.1 MB/s (713–802) | N/A | N/A | 1007.1 MB/s (984–1016) | N/A | N/A | 20.91 / N/A ms |
| `shadowtls-trojan` | 773.5 MB/s (696–858) | N/A | N/A | 1040.0 MB/s (1013–1057) | N/A | N/A | 23.51 / N/A ms |
| `trusttunnel-h2` | 1492.2 MB/s (1260–1560) | N/A | N/A | 2113.9 MB/s (2068–2253) | N/A | N/A | 3.41 / N/A ms |
| `trusttunnel-h3` | 571.7 MB/s (470–600) | N/A | N/A | 961.7 MB/s (900–1016) | N/A | N/A | 3.15 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 2281.3 MB/s (2035–2501) | 991.7 MB/s (865–1048) | +130.0% | 2620.4 MB/s (2606–2945) | 1757.9 MB/s (1700–1945) | +49.1% | 2.98 / 3.63 ms |
| `ss-chacha20` | 1187.6 MB/s (912–1235) | 718.1 MB/s (612–811) | +65.4% | 1479.0 MB/s (1371–1557) | 1221.4 MB/s (1130–1260) | +21.1% | 3.16 / 3.78 ms |
| `ss-2022` | 2426.9 MB/s (2067–2596) | 1503.8 MB/s (1370–1905) | +61.4% | 3226.1 MB/s (2988–3323) | 2508.5 MB/s (2182–2636) | +28.6% | 3.01 / 3.83 ms |
| `ss-2022-multi` | 2354.2 MB/s (2261–2570) | 1599.1 MB/s (1436–1774) | +47.2% | 3080.8 MB/s (2995–3196) | 2500.5 MB/s (2480–2537) | +23.2% | 2.98 / 3.48 ms |
| `vless-plain` | 3852.3 MB/s (3634–3916) | 3775.9 MB/s (3397–3969) | +2.0% | 5621.3 MB/s (5197–5973) | 5311.8 MB/s (5210–5467) | +5.8% | 2.94 / 3.51 ms |
| `vless-tls-vision` | 2160.7 MB/s (2022–2467) | 989.5 MB/s (894–1012) | +118.4% | 2937.2 MB/s (2694–3033) | 1840.6 MB/s (1746–1973) | +59.6% | 8.09 / 5.93 ms |
| `vless-reality-vision` | 2121.3 MB/s (1918–2230) | 863.2 MB/s (796–1030) | +145.8% | 2650.6 MB/s (2496–2712) | 1826.1 MB/s (1691–1939) | +45.1% | 6.25 / 11.24 ms |
| `trojan-tls` | 2134.6 MB/s (2030–2341) | 928.1 MB/s (868–1050) | +130.0% | 2785.0 MB/s (2731–2879) | 1790.5 MB/s (1558–1907) | +55.5% | 6.71 / 7.69 ms |
| `hysteria2` | 669.5 MB/s (540–727) | 488.1 MB/s (440–522) | +37.2% | 671.6 MB/s (653–694) | 461.9 MB/s (441–478) | +45.4% | 3.09 / 3.34 ms |
| `snell-v6` | 1888.4 MB/s (1841–1936) | 863.3 MB/s (753–937) | +118.7% | 2619.4 MB/s (2492–2654) | 1714.2 MB/s (1506–1776) | +52.8% | 3.24 / 4.70 ms |
| `vmess` | 1450.9 MB/s (1430–1615) | 968.3 MB/s (852–992) | +49.8% | 2241.2 MB/s (2097–2316) | 1781.4 MB/s (1617–1922) | +25.8% | 2.61 / 3.63 ms |
| `anytls` | 1428.3 MB/s (1119–1810) | 1438.1 MB/s (1083–1494) | -0.7% | 2308.1 MB/s (2038–2406) | 1914.5 MB/s (1752–2078) | +20.6% | 2.57 / 4.25 ms |
| `tuic` | 514.7 MB/s (427–529) | 368.7 MB/s (350–385) | +39.6% | 562.4 MB/s (530–576) | 404.6 MB/s (403–415) | +39.0% | 3.09 / 3.69 ms |
| `naive` | 1438.7 MB/s (1220–1551) | 775.8 MB/s (729–878) | +85.4% | 1506.8 MB/s (1433–1659) | 957.1 MB/s (864–1007) | +57.4% | 3.24 / 4.45 ms |
| `http` | 3813.2 MB/s (3437–4094) | 3896.6 MB/s (3772–4282) | -2.1% | 5690.5 MB/s (4877–5932) | 5231.3 MB/s (5029–5382) | +8.8% | 3.14 / 3.74 ms |
| `socks` | 4146.3 MB/s (3443–4463) | 1248.4 MB/s (1189–1560) | +232.1% | 5349.3 MB/s (4824–5832) | 3297.3 MB/s (2103–5055) | +62.2% | 3.12 / 3.79 ms |
| `shadowtls` | 726.6 MB/s (720–822) | 548.5 MB/s (515–562) | +32.5% | 1053.1 MB/s (1013–1062) | 868.2 MB/s (855–894) | +21.3% | 18.67 / 21.69 ms |
| `shadowtls-ss2022` | 706.7 MB/s (699–712) | 677.5 MB/s (628–716) | +4.3% | 1019.3 MB/s (982–1026) | 920.8 MB/s (879–964) | +10.7% | 20.15 / 20.22 ms |
| `shadowtls-snell-v6` | 699.3 MB/s (687–794) | 522.2 MB/s (497–531) | +33.9% | 991.6 MB/s (955–995) | 839.8 MB/s (826–880) | +18.1% | 22.51 / 24.02 ms |
| `shadowtls-vless-plain` | 728.5 MB/s (716–767) | 640.3 MB/s (564–659) | +13.8% | 1104.9 MB/s (1063–1141) | 997.8 MB/s (961–1047) | +10.7% | 20.15 / 23.47 ms |
| `shadowtls-vmess` | 737.1 MB/s (713–802) | 555.2 MB/s (490–569) | +32.8% | 1007.1 MB/s (984–1016) | 810.5 MB/s (802–820) | +24.3% | 20.91 / 22.97 ms |
| `shadowtls-trojan` | 773.5 MB/s (696–858) | 508.5 MB/s (487–533) | +52.1% | 1040.0 MB/s (1013–1057) | 821.3 MB/s (817–866) | +26.6% | 23.51 / 30.19 ms |
| `trusttunnel-h2` | 1492.2 MB/s (1260–1560) | N/A | N/A | 2113.9 MB/s (2068–2253) | N/A | N/A | 3.41 / N/A ms |
| `trusttunnel-h3` | 571.7 MB/s (470–600) | N/A | N/A | 961.7 MB/s (900–1016) | N/A | N/A | 3.15 / N/A ms |
