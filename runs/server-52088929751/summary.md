## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **1490.3 MB/s (1447–1599)** | 411.8 MB/s (400–414) | +261.9% | **1724.7 MB/s (1449–1745)** | 803.2 MB/s (697–822) | +114.7% | 4.67 / 4.81 ms |
| `ss-chacha20` | **979.0 MB/s (747–1020)** | 414.2 MB/s (382–420) | +136.3% | **1180.6 MB/s (1084–1309)** | 705.6 MB/s (663–737) | +67.3% | 4.54 / 6.34 ms |
| `ss-2022` | **1510.1 MB/s (1363–1751)** | 953.5 MB/s (847–1055) | +58.4% | **1954.6 MB/s (1873–2036)** | 1315.7 MB/s (1233–1422) | +48.6% | 4.74 / 7.04 ms |
| `ss-2022-multi` | **1523.0 MB/s (1313–1763)** | 917.1 MB/s (890–961) | +66.1% | **1887.4 MB/s (1735–2008)** | 1305.9 MB/s (1249–1353) | +44.5% | 4.54 / 6.37 ms |
| `vless-plain` | **3044.6 MB/s (2642–3325)** | 2057.1 MB/s (1961–2144) | +48.0% | **3587.9 MB/s (3504–3850)** | 2812.5 MB/s (2552–3005) | +27.6% | 5.10 / 5.77 ms |
| `vless-tls-vision` | **1344.6 MB/s (1192–1513)** | 519.0 MB/s (472–535) | +159.1% | **1845.4 MB/s (1800–1912)** | 841.4 MB/s (800–874) | +119.3% | 9.59 / 19.79 ms |
| `vless-reality-vision` | **1282.7 MB/s (1186–1299)** | 499.9 MB/s (462–554) | +156.6% | **1720.0 MB/s (1631–1817)** | 819.4 MB/s (785–881) | +109.9% | 9.98 / 36.73 ms |
| `trojan-tls` | **1421.4 MB/s (1249–1474)** | 518.4 MB/s (488–557) | +174.2% | **1900.5 MB/s (1793–1983)** | 926.6 MB/s (883–937) | +105.1% | 12.07 / 20.59 ms |
| `hysteria2` | **325.8 MB/s (302–349)** | 281.8 MB/s (268–287) | +15.6% | **333.4 MB/s (327–338)** | 278.1 MB/s (263–285) | +19.9% | 4.51 / 6.34 ms |
| `snell-v6` | **1134.4 MB/s (1109–1183)** | 356.4 MB/s (330–397) | +218.3% | **1767.3 MB/s (1706–1781)** | 722.5 MB/s (678–764) | +144.6% | 4.74 / 6.34 ms |
| `vmess` | **842.8 MB/s (774–1037)** | 512.3 MB/s (455–519) | +64.5% | **1399.7 MB/s (1359–1464)** | 829.2 MB/s (806–833) | +68.8% | 4.75 / 7.87 ms |
| `anytls` | **1049.1 MB/s (721–1230)** | 532.7 MB/s (483–575) | +96.9% | **1488.3 MB/s (1373–1576)** | 938.4 MB/s (921–1036) | +58.6% | 4.48 / 10.10 ms |
| `tuic` | **276.4 MB/s (257–298)** | 275.2 MB/s (265–287) | +0.4% | **316.9 MB/s (307–323)** | 288.0 MB/s (284–299) | +10.0% | 3.99 / 4.72 ms |
| `naive` | **839.7 MB/s (733–937)** | 299.5 MB/s (267–339) | +180.4% | **990.6 MB/s (902–1054)** | 373.3 MB/s (363–388) | +165.4% | 4.56 / 12.94 ms |
| `http` | **3380.0 MB/s (3119–3494)** | 3132.5 MB/s (3003–3241) | +7.9% | **3499.1 MB/s (3179–3742)** | 3504.6 MB/s (3236–3560) | -0.2% | 4.79 / 5.23 ms |
| `socks` | **3026.2 MB/s (2729–3166)** | 2905.6 MB/s (2652–3248) | +4.1% | **3808.6 MB/s (3726–4011)** | 3402.1 MB/s (3268–3592) | +11.9% | 5.10 / 8.12 ms |
| `shadowtls` | **555.7 MB/s (518–579)** | 269.7 MB/s (254–309) | +106.0% | **810.7 MB/s (781–833)** | 430.9 MB/s (417–468) | +88.1% | 28.25 / 33.17 ms |
| `shadowtls-ss2022` | **536.1 MB/s (508–567)** | 349.9 MB/s (338–356) | +53.2% | **811.6 MB/s (788–822)** | 618.0 MB/s (586–646) | +31.3% | 27.78 / 36.09 ms |
| `shadowtls-snell-v6` | **527.7 MB/s (475–546)** | 273.0 MB/s (259–297) | +93.3% | **765.5 MB/s (758–786)** | 510.5 MB/s (486–523) | +50.0% | 30.85 / 28.99 ms |
| `shadowtls-vless-plain` | **437.8 MB/s (434–443)** | 430.3 MB/s (390–482) | +1.7% | **755.0 MB/s (726–812)** | 752.3 MB/s (718–762) | +0.4% | 26.72 / 36.18 ms |
| `shadowtls-vmess` | **502.7 MB/s (480–553)** | 280.1 MB/s (258–311) | +79.4% | **748.1 MB/s (737–756)** | 446.6 MB/s (427–453) | +67.5% | 31.89 / 34.84 ms |
| `shadowtls-trojan` | **467.5 MB/s (419–549)** | 324.0 MB/s (315–337) | +44.3% | **627.6 MB/s (617–640)** | 538.5 MB/s (527–556) | +16.6% | 44.42 / 44.57 ms |
| `trusttunnel-h2` | **775.4 MB/s (763–846)** | - | - | **1256.8 MB/s (1172–1322)** | - | - | 4.20 / - ms |
| `trusttunnel-h3` | **317.3 MB/s (294–331)** | - | - | **585.3 MB/s (579–623)** | - | - | 4.52 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1490.3 MB/s (1447–1599) | 633.0 MB/s (558–778) | +135.5% | 1724.7 MB/s (1449–1745) | 1018.1 MB/s (945–1060) | +69.4% |
| `ss-chacha20` | 979.0 MB/s (747–1020) | 519.0 MB/s (491–561) | +88.6% | 1180.6 MB/s (1084–1309) | 836.2 MB/s (804–882) | +41.2% |
| `ss-2022` | 1510.1 MB/s (1363–1751) | 802.4 MB/s (772–963) | +88.2% | 1954.6 MB/s (1873–2036) | 1460.6 MB/s (1447–1689) | +33.8% |
| `ss-2022-multi` | 1523.0 MB/s (1313–1763) | N/A | N/A | 1887.4 MB/s (1735–2008) | N/A | N/A |
| `vless-plain` | 3044.6 MB/s (2642–3325) | 2101.9 MB/s (2036–2133) | +44.9% | 3587.9 MB/s (3504–3850) | 3006.7 MB/s (2910–3348) | +19.3% |
| `vless-tls-vision` | 1344.6 MB/s (1192–1513) | 803.5 MB/s (717–1065) | +67.3% | 1845.4 MB/s (1800–1912) | 1452.3 MB/s (1434–1512) | +27.1% |
| `vless-reality-vision` | 1282.7 MB/s (1186–1299) | 692.5 MB/s (647–901) | +85.2% | 1720.0 MB/s (1631–1817) | 1252.9 MB/s (1198–1291) | +37.3% |
| `trojan-tls` | 1421.4 MB/s (1249–1474) | 734.2 MB/s (720–959) | +93.6% | 1900.5 MB/s (1793–1983) | 1504.7 MB/s (1464–1586) | +26.3% |
| `hysteria2` | 325.8 MB/s (302–349) | 256.8 MB/s (241–271) | +26.9% | 333.4 MB/s (327–338) | 304.0 MB/s (300–311) | +9.7% |
| `snell-v6` | 1134.4 MB/s (1109–1183) | 734.5 MB/s (688–795) | +54.4% | 1767.3 MB/s (1706–1781) | 1347.9 MB/s (1324–1371) | +31.1% |
| `vmess` | 842.8 MB/s (774–1037) | N/A | N/A | 1399.7 MB/s (1359–1464) | N/A | N/A |
| `anytls` | 1049.1 MB/s (721–1230) | N/A | N/A | 1488.3 MB/s (1373–1576) | N/A | N/A |
| `tuic` | 276.4 MB/s (257–298) | N/A | N/A | 316.9 MB/s (307–323) | N/A | N/A |
| `naive` | 839.7 MB/s (733–937) | N/A | N/A | 990.6 MB/s (902–1054) | N/A | N/A |
| `http` | 3380.0 MB/s (3119–3494) | N/A | N/A | 3499.1 MB/s (3179–3742) | N/A | N/A |
| `socks` | 3026.2 MB/s (2729–3166) | N/A | N/A | 3808.6 MB/s (3726–4011) | N/A | N/A |
| `shadowtls` | 555.7 MB/s (518–579) | N/A | N/A | 810.7 MB/s (781–833) | N/A | N/A |
| `shadowtls-ss2022` | 536.1 MB/s (508–567) | N/A | N/A | 811.6 MB/s (788–822) | N/A | N/A |
| `shadowtls-snell-v6` | 527.7 MB/s (475–546) | N/A | N/A | 765.5 MB/s (758–786) | N/A | N/A |
| `shadowtls-vless-plain` | 437.8 MB/s (434–443) | N/A | N/A | 755.0 MB/s (726–812) | N/A | N/A |
| `shadowtls-vmess` | 502.7 MB/s (480–553) | N/A | N/A | 748.1 MB/s (737–756) | N/A | N/A |
| `shadowtls-trojan` | 467.5 MB/s (419–549) | N/A | N/A | 627.6 MB/s (617–640) | N/A | N/A |
| `trusttunnel-h2` | 775.4 MB/s (763–846) | N/A | N/A | 1256.8 MB/s (1172–1322) | N/A | N/A |
| `trusttunnel-h3` | 317.3 MB/s (294–331) | N/A | N/A | 585.3 MB/s (579–623) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 775.4 MB/s (763–846) | 309.3 MB/s (298–332) | +150.7% | 1256.8 MB/s (1172–1322) | 416.8 MB/s (397–421) | +201.5% | 4.20 / 5.37 ms | 0.906 / 4.750 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1490.3 MB/s (1447–1599) | 818.6 MB/s (760–841) | +82.1% | 1724.7 MB/s (1449–1745) | 1382.7 MB/s (1371–1460) | +24.7% | 4.67 / 4.32 ms |
| `ss-chacha20` | 979.0 MB/s (747–1020) | 740.8 MB/s (637–775) | +32.1% | 1180.6 MB/s (1084–1309) | 1110.9 MB/s (1066–1132) | +6.3% | 4.54 / 4.94 ms |
| `ss-2022` | 1510.1 MB/s (1363–1751) | 1101.0 MB/s (972–1120) | +37.2% | 1954.6 MB/s (1873–2036) | 1659.8 MB/s (1547–1738) | +17.8% | 4.74 / 4.76 ms |
| `ss-2022-multi` | 1523.0 MB/s (1313–1763) | 1101.9 MB/s (995–1114) | +38.2% | 1887.4 MB/s (1735–2008) | 1686.9 MB/s (1555–1734) | +11.9% | 4.54 / 4.97 ms |
| `vless-plain` | 3044.6 MB/s (2642–3325) | 1524.6 MB/s (1498–1569) | +99.7% | 3587.9 MB/s (3504–3850) | 2211.9 MB/s (1922–2501) | +62.2% | 5.10 / 4.24 ms |
| `vless-tls-vision` | 1344.6 MB/s (1192–1513) | 776.5 MB/s (699–868) | +73.2% | 1845.4 MB/s (1800–1912) | 1371.9 MB/s (1339–1421) | +34.5% | 9.59 / 9.03 ms |
| `vless-reality-vision` | 1282.7 MB/s (1186–1299) | N/A | N/A | 1720.0 MB/s (1631–1817) | N/A | N/A | 9.98 / N/A ms |
| `trojan-tls` | 1421.4 MB/s (1249–1474) | 989.0 MB/s (895–1031) | +43.7% | 1900.5 MB/s (1793–1983) | 1542.4 MB/s (1482–1584) | +23.2% | 12.07 / 8.57 ms |
| `hysteria2` | 325.8 MB/s (302–349) | 328.0 MB/s (292–353) | -0.7% | 333.4 MB/s (327–338) | 312.1 MB/s (306–324) | +6.8% | 4.51 / 4.71 ms |
| `snell-v6` | 1134.4 MB/s (1109–1183) | 861.1 MB/s (761–907) | +31.7% | 1767.3 MB/s (1706–1781) | 1356.8 MB/s (1237–1400) | +30.3% | 4.74 / 5.01 ms |
| `vmess` | 842.8 MB/s (774–1037) | N/A | N/A | 1399.7 MB/s (1359–1464) | N/A | N/A | 4.75 / N/A ms |
| `anytls` | 1049.1 MB/s (721–1230) | N/A | N/A | 1488.3 MB/s (1373–1576) | N/A | N/A | 4.48 / N/A ms |
| `tuic` | 276.4 MB/s (257–298) | N/A | N/A | 316.9 MB/s (307–323) | N/A | N/A | 3.99 / N/A ms |
| `naive` | 839.7 MB/s (733–937) | N/A | N/A | 990.6 MB/s (902–1054) | N/A | N/A | 4.56 / N/A ms |
| `http` | 3380.0 MB/s (3119–3494) | N/A | N/A | 3499.1 MB/s (3179–3742) | N/A | N/A | 4.79 / N/A ms |
| `socks` | 3026.2 MB/s (2729–3166) | N/A | N/A | 3808.6 MB/s (3726–4011) | N/A | N/A | 5.10 / N/A ms |
| `shadowtls` | 555.7 MB/s (518–579) | N/A | N/A | 810.7 MB/s (781–833) | N/A | N/A | 28.25 / N/A ms |
| `shadowtls-ss2022` | 536.1 MB/s (508–567) | N/A | N/A | 811.6 MB/s (788–822) | N/A | N/A | 27.78 / N/A ms |
| `shadowtls-snell-v6` | 527.7 MB/s (475–546) | N/A | N/A | 765.5 MB/s (758–786) | N/A | N/A | 30.85 / N/A ms |
| `shadowtls-vless-plain` | 437.8 MB/s (434–443) | N/A | N/A | 755.0 MB/s (726–812) | N/A | N/A | 26.72 / N/A ms |
| `shadowtls-vmess` | 502.7 MB/s (480–553) | N/A | N/A | 748.1 MB/s (737–756) | N/A | N/A | 31.89 / N/A ms |
| `shadowtls-trojan` | 467.5 MB/s (419–549) | N/A | N/A | 627.6 MB/s (617–640) | N/A | N/A | 44.42 / N/A ms |
| `trusttunnel-h2` | 775.4 MB/s (763–846) | N/A | N/A | 1256.8 MB/s (1172–1322) | N/A | N/A | 4.20 / N/A ms |
| `trusttunnel-h3` | 317.3 MB/s (294–331) | N/A | N/A | 585.3 MB/s (579–623) | N/A | N/A | 4.52 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1490.3 MB/s (1447–1599) | 548.8 MB/s (420–610) | +171.6% | 1724.7 MB/s (1449–1745) | 1056.0 MB/s (962–1096) | +63.3% | 4.67 / 5.35 ms |
| `ss-chacha20` | 979.0 MB/s (747–1020) | 501.4 MB/s (399–512) | +95.2% | 1180.6 MB/s (1084–1309) | 893.7 MB/s (805–908) | +32.1% | 4.54 / 4.87 ms |
| `ss-2022` | 1510.1 MB/s (1363–1751) | 835.4 MB/s (665–974) | +80.8% | 1954.6 MB/s (1873–2036) | 1490.8 MB/s (1224–1613) | +31.1% | 4.74 / 6.69 ms |
| `ss-2022-multi` | 1523.0 MB/s (1313–1763) | 940.6 MB/s (859–1059) | +61.9% | 1887.4 MB/s (1735–2008) | 1573.9 MB/s (1390–1620) | +19.9% | 4.54 / 5.12 ms |
| `vless-plain` | 3044.6 MB/s (2642–3325) | 3219.9 MB/s (2593–3386) | -5.4% | 3587.9 MB/s (3504–3850) | 2186.4 MB/s (1973–2302) | +64.1% | 5.10 / 6.38 ms |
| `vless-tls-vision` | 1344.6 MB/s (1192–1513) | 547.0 MB/s (485–624) | +145.8% | 1845.4 MB/s (1800–1912) | 1144.0 MB/s (1020–1152) | +61.3% | 9.59 / 12.15 ms |
| `vless-reality-vision` | 1282.7 MB/s (1186–1299) | 518.9 MB/s (463–538) | +147.2% | 1720.0 MB/s (1631–1817) | 1073.8 MB/s (1018–1159) | +60.2% | 9.98 / 19.67 ms |
| `trojan-tls` | 1421.4 MB/s (1249–1474) | 596.3 MB/s (480–602) | +138.4% | 1900.5 MB/s (1793–1983) | 1116.7 MB/s (1041–1175) | +70.2% | 12.07 / 17.33 ms |
| `hysteria2` | 325.8 MB/s (302–349) | 257.7 MB/s (243–261) | +26.4% | 333.4 MB/s (327–338) | 234.6 MB/s (229–239) | +42.1% | 4.51 / 4.85 ms |
| `snell-v6` | 1134.4 MB/s (1109–1183) | 528.0 MB/s (467–596) | +114.9% | 1767.3 MB/s (1706–1781) | 906.4 MB/s (836–932) | +95.0% | 4.74 / 6.43 ms |
| `vmess` | 842.8 MB/s (774–1037) | 517.4 MB/s (483–539) | +62.9% | 1399.7 MB/s (1359–1464) | 974.0 MB/s (968–989) | +43.7% | 4.75 / 7.02 ms |
| `anytls` | 1049.1 MB/s (721–1230) | 939.7 MB/s (829–1022) | +11.6% | 1488.3 MB/s (1373–1576) | 1227.2 MB/s (1183–1286) | +21.3% | 4.48 / 9.87 ms |
| `tuic` | 276.4 MB/s (257–298) | 213.8 MB/s (201–235) | +29.3% | 316.9 MB/s (307–323) | 222.1 MB/s (216–227) | +42.7% | 3.99 / 3.44 ms |
| `naive` | 839.7 MB/s (733–937) | 487.7 MB/s (457–530) | +72.2% | 990.6 MB/s (902–1054) | 533.0 MB/s (496–568) | +85.8% | 4.56 / 6.98 ms |
| `http` | 3380.0 MB/s (3119–3494) | 703.4 MB/s (539–797) | +380.5% | 3499.1 MB/s (3179–3742) | 3332.6 MB/s (1962–3704) | +5.0% | 4.79 / 4.89 ms |
| `socks` | 3026.2 MB/s (2729–3166) | 638.3 MB/s (533–807) | +374.1% | 3808.6 MB/s (3726–4011) | 1909.1 MB/s (1626–2075) | +99.5% | 5.10 / 5.75 ms |
| `shadowtls` | 555.7 MB/s (518–579) | 363.7 MB/s (348–405) | +52.8% | 810.7 MB/s (781–833) | 595.1 MB/s (583–633) | +36.2% | 28.25 / 25.79 ms |
| `shadowtls-ss2022` | 536.1 MB/s (508–567) | 484.1 MB/s (481–496) | +10.7% | 811.6 MB/s (788–822) | 743.8 MB/s (737–757) | +9.1% | 27.78 / 30.50 ms |
| `shadowtls-snell-v6` | 527.7 MB/s (475–546) | 352.9 MB/s (349–382) | +49.5% | 765.5 MB/s (758–786) | 574.0 MB/s (537–584) | +33.4% | 30.85 / 31.35 ms |
| `shadowtls-vless-plain` | 437.8 MB/s (434–443) | 410.1 MB/s (402–433) | +6.8% | 755.0 MB/s (726–812) | 665.9 MB/s (663–686) | +13.4% | 26.72 / 33.16 ms |
| `shadowtls-vmess` | 502.7 MB/s (480–553) | 340.2 MB/s (317–365) | +47.8% | 748.1 MB/s (737–756) | 566.4 MB/s (549–589) | +32.1% | 31.89 / 27.60 ms |
| `shadowtls-trojan` | 467.5 MB/s (419–549) | 356.8 MB/s (336–386) | +31.0% | 627.6 MB/s (617–640) | 607.9 MB/s (587–627) | +3.3% | 44.42 / 39.88 ms |
| `trusttunnel-h2` | 775.4 MB/s (763–846) | N/A | N/A | 1256.8 MB/s (1172–1322) | N/A | N/A | 4.20 / N/A ms |
| `trusttunnel-h3` | 317.3 MB/s (294–331) | N/A | N/A | 585.3 MB/s (579–623) | N/A | N/A | 4.52 / N/A ms |
