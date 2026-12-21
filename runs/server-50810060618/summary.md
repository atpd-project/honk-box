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
| `ss-aes256` | **1540.5 MB/s (1256–1594)** | 459.5 MB/s (403–576) | +235.3% | **1952.3 MB/s (1675–2063)** | 841.2 MB/s (744–849) | +132.1% | 4.21 / 5.09 ms |
| `ss-chacha20` | **1042.4 MB/s (826–1090)** | 430.0 MB/s (414–520) | +142.4% | **1389.0 MB/s (1170–1420)** | 722.6 MB/s (697–756) | +92.2% | 4.31 / 4.96 ms |
| `ss-2022` | **1464.4 MB/s (1327–1679)** | 924.8 MB/s (899–942) | +58.3% | **2022.3 MB/s (1831–2081)** | 1307.7 MB/s (1292–1471) | +54.7% | 5.93 / 6.53 ms |
| `ss-2022-multi` | **1591.5 MB/s (1380–1679)** | 951.5 MB/s (891–1180) | +67.3% | **1977.4 MB/s (1802–2129)** | 1328.6 MB/s (1164–1393) | +48.8% | 3.98 / 4.70 ms |
| `vless-plain` | **3737.1 MB/s (3247–3784)** | 2244.3 MB/s (2111–2260) | +66.5% | **4130.6 MB/s (3853–4183)** | 3078.1 MB/s (2942–3102) | +34.2% | 4.43 / 7.57 ms |
| `vless-tls-vision` | **1234.2 MB/s (1060–1312)** | 559.2 MB/s (501–580) | +120.7% | **1769.2 MB/s (1427–1910)** | 847.7 MB/s (769–885) | +108.7% | 10.05 / 17.48 ms |
| `vless-reality-vision` | **1314.1 MB/s (1291–1353)** | 569.2 MB/s (493–688) | +130.9% | **1778.7 MB/s (1679–1882)** | 853.3 MB/s (732–858) | +108.5% | 10.14 / 38.62 ms |
| `trojan-tls` | **1467.9 MB/s (1313–1535)** | 528.7 MB/s (490–561) | +177.6% | **2056.3 MB/s (2033–2113)** | 729.8 MB/s (696–760) | +181.7% | 10.38 / 22.52 ms |
| `hysteria2` | **374.0 MB/s (334–398)** | 273.8 MB/s (261–279) | +36.6% | **372.6 MB/s (362–407)** | 271.0 MB/s (258–291) | +37.5% | 4.24 / 6.22 ms |
| `snell-v6` | **1172.7 MB/s (1089–1459)** | 350.2 MB/s (348–417) | +234.9% | **1858.0 MB/s (1732–1903)** | 726.6 MB/s (665–757) | +155.7% | 5.46 / 8.96 ms |
| `vmess` | **1062.0 MB/s (884–1212)** | 489.4 MB/s (437–570) | +117.0% | **1541.5 MB/s (1464–1585)** | 885.0 MB/s (791–932) | +74.2% | 4.21 / 8.24 ms |
| `anytls` | **1055.9 MB/s (834–1271)** | 641.1 MB/s (572–761) | +64.7% | **1631.1 MB/s (1564–1749)** | 1016.3 MB/s (941–1085) | +60.5% | 4.66 / 10.89 ms |
| `tuic` | **288.1 MB/s (277–294)** | 272.3 MB/s (270–284) | +5.8% | **336.1 MB/s (333–339)** | 254.5 MB/s (251–281) | +32.1% | 4.88 / 6.96 ms |
| `naive` | **971.3 MB/s (776–1007)** | 314.0 MB/s (310–348) | +209.3% | **971.4 MB/s (903–1013)** | 401.4 MB/s (378–591) | +142.0% | 4.23 / 8.34 ms |
| `http` | **3651.5 MB/s (3217–3762)** | 3311.5 MB/s (2787–3553) | +10.3% | **4116.3 MB/s (3902–4212)** | 3795.7 MB/s (3733–3946) | +8.4% | 4.39 / 6.13 ms |
| `socks` | **3456.5 MB/s (3246–3657)** | 3241.3 MB/s (3177–3446) | +6.6% | **4002.5 MB/s (3783–4210)** | 3751.6 MB/s (3545–3862) | +6.7% | 5.12 / 6.49 ms |
| `shadowtls` | **1500.4 MB/s (1304–1723)** | 270.9 MB/s (250–282) | +453.9% | **2056.4 MB/s (2017–2130)** | 444.8 MB/s (437–454) | +362.4% | 3.83 / 36.74 ms |
| `shadowtls-ss2022` | **1549.6 MB/s (1369–1703)** | 350.9 MB/s (349–366) | +341.6% | **2106.5 MB/s (1845–2171)** | 629.2 MB/s (614–634) | +234.8% | 5.20 / 32.08 ms |
| `shadowtls-snell-v6` | **1321.5 MB/s (954–1403)** | 293.2 MB/s (284–314) | +350.7% | **1798.6 MB/s (1504–1836)** | 523.4 MB/s (491–535) | +243.6% | 4.67 / 36.24 ms |
| `shadowtls-vless-plain` | **762.2 MB/s (605–791)** | 441.9 MB/s (399–452) | +72.5% | **3558.8 MB/s (2248–4074)** | 784.3 MB/s (775–801) | +353.7% | 5.51 / 32.17 ms |
| `shadowtls-vmess` | **916.0 MB/s (774–1119)** | 274.9 MB/s (248–304) | +233.3% | **1555.6 MB/s (1420–1582)** | 452.1 MB/s (432–481) | +244.1% | 5.06 / 35.98 ms |
| `shadowtls-trojan` | **1313.3 MB/s (1284–1324)** | 321.9 MB/s (302–371) | +307.9% | **1955.3 MB/s (1909–2024)** | 457.3 MB/s (434–482) | +327.6% | 8.45 / 45.08 ms |
| `trusttunnel-h2` | **823.7 MB/s (801–863)** | - | - | **1342.0 MB/s (1294–1382)** | - | - | 4.37 / - ms |
| `trusttunnel-h3` | **323.3 MB/s (277–338)** | - | - | **593.7 MB/s (570–657)** | - | - | 4.94 / - ms |

### 3. Server Swap (`honk` client → `honk` server vs → `shoes` server)

| Protocol | `honk` server 1-Stream | `shoes` server 1-Stream | 1-Stream Δ | `honk` server 4-Stream | `shoes` server 4-Stream | 4-Stream Δ |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1540.5 MB/s (1256–1594) | 666.1 MB/s (571–749) | +131.3% | 1952.3 MB/s (1675–2063) | 1048.6 MB/s (919–1133) | +86.2% |
| `ss-chacha20` | 1042.4 MB/s (826–1090) | 482.8 MB/s (474–695) | +115.9% | 1389.0 MB/s (1170–1420) | 1102.3 MB/s (1094–1177) | +26.0% |
| `ss-2022` | 1464.4 MB/s (1327–1679) | 803.5 MB/s (721–961) | +82.3% | 2022.3 MB/s (1831–2081) | 1550.9 MB/s (1477–1662) | +30.4% |
| `ss-2022-multi` | 1591.5 MB/s (1380–1679) | N/A | N/A | 1977.4 MB/s (1802–2129) | N/A | N/A |
| `vless-plain` | 3737.1 MB/s (3247–3784) | 1760.0 MB/s (1591–1894) | +112.3% | 4130.6 MB/s (3853–4183) | 3199.7 MB/s (3056–3338) | +29.1% |
| `vless-tls-vision` | 1234.2 MB/s (1060–1312) | 748.5 MB/s (721–1058) | +64.9% | 1769.2 MB/s (1427–1910) | 1502.9 MB/s (1419–1576) | +17.7% |
| `vless-reality-vision` | 1314.1 MB/s (1291–1353) | 742.1 MB/s (675–825) | +77.1% | 1778.7 MB/s (1679–1882) | 1349.6 MB/s (1269–1388) | +31.8% |
| `trojan-tls` | 1467.9 MB/s (1313–1535) | 817.4 MB/s (768–1034) | +79.6% | 2056.3 MB/s (2033–2113) | 1586.1 MB/s (1485–1644) | +29.6% |
| `hysteria2` | 374.0 MB/s (334–398) | 258.6 MB/s (240–263) | +44.6% | 372.6 MB/s (362–407) | 315.1 MB/s (314–319) | +18.2% |
| `snell-v6` | 1172.7 MB/s (1089–1459) | 892.6 MB/s (881–908) | +31.4% | 1858.0 MB/s (1732–1903) | 1342.8 MB/s (1254–1374) | +38.4% |
| `vmess` | 1062.0 MB/s (884–1212) | N/A | N/A | 1541.5 MB/s (1464–1585) | N/A | N/A |
| `anytls` | 1055.9 MB/s (834–1271) | N/A | N/A | 1631.1 MB/s (1564–1749) | N/A | N/A |
| `tuic` | 288.1 MB/s (277–294) | N/A | N/A | 336.1 MB/s (333–339) | N/A | N/A |
| `naive` | 971.3 MB/s (776–1007) | N/A | N/A | 971.4 MB/s (903–1013) | N/A | N/A |
| `http` | 3651.5 MB/s (3217–3762) | N/A | N/A | 4116.3 MB/s (3902–4212) | N/A | N/A |
| `socks` | 3456.5 MB/s (3246–3657) | N/A | N/A | 4002.5 MB/s (3783–4210) | N/A | N/A |
| `shadowtls` | 1500.4 MB/s (1304–1723) | N/A | N/A | 2056.4 MB/s (2017–2130) | N/A | N/A |
| `shadowtls-ss2022` | 1549.6 MB/s (1369–1703) | N/A | N/A | 2106.5 MB/s (1845–2171) | N/A | N/A |
| `shadowtls-snell-v6` | 1321.5 MB/s (954–1403) | N/A | N/A | 1798.6 MB/s (1504–1836) | N/A | N/A |
| `shadowtls-vless-plain` | 762.2 MB/s (605–791) | N/A | N/A | 3558.8 MB/s (2248–4074) | N/A | N/A |
| `shadowtls-vmess` | 916.0 MB/s (774–1119) | N/A | N/A | 1555.6 MB/s (1420–1582) | N/A | N/A |
| `shadowtls-trojan` | 1313.3 MB/s (1284–1324) | N/A | N/A | 1955.3 MB/s (1909–2024) | N/A | N/A |
| `trusttunnel-h2` | 823.7 MB/s (801–863) | N/A | N/A | 1342.0 MB/s (1294–1382) | N/A | N/A |
| `trusttunnel-h3` | 323.3 MB/s (277–338) | N/A | N/A | 593.7 MB/s (570–657) | N/A | N/A |

### 3b. Official TrustTunnel Server Swap (`honk` client → `honk` inbound vs → official `trusttunnel_endpoint v1.3.1`)

| Protocol | `honk` 1-Stream | official 1-Stream | 1-Stream Δ | `honk` 4-Stream | official 4-Stream | 4-Stream Δ | p50 (`honk` / official) | srv CPU (`honk` / official) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `trusttunnel-h2` | 823.7 MB/s (801–863) | 320.0 MB/s (315–331) | +157.4% | 1342.0 MB/s (1294–1382) | 422.6 MB/s (410–431) | +217.6% | 4.37 / 5.33 ms | 0.875 / 4.531 ms/MB |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1540.5 MB/s (1256–1594) | 838.6 MB/s (799–957) | +83.7% | 1952.3 MB/s (1675–2063) | 1470.8 MB/s (1321–1503) | +32.7% | 4.21 / 4.20 ms |
| `ss-chacha20` | 1042.4 MB/s (826–1090) | 732.2 MB/s (683–742) | +42.4% | 1389.0 MB/s (1170–1420) | 1136.9 MB/s (1122–1174) | +22.2% | 4.31 / 4.70 ms |
| `ss-2022` | 1464.4 MB/s (1327–1679) | 1066.6 MB/s (941–1076) | +37.3% | 2022.3 MB/s (1831–2081) | 1662.1 MB/s (1634–1774) | +21.7% | 5.93 / 4.64 ms |
| `ss-2022-multi` | 1591.5 MB/s (1380–1679) | 1063.1 MB/s (1001–1090) | +49.7% | 1977.4 MB/s (1802–2129) | 1700.5 MB/s (1648–1731) | +16.3% | 3.98 / 4.04 ms |
| `vless-plain` | 3737.1 MB/s (3247–3784) | 786.4 MB/s (765–818) | +375.2% | 4130.6 MB/s (3853–4183) | 2259.9 MB/s (1875–2404) | +82.8% | 4.43 / 4.27 ms |
| `vless-tls-vision` | 1234.2 MB/s (1060–1312) | 780.4 MB/s (772–887) | +58.1% | 1769.2 MB/s (1427–1910) | 1402.4 MB/s (1361–1430) | +26.2% | 10.05 / 8.63 ms |
| `vless-reality-vision` | 1314.1 MB/s (1291–1353) | N/A | N/A | 1778.7 MB/s (1679–1882) | N/A | N/A | 10.14 / N/A ms |
| `trojan-tls` | 1467.9 MB/s (1313–1535) | 1050.4 MB/s (1003–1077) | +39.7% | 2056.3 MB/s (2033–2113) | 1569.3 MB/s (1532–1614) | +31.0% | 10.38 / 8.50 ms |
| `hysteria2` | 374.0 MB/s (334–398) | 371.4 MB/s (325–403) | +0.7% | 372.6 MB/s (362–407) | 367.7 MB/s (353–383) | +1.3% | 4.24 / 4.42 ms |
| `snell-v6` | 1172.7 MB/s (1089–1459) | 791.1 MB/s (765–987) | +48.2% | 1858.0 MB/s (1732–1903) | 1396.2 MB/s (1318–1429) | +33.1% | 5.46 / 5.11 ms |
| `vmess` | 1062.0 MB/s (884–1212) | N/A | N/A | 1541.5 MB/s (1464–1585) | N/A | N/A | 4.21 / N/A ms |
| `anytls` | 1055.9 MB/s (834–1271) | N/A | N/A | 1631.1 MB/s (1564–1749) | N/A | N/A | 4.66 / N/A ms |
| `tuic` | 288.1 MB/s (277–294) | N/A | N/A | 336.1 MB/s (333–339) | N/A | N/A | 4.88 / N/A ms |
| `naive` | 971.3 MB/s (776–1007) | N/A | N/A | 971.4 MB/s (903–1013) | N/A | N/A | 4.23 / N/A ms |
| `http` | 3651.5 MB/s (3217–3762) | N/A | N/A | 4116.3 MB/s (3902–4212) | N/A | N/A | 4.39 / N/A ms |
| `socks` | 3456.5 MB/s (3246–3657) | N/A | N/A | 4002.5 MB/s (3783–4210) | N/A | N/A | 5.12 / N/A ms |
| `shadowtls` | 1500.4 MB/s (1304–1723) | N/A | N/A | 2056.4 MB/s (2017–2130) | N/A | N/A | 3.83 / N/A ms |
| `shadowtls-ss2022` | 1549.6 MB/s (1369–1703) | N/A | N/A | 2106.5 MB/s (1845–2171) | N/A | N/A | 5.20 / N/A ms |
| `shadowtls-snell-v6` | 1321.5 MB/s (954–1403) | N/A | N/A | 1798.6 MB/s (1504–1836) | N/A | N/A | 4.67 / N/A ms |
| `shadowtls-vless-plain` | 762.2 MB/s (605–791) | N/A | N/A | 3558.8 MB/s (2248–4074) | N/A | N/A | 5.51 / N/A ms |
| `shadowtls-vmess` | 916.0 MB/s (774–1119) | N/A | N/A | 1555.6 MB/s (1420–1582) | N/A | N/A | 5.06 / N/A ms |
| `shadowtls-trojan` | 1313.3 MB/s (1284–1324) | N/A | N/A | 1955.3 MB/s (1909–2024) | N/A | N/A | 8.45 / N/A ms |
| `trusttunnel-h2` | 823.7 MB/s (801–863) | N/A | N/A | 1342.0 MB/s (1294–1382) | N/A | N/A | 4.37 / N/A ms |
| `trusttunnel-h3` | 323.3 MB/s (277–338) | N/A | N/A | 593.7 MB/s (570–657) | N/A | N/A | 4.94 / N/A ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | 1540.5 MB/s (1256–1594) | 517.9 MB/s (458–655) | +197.5% | 1952.3 MB/s (1675–2063) | 1063.4 MB/s (972–1092) | +83.6% | 4.21 / 5.94 ms |
| `ss-chacha20` | 1042.4 MB/s (826–1090) | 514.3 MB/s (497–539) | +102.7% | 1389.0 MB/s (1170–1420) | 901.2 MB/s (817–945) | +54.1% | 4.31 / 5.26 ms |
| `ss-2022` | 1464.4 MB/s (1327–1679) | 1029.4 MB/s (965–1080) | +42.3% | 2022.3 MB/s (1831–2081) | 1604.0 MB/s (1531–1622) | +26.1% | 5.93 / 5.30 ms |
| `ss-2022-multi` | 1591.5 MB/s (1380–1679) | 981.1 MB/s (952–992) | +62.2% | 1977.4 MB/s (1802–2129) | 1594.6 MB/s (1470–1657) | +24.0% | 3.98 / 5.06 ms |
| `vless-plain` | 3737.1 MB/s (3247–3784) | 3233.3 MB/s (3166–3566) | +15.6% | 4130.6 MB/s (3853–4183) | 2078.8 MB/s (1188–2364) | +98.7% | 4.43 / 4.57 ms |
| `vless-tls-vision` | 1234.2 MB/s (1060–1312) | 546.3 MB/s (538–582) | +125.9% | 1769.2 MB/s (1427–1910) | 1060.0 MB/s (1008–1093) | +66.9% | 10.05 / 17.15 ms |
| `vless-reality-vision` | 1314.1 MB/s (1291–1353) | N/A | N/A | 1778.7 MB/s (1679–1882) | N/A | N/A | 10.14 / N/A ms |
| `trojan-tls` | 1467.9 MB/s (1313–1535) | 533.9 MB/s (525–553) | +174.9% | 2056.3 MB/s (2033–2113) | 1110.2 MB/s (1027–1167) | +85.2% | 10.38 / 16.64 ms |
| `hysteria2` | 374.0 MB/s (334–398) | 282.3 MB/s (273–288) | +32.5% | 372.6 MB/s (362–407) | 251.6 MB/s (245–261) | +48.1% | 4.24 / 4.91 ms |
| `snell-v6` | 1172.7 MB/s (1089–1459) | 573.0 MB/s (388–589) | +104.7% | 1858.0 MB/s (1732–1903) | 961.9 MB/s (890–1002) | +93.2% | 5.46 / 5.00 ms |
| `vmess` | 1062.0 MB/s (884–1212) | 420.2 MB/s (412–588) | +152.8% | 1541.5 MB/s (1464–1585) | 969.3 MB/s (947–1011) | +59.0% | 4.21 / 4.99 ms |
| `anytls` | 1055.9 MB/s (834–1271) | 974.8 MB/s (904–998) | +8.3% | 1631.1 MB/s (1564–1749) | 1333.0 MB/s (1271–1367) | +22.4% | 4.66 / 9.73 ms |
| `tuic` | 288.1 MB/s (277–294) | 219.9 MB/s (217–249) | +31.0% | 336.1 MB/s (333–339) | 232.2 MB/s (229–243) | +44.7% | 4.88 / 4.64 ms |
| `naive` | 971.3 MB/s (776–1007) | N/A | N/A | 971.4 MB/s (903–1013) | N/A | N/A | 4.23 / N/A ms |
| `http` | 3651.5 MB/s (3217–3762) | 3307.3 MB/s (3007–3568) | +10.4% | 4116.3 MB/s (3902–4212) | 3658.3 MB/s (2292–4011) | +12.5% | 4.39 / 5.30 ms |
| `socks` | 3456.5 MB/s (3246–3657) | 532.8 MB/s (495–796) | +548.8% | 4002.5 MB/s (3783–4210) | 2053.0 MB/s (1968–3954) | +95.0% | 5.12 / 5.91 ms |
| `shadowtls` | 1500.4 MB/s (1304–1723) | 359.8 MB/s (336–374) | +317.0% | 2056.4 MB/s (2017–2130) | 617.3 MB/s (556–640) | +233.1% | 3.83 / 28.55 ms |
| `shadowtls-ss2022` | 1549.6 MB/s (1369–1703) | 500.2 MB/s (477–509) | +209.8% | 2106.5 MB/s (1845–2171) | 742.9 MB/s (724–760) | +183.5% | 5.20 / 25.08 ms |
| `shadowtls-snell-v6` | 1321.5 MB/s (954–1403) | 356.2 MB/s (329–368) | +271.0% | 1798.6 MB/s (1504–1836) | 577.1 MB/s (571–584) | +211.7% | 4.67 / 32.94 ms |
| `shadowtls-vless-plain` | 762.2 MB/s (605–791) | 419.3 MB/s (413–429) | +81.8% | 3558.8 MB/s (2248–4074) | 710.8 MB/s (666–746) | +400.6% | 5.51 / 32.78 ms |
| `shadowtls-vmess` | 916.0 MB/s (774–1119) | 358.9 MB/s (324–372) | +155.2% | 1555.6 MB/s (1420–1582) | 582.4 MB/s (557–607) | +167.1% | 5.06 / 33.08 ms |
| `shadowtls-trojan` | 1313.3 MB/s (1284–1324) | 342.9 MB/s (329–369) | +283.0% | 1955.3 MB/s (1909–2024) | 602.3 MB/s (541–627) | +224.7% | 8.45 / 38.01 ms |
| `trusttunnel-h2` | 823.7 MB/s (801–863) | N/A | N/A | 1342.0 MB/s (1294–1382) | N/A | N/A | 4.37 / N/A ms |
| `trusttunnel-h3` | 323.3 MB/s (277–338) | N/A | N/A | 593.7 MB/s (570–657) | N/A | N/A | 4.94 / N/A ms |
