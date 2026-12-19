## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.93 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

### 1. Functional E2E Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `ss-aes256` | **PASS** | 64 KiB SHA-256 verified |
| `routing-block` | **PASS** | blocked.invalid rejected |
| `ss-chacha20` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `vless-plain` | **PASS** | 64 KiB SHA-256 verified |
| `vless-tls-vision` | **PASS** | 64 KiB SHA-256 verified |
| `trojan-tls` | **PASS** | 64 KiB SHA-256 verified |
| `hysteria2` | **PASS** | 64 KiB SHA-256 verified |
| `snell-v6` | **PASS** | 64 KiB SHA-256 verified |
| `vmess` | **PASS** | 64 KiB SHA-256 verified |
| `anytls` | **PASS** | 64 KiB SHA-256 verified |
| `tuic` | **PASS** | 64 KiB SHA-256 verified |
| `http` | **PASS** | 64 KiB SHA-256 verified |
| `socks` | **PASS** | 64 KiB SHA-256 verified |

### 2. Windows Client Speed Comparison (`honk.exe` vs `sing-box.exe` client, `shared sing-box backend`)

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **544.2 MB/s (492–594)** | 257.4 MB/s (191–321) | +111.4% | **775.4 MB/s (683–817)** | 707.7 MB/s (628–732) | +9.6% | 1.97 / 14.23 ms |
| `ss-chacha20` | **482.2 MB/s (420–577)** | 283.2 MB/s (246–350) | +70.3% | **656.4 MB/s (622–679)** | 560.1 MB/s (478–590) | +17.2% | 1.83 / 14.04 ms |
| `ss-2022` | **864.4 MB/s (600–1218)** | 394.4 MB/s (301–414) | +119.2% | **1316.9 MB/s (1167–1362)** | 1164.5 MB/s (1025–1188) | +13.1% | 1.80 / 14.56 ms |
| `vless-plain` | **1174.5 MB/s (981–2080)** | 764.8 MB/s (488–1109) | +53.6% | **2076.9 MB/s (1843–2134)** | 1873.5 MB/s (1644–1982) | +10.9% | 11.39 / 15.26 ms |
| `vless-tls-vision` | **601.1 MB/s (493–822)** | 412.1 MB/s (274–474) | +45.9% | **837.4 MB/s (796–844)** | 723.6 MB/s (682–776) | +15.7% | 4.63 / 15.70 ms |
| `trojan-tls` | **549.3 MB/s (310–591)** | 398.1 MB/s (355–579) | +38.0% | **829.9 MB/s (756–860)** | 774.9 MB/s (732–827) | +7.1% | 14.44 / 15.90 ms |
| `hysteria2` | **112.1 MB/s (107–128)** | 91.9 MB/s (80–98) | +22.0% | **133.6 MB/s (132–139)** | 132.2 MB/s (132–134) | +1.1% | 2.18 / 7.80 ms |
| `snell-v6` | **755.5 MB/s (691–854)** | 372.6 MB/s (312–414) | +102.8% | **1161.4 MB/s (1058–1174)** | 607.6 MB/s (526–637) | +91.2% | 2.11 / 15.00 ms |
| `vmess` | **544.9 MB/s (151–800)** | 323.3 MB/s (274–394) | +68.5% | **754.7 MB/s (670–762)** | 695.8 MB/s (656–715) | +8.5% | 1.89 / 7.64 ms |
| `anytls` | **737.4 MB/s (479–767)** | 698.8 MB/s (528–708) | +5.5% | **761.1 MB/s (742–829)** | 1022.8 MB/s (950–1091) | -25.6% | 1.67 / 1.87 ms |
| `tuic` | **118.3 MB/s (110–125)** | 96.5 MB/s (88–106) | +22.6% | **136.1 MB/s (136–144)** | 132.5 MB/s (132–135) | +2.7% | 11.60 / 15.71 ms |
| `http` | **1411.2 MB/s (823–2046)** | 699.0 MB/s (462–783) | +101.9% | **2102.9 MB/s (1851–2168)** | 1962.8 MB/s (1395–2017) | +7.1% | 1.80 / 13.90 ms |
| `socks` | **866.6 MB/s (734–1279)** | 698.2 MB/s (539–1323) | +24.1% | **2116.6 MB/s (1916–2143)** | 2013.6 MB/s (1938–2049) | +5.1% | 2.12 / 15.39 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.77 / 12.56 ms | 1.97 / 14.23 ms |
| `ss-chacha20` | 0.71 / 12.67 ms | 1.83 / 14.04 ms |
| `ss-2022` | 0.67 / 13.30 ms | 1.80 / 14.56 ms |
| `vless-plain` | 10.21 / 13.92 ms | 11.39 / 15.26 ms |
| `vless-tls-vision` | 3.51 / 14.38 ms | 4.63 / 15.70 ms |
| `trojan-tls` | 13.27 / 14.56 ms | 14.44 / 15.90 ms |
| `hysteria2` | 0.51 / 6.06 ms | 2.18 / 7.80 ms |
| `snell-v6` | 0.76 / 13.26 ms | 2.11 / 15.00 ms |
| `vmess` | 0.71 / 6.24 ms | 1.89 / 7.64 ms |
| `anytls` | 0.45 / 0.56 ms | 1.67 / 1.87 ms |
| `tuic` | 10.19 / 13.92 ms | 11.60 / 15.71 ms |
| `http` | 0.84 / 12.92 ms | 1.80 / 13.90 ms |
| `socks` | 1.35 / 14.65 ms | 2.12 / 15.39 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **544.2 MB/s (492–594)** | 501.6 MB/s (361–701) | +8.5% | **775.4 MB/s (683–817)** | 835.6 MB/s (688–837) | -7.2% | 1.97 / 2.01 ms |
| `ss-chacha20` | **482.2 MB/s (420–577)** | 403.8 MB/s (326–604) | +19.4% | **656.4 MB/s (622–679)** | 652.6 MB/s (626–689) | +0.6% | 1.83 / 2.08 ms |
| `ss-2022` | **864.4 MB/s (600–1218)** | 640.6 MB/s (501–1224) | +34.9% | **1316.9 MB/s (1167–1362)** | 1222.6 MB/s (1187–1280) | +7.7% | 1.80 / 14.39 ms |
| `vless-plain` | **1174.5 MB/s (981–2080)** | 1010.4 MB/s (695–1253) | +16.2% | **2076.9 MB/s (1843–2134)** | 1700.4 MB/s (1382–1874) | +22.1% | 11.39 / 1.97 ms |
| `vless-tls-vision` | **601.1 MB/s (493–822)** | 636.5 MB/s (417–674) | -5.6% | **837.4 MB/s (796–844)** | 883.2 MB/s (835–895) | -5.2% | 4.63 / 2.93 ms |
| `trojan-tls` | **549.3 MB/s (310–591)** | 511.9 MB/s (407–808) | +7.3% | **829.9 MB/s (756–860)** | 805.3 MB/s (788–868) | +3.1% | 14.44 / 3.02 ms |
| `hysteria2` | **112.1 MB/s (107–128)** | 93.6 MB/s (80–100) | +19.8% | **133.6 MB/s (132–139)** | 71.6 MB/s (68–73) | +86.5% | 2.18 / 2.24 ms |
| `snell-v6` | **755.5 MB/s (691–854)** | 446.7 MB/s (333–679) | +69.1% | **1161.4 MB/s (1058–1174)** | 1060.9 MB/s (993–1071) | +9.5% | 2.11 / 2.15 ms |
| `vmess` | **544.9 MB/s (151–800)** | - | - | **754.7 MB/s (670–762)** | - | - | 1.89 / - ms |
| `anytls` | **737.4 MB/s (479–767)** | - | - | **761.1 MB/s (742–829)** | - | - | 1.67 / - ms |
| `tuic` | **118.3 MB/s (110–125)** | - | - | **136.1 MB/s (136–144)** | - | - | 11.60 / - ms |
| `http` | **1411.2 MB/s (823–2046)** | - | - | **2102.9 MB/s (1851–2168)** | - | - | 1.80 / - ms |
| `socks` | **866.6 MB/s (734–1279)** | - | - | **2116.6 MB/s (1916–2143)** | - | - | 2.12 / - ms |
