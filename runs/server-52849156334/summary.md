## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64) | **Tier**: `fast`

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
| `ss-aes256` | **1922.5 MB/s (1796–2187)** | 863.2 MB/s (829–878) | +122.7% | **2245.9 MB/s (2163–2375)** | 1597.1 MB/s (1482–1673) | +40.6% | 3.03 / 4.18 ms |
| `ss-chacha20` | **1132.9 MB/s (974–1150)** | 650.6 MB/s (619–673) | +74.1% | **1369.1 MB/s (1287–1470)** | 1112.3 MB/s (1032–1145) | +23.1% | 3.35 / 3.82 ms |
| `ss-2022` | **2152.7 MB/s (1997–2202)** | 1428.9 MB/s (1197–1673) | +50.7% | **2436.9 MB/s (2169–2729)** | 1982.6 MB/s (1824–2099) | +22.9% | 3.00 / 4.51 ms |
| `ss-2022-multi` | **2156.7 MB/s (2014–2246)** | 1492.7 MB/s (1289–1576) | +44.5% | **2663.6 MB/s (2486–2730)** | 1976.4 MB/s (1755–2170) | +34.8% | 2.98 / 4.30 ms |
| `vless-plain` | **3956.7 MB/s (3732–4230)** | 2622.7 MB/s (2323–2711) | +50.9% | **4876.2 MB/s (4652–5074)** | 3586.2 MB/s (3251–4016) | +36.0% | 3.13 / 4.33 ms |
| `vless-tls-vision` | **2001.8 MB/s (1853–2207)** | 918.6 MB/s (892–965) | +117.9% | **2545.4 MB/s (2304–2605)** | 1524.4 MB/s (1473–1547) | +67.0% | 8.28 / 10.21 ms |
| `vless-reality-vision` | **1925.6 MB/s (1713–2128)** | 852.6 MB/s (834–879) | +125.9% | **2423.4 MB/s (2284–2469)** | 1336.6 MB/s (1261–1467) | +81.3% | 6.76 / 27.16 ms |
| `trojan-tls` | **2077.9 MB/s (1896–2132)** | 966.2 MB/s (926–1021) | +115.1% | **2566.9 MB/s (2378–2656)** | 1610.1 MB/s (1461–1695) | +59.4% | 4.81 / 8.57 ms |
| `hysteria2` | **547.8 MB/s (468–579)** | 458.9 MB/s (444–488) | +19.4% | **570.6 MB/s (556–582)** | 412.9 MB/s (406–433) | +38.2% | 3.39 / 3.76 ms |
| `snell-v6` | **1788.1 MB/s (1686–1902)** | 677.4 MB/s (635–714) | +164.0% | **2370.3 MB/s (2130–2598)** | 1250.3 MB/s (1143–1282) | +89.6% | 3.00 / 3.76 ms |
| `vmess` | **1491.7 MB/s (1325–1563)** | 868.4 MB/s (825–885) | +71.8% | **2095.9 MB/s (2005–2159)** | 1579.4 MB/s (1519–1689) | +32.7% | 3.11 / 6.90 ms |
| `anytls` | **1435.9 MB/s (813–1596)** | 1006.7 MB/s (956–1025) | +42.6% | **1728.4 MB/s (1663–1964)** | 1797.5 MB/s (1581–1849) | -3.8% | 3.22 / 8.34 ms |
| `tuic` | **477.7 MB/s (456–511)** | 460.8 MB/s (454–471) | +3.7% | **536.3 MB/s (504–550)** | 431.7 MB/s (407–465) | +24.2% | 3.64 / 3.44 ms |
| `naive` | **1331.6 MB/s (1133–1398)** | 637.3 MB/s (617–644) | +108.9% | **1480.6 MB/s (1427–1558)** | 794.9 MB/s (756–896) | +86.3% | 3.64 / 5.76 ms |
| `http` | **4175.4 MB/s (3683–4292)** | 2860.6 MB/s (1937–3497) | +46.0% | **5053.1 MB/s (4525–5083)** | 3825.4 MB/s (3621–4123) | +32.1% | 3.65 / 4.32 ms |
| `socks` | **3845.4 MB/s (3395–4191)** | 3498.2 MB/s (3176–3658) | +9.9% | **5202.3 MB/s (4419–5256)** | 4302.6 MB/s (4073–4410) | +20.9% | 3.56 / 4.12 ms |
| `shadowtls` | **722.9 MB/s (688–793)** | 435.7 MB/s (408–460) | +65.9% | **955.6 MB/s (917–983)** | 695.5 MB/s (684–717) | +37.4% | 22.14 / 22.76 ms |
| `shadowtls-ss2022` | **722.2 MB/s (689–762)** | 517.1 MB/s (19–556) | +39.7% | **981.5 MB/s (961–1005)** | 856.0 MB/s (801–884) | +14.7% | 19.49 / 27.45 ms |
| `shadowtls-snell-v6` | **764.8 MB/s (694–793)** | 455.7 MB/s (428–474) | +67.8% | **916.7 MB/s (898–977)** | 744.3 MB/s (726–767) | +23.2% | 22.82 / 24.93 ms |
| `shadowtls-vless-plain` | **664.3 MB/s (650–699)** | 618.8 MB/s (551–633) | +7.3% | **1065.4 MB/s (1023–1094)** | 993.1 MB/s (964–1028) | +7.3% | 18.16 / 24.63 ms |
| `shadowtls-vmess` | **687.0 MB/s (641–764)** | 404.9 MB/s (397–446) | +69.7% | **950.2 MB/s (929–961)** | 711.2 MB/s (697–736) | +33.6% | 21.17 / 24.74 ms |
| `shadowtls-trojan` | **734.9 MB/s (711–761)** | 465.1 MB/s (438–518) | +58.0% | **979.3 MB/s (925–1010)** | 784.4 MB/s (732–801) | +24.8% | 25.04 / 26.17 ms |
| `trusttunnel-h2` | **1348.0 MB/s (1296–1443)** | - | - | **1897.4 MB/s (1814–1964)** | - | - | 3.17 / - ms |
| `trusttunnel-h3` | **564.6 MB/s (478–582)** | - | - | **963.4 MB/s (941–1003)** | - | - | 3.12 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1922.5 MB/s (1796–2187) | 1193.0 MB/s (1055–1360) | +61.2% | 2245.9 MB/s (2163–2375) | 1918.4 MB/s (1879–1998) | +17.1% |
| `ss-chacha20` | 1132.9 MB/s (974–1150) | 835.3 MB/s (727–847) | +35.6% | 1369.1 MB/s (1287–1470) | 1281.5 MB/s (1262–1342) | +6.8% |
| `ss-2022` | 2152.7 MB/s (1997–2202) | 1428.3 MB/s (1375–1521) | +50.7% | 2436.9 MB/s (2169–2729) | 2363.5 MB/s (2263–2490) | +3.1% |
| `ss-2022-multi` | 2156.7 MB/s (2014–2246) | N/A | N/A | 2663.6 MB/s (2486–2730) | N/A | N/A |
| `vless-plain` | 3956.7 MB/s (3732–4230) | 2992.4 MB/s (2619–3278) | +32.2% | 4876.2 MB/s (4652–5074) | 3889.6 MB/s (3652–4039) | +25.4% |
| `vless-tls-vision` | 2001.8 MB/s (1853–2207) | 1424.6 MB/s (1289–1575) | +40.5% | 2545.4 MB/s (2304–2605) | 2135.9 MB/s (2093–2214) | +19.2% |
| `vless-reality-vision` | 1925.6 MB/s (1713–2128) | 1127.0 MB/s (1099–1305) | +70.9% | 2423.4 MB/s (2284–2469) | 1886.0 MB/s (1786–1918) | +28.5% |
| `trojan-tls` | 2077.9 MB/s (1896–2132) | 1496.6 MB/s (1326–1595) | +38.8% | 2566.9 MB/s (2378–2656) | 2221.1 MB/s (2172–2444) | +15.6% |
| `hysteria2` | 547.8 MB/s (468–579) | 450.4 MB/s (440–488) | +21.6% | 570.6 MB/s (556–582) | 546.0 MB/s (518–549) | +4.5% |
| `snell-v6` | 1788.1 MB/s (1686–1902) | 1030.8 MB/s (961–1050) | +73.5% | 2370.3 MB/s (2130–2598) | 1814.6 MB/s (1731–1855) | +30.6% |
| `vmess` | 1491.7 MB/s (1325–1563) | N/A | N/A | 2095.9 MB/s (2005–2159) | N/A | N/A |
| `anytls` | 1435.9 MB/s (813–1596) | N/A | N/A | 1728.4 MB/s (1663–1964) | N/A | N/A |
| `tuic` | 477.7 MB/s (456–511) | N/A | N/A | 536.3 MB/s (504–550) | N/A | N/A |
| `naive` | 1331.6 MB/s (1133–1398) | N/A | N/A | 1480.6 MB/s (1427–1558) | N/A | N/A |
| `http` | 4175.4 MB/s (3683–4292) | N/A | N/A | 5053.1 MB/s (4525–5083) | N/A | N/A |
| `socks` | 3845.4 MB/s (3395–4191) | N/A | N/A | 5202.3 MB/s (4419–5256) | N/A | N/A |
| `shadowtls` | 722.9 MB/s (688–793) | N/A | N/A | 955.6 MB/s (917–983) | N/A | N/A |
| `shadowtls-ss2022` | 722.2 MB/s (689–762) | N/A | N/A | 981.5 MB/s (961–1005) | N/A | N/A |
| `shadowtls-snell-v6` | 764.8 MB/s (694–793) | N/A | N/A | 916.7 MB/s (898–977) | N/A | N/A |
| `shadowtls-vless-plain` | 664.3 MB/s (650–699) | N/A | N/A | 1065.4 MB/s (1023–1094) | N/A | N/A |
| `shadowtls-vmess` | 687.0 MB/s (641–764) | N/A | N/A | 950.2 MB/s (929–961) | N/A | N/A |
| `shadowtls-trojan` | 734.9 MB/s (711–761) | N/A | N/A | 979.3 MB/s (925–1010) | N/A | N/A |
| `trusttunnel-h2` | 1348.0 MB/s (1296–1443) | N/A | N/A | 1897.4 MB/s (1814–1964) | N/A | N/A |
| `trusttunnel-h3` | 564.6 MB/s (478–582) | N/A | N/A | 963.4 MB/s (941–1003) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 1348.0 MB/s (1296–1443) | 571.0 MB/s (556–611) | +136.1% | 1897.4 MB/s (1814–1964) | 660.2 MB/s (657–692) | +187.4% | 3.17 / 3.95 ms | 0.625 / 2.594 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1922.5 MB/s (1796–2187) | 1580.4 MB/s (1437–1670) | +21.6% | 2245.9 MB/s (2163–2375) | 2176.0 MB/s (2084–2485) | +3.2% | 3.03 / 3.13 ms |
| `ss-chacha20` | 1132.9 MB/s (974–1150) | 1072.5 MB/s (1042–1115) | +5.6% | 1369.1 MB/s (1287–1470) | 1256.3 MB/s (1178–1337) | +9.0% | 3.35 / 2.96 ms |
| `ss-2022` | 2152.7 MB/s (1997–2202) | 2234.3 MB/s (1998–2420) | -3.7% | 2436.9 MB/s (2169–2729) | 2670.0 MB/s (2464–2680) | -8.7% | 3.00 / 3.69 ms |
| `ss-2022-multi` | 2156.7 MB/s (2014–2246) | 1881.6 MB/s (1714–2187) | +14.6% | 2663.6 MB/s (2486–2730) | 2547.5 MB/s (2438–2630) | +4.6% | 2.98 / 3.20 ms |
| `vless-plain` | 3956.7 MB/s (3732–4230) | 2259.1 MB/s (1814–2339) | +75.1% | 4876.2 MB/s (4652–5074) | 3417.7 MB/s (2916–3777) | +42.7% | 3.13 / 3.18 ms |
| `vless-tls-vision` | 2001.8 MB/s (1853–2207) | 1448.8 MB/s (1365–1868) | +38.2% | 2545.4 MB/s (2304–2605) | 2184.2 MB/s (2006–2235) | +16.5% | 8.28 / 4.75 ms |
| `vless-reality-vision` | 1925.6 MB/s (1713–2128) | N/A | N/A | 2423.4 MB/s (2284–2469) | N/A | N/A | 6.76 / N/A ms |
| `trojan-tls` | 2077.9 MB/s (1896–2132) | 1789.9 MB/s (1729–1858) | +16.1% | 2566.9 MB/s (2378–2656) | 2271.3 MB/s (2219–2348) | +13.0% | 4.81 / 5.92 ms |
| `hysteria2` | 547.8 MB/s (468–579) | 605.0 MB/s (519–634) | -9.5% | 570.6 MB/s (556–582) | 552.5 MB/s (511–575) | +3.3% | 3.39 / 3.29 ms |
| `snell-v6` | 1788.1 MB/s (1686–1902) | 1759.1 MB/s (1270–1864) | +1.6% | 2370.3 MB/s (2130–2598) | 2021.0 MB/s (1977–2080) | +17.3% | 3.00 / 3.29 ms |
| `vmess` | 1491.7 MB/s (1325–1563) | N/A | N/A | 2095.9 MB/s (2005–2159) | N/A | N/A | 3.11 / N/A ms |
| `anytls` | 1435.9 MB/s (813–1596) | N/A | N/A | 1728.4 MB/s (1663–1964) | N/A | N/A | 3.22 / N/A ms |
| `tuic` | 477.7 MB/s (456–511) | N/A | N/A | 536.3 MB/s (504–550) | N/A | N/A | 3.64 / N/A ms |
| `naive` | 1331.6 MB/s (1133–1398) | N/A | N/A | 1480.6 MB/s (1427–1558) | N/A | N/A | 3.64 / N/A ms |
| `http` | 4175.4 MB/s (3683–4292) | N/A | N/A | 5053.1 MB/s (4525–5083) | N/A | N/A | 3.65 / N/A ms |
| `socks` | 3845.4 MB/s (3395–4191) | N/A | N/A | 5202.3 MB/s (4419–5256) | N/A | N/A | 3.56 / N/A ms |
| `shadowtls` | 722.9 MB/s (688–793) | N/A | N/A | 955.6 MB/s (917–983) | N/A | N/A | 22.14 / N/A ms |
| `shadowtls-ss2022` | 722.2 MB/s (689–762) | N/A | N/A | 981.5 MB/s (961–1005) | N/A | N/A | 19.49 / N/A ms |
| `shadowtls-snell-v6` | 764.8 MB/s (694–793) | N/A | N/A | 916.7 MB/s (898–977) | N/A | N/A | 22.82 / N/A ms |
| `shadowtls-vless-plain` | 664.3 MB/s (650–699) | N/A | N/A | 1065.4 MB/s (1023–1094) | N/A | N/A | 18.16 / N/A ms |
| `shadowtls-vmess` | 687.0 MB/s (641–764) | N/A | N/A | 950.2 MB/s (929–961) | N/A | N/A | 21.17 / N/A ms |
| `shadowtls-trojan` | 734.9 MB/s (711–761) | N/A | N/A | 979.3 MB/s (925–1010) | N/A | N/A | 25.04 / N/A ms |
| `trusttunnel-h2` | 1348.0 MB/s (1296–1443) | N/A | N/A | 1897.4 MB/s (1814–1964) | N/A | N/A | 3.17 / N/A ms |
| `trusttunnel-h3` | 564.6 MB/s (478–582) | N/A | N/A | 963.4 MB/s (941–1003) | N/A | N/A | 3.12 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1922.5 MB/s (1796–2187) | 884.2 MB/s (834–934) | +117.4% | 2245.9 MB/s (2163–2375) | 1699.1 MB/s (1628–1917) | +32.2% | 3.03 / 4.44 ms |
| `ss-chacha20` | 1132.9 MB/s (974–1150) | 671.1 MB/s (637–736) | +68.8% | 1369.1 MB/s (1287–1470) | 1182.1 MB/s (1084–1224) | +15.8% | 3.35 / 3.84 ms |
| `ss-2022` | 2152.7 MB/s (1997–2202) | 1530.8 MB/s (1426–1733) | +40.6% | 2436.9 MB/s (2169–2729) | 2343.5 MB/s (2177–2437) | +4.0% | 3.00 / 3.26 ms |
| `ss-2022-multi` | 2156.7 MB/s (2014–2246) | 1498.2 MB/s (1290–1749) | +44.0% | 2663.6 MB/s (2486–2730) | 2282.9 MB/s (2000–2352) | +16.7% | 2.98 / 3.36 ms |
| `vless-plain` | 3956.7 MB/s (3732–4230) | 3708.4 MB/s (3543–3852) | +6.7% | 4876.2 MB/s (4652–5074) | 4829.2 MB/s (4628–5062) | +1.0% | 3.13 / 3.77 ms |
| `vless-tls-vision` | 2001.8 MB/s (1853–2207) | 911.8 MB/s (866–979) | +119.5% | 2545.4 MB/s (2304–2605) | 1757.7 MB/s (1725–1806) | +44.8% | 8.28 / 9.08 ms |
| `vless-reality-vision` | 1925.6 MB/s (1713–2128) | 926.8 MB/s (904–1002) | +107.8% | 2423.4 MB/s (2284–2469) | 1689.7 MB/s (1539–1781) | +43.4% | 6.76 / 8.42 ms |
| `trojan-tls` | 2077.9 MB/s (1896–2132) | 952.3 MB/s (914–997) | +118.2% | 2566.9 MB/s (2378–2656) | 1724.7 MB/s (1350–1846) | +48.8% | 4.81 / 6.01 ms |
| `hysteria2` | 547.8 MB/s (468–579) | 471.7 MB/s (412–486) | +16.1% | 570.6 MB/s (556–582) | 407.0 MB/s (402–429) | +40.2% | 3.39 / 3.86 ms |
| `snell-v6` | 1788.1 MB/s (1686–1902) | 859.4 MB/s (845–951) | +108.1% | 2370.3 MB/s (2130–2598) | 1656.5 MB/s (1560–1716) | +43.1% | 3.00 / 3.44 ms |
| `vmess` | 1491.7 MB/s (1325–1563) | 859.4 MB/s (785–911) | +73.6% | 2095.9 MB/s (2005–2159) | 1667.0 MB/s (1654–1767) | +25.7% | 3.11 / 4.36 ms |
| `anytls` | 1435.9 MB/s (813–1596) | 1365.6 MB/s (1169–1430) | +5.1% | 1728.4 MB/s (1663–1964) | 1877.6 MB/s (1694–1917) | -7.9% | 3.22 / 3.66 ms |
| `tuic` | 477.7 MB/s (456–511) | 370.8 MB/s (361–395) | +28.8% | 536.3 MB/s (504–550) | 387.5 MB/s (378–401) | +38.4% | 3.64 / 3.36 ms |
| `naive` | 1331.6 MB/s (1133–1398) | 803.6 MB/s (636–840) | +65.7% | 1480.6 MB/s (1427–1558) | 888.8 MB/s (831–905) | +66.6% | 3.64 / 4.37 ms |
| `http` | 4175.4 MB/s (3683–4292) | 3899.6 MB/s (3738–3955) | +7.1% | 5053.1 MB/s (4525–5083) | 4737.7 MB/s (3530–5076) | +6.7% | 3.65 / 3.78 ms |
| `socks` | 3845.4 MB/s (3395–4191) | 3815.3 MB/s (3496–4214) | +0.8% | 5202.3 MB/s (4419–5256) | 4212.7 MB/s (3484–4450) | +23.5% | 3.56 / 3.39 ms |
| `shadowtls` | 722.9 MB/s (688–793) | 563.7 MB/s (511–573) | +28.3% | 955.6 MB/s (917–983) | 810.8 MB/s (788–847) | +17.9% | 22.14 / 19.95 ms |
| `shadowtls-ss2022` | 722.2 MB/s (689–762) | 655.6 MB/s (649–692) | +10.2% | 981.5 MB/s (961–1005) | 919.7 MB/s (906–947) | +6.7% | 19.49 / 24.65 ms |
| `shadowtls-snell-v6` | 764.8 MB/s (694–793) | 501.6 MB/s (494–520) | +52.5% | 916.7 MB/s (898–977) | 798.2 MB/s (753–822) | +14.8% | 22.82 / 22.96 ms |
| `shadowtls-vless-plain` | 664.3 MB/s (650–699) | 600.1 MB/s (587–619) | +10.7% | 1065.4 MB/s (1023–1094) | 947.0 MB/s (930–989) | +12.5% | 18.16 / 25.34 ms |
| `shadowtls-vmess` | 687.0 MB/s (641–764) | 523.6 MB/s (475–542) | +31.2% | 950.2 MB/s (929–961) | 807.9 MB/s (800–847) | +17.6% | 21.17 / 24.52 ms |
| `shadowtls-trojan` | 734.9 MB/s (711–761) | 516.7 MB/s (510–522) | +42.2% | 979.3 MB/s (925–1010) | 795.7 MB/s (786–801) | +23.1% | 25.04 / 27.12 ms |
| `trusttunnel-h2` | 1348.0 MB/s (1296–1443) | N/A | N/A | 1897.4 MB/s (1814–1964) | N/A | N/A | 3.17 / N/A ms |
| `trusttunnel-h3` | 564.6 MB/s (478–582) | N/A | N/A | 963.4 MB/s (941–1003) | N/A | N/A | 3.12 / N/A ms |
