## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.93 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **631.3 MB/s (248–896)** | 399.8 MB/s (360–490) | +57.9% | **1001.1 MB/s (906–1012)** | 781.6 MB/s (726–815) | +28.1% | 1.53 / 15.83 ms |
| `ss-chacha20` | **680.7 MB/s (583–779)** | 288.5 MB/s (213–428) | +136.0% | **809.3 MB/s (715–827)** | 635.0 MB/s (611–666) | +27.4% | 1.61 / 15.55 ms |
| `ss-2022` | **1443.9 MB/s (802–1549)** | 294.1 MB/s (277–498) | +390.9% | **1660.6 MB/s (1537–1693)** | 1255.5 MB/s (1022–1500) | +32.3% | 1.49 / 14.29 ms |
| `vless-plain` | **1237.9 MB/s (1019–1697)** | 669.2 MB/s (413–1079) | +85.0% | **2054.7 MB/s (1773–2481)** | 2238.1 MB/s (1720–2428) | -8.2% | 11.29 / 15.69 ms |
| `vless-tls-vision` | **682.9 MB/s (508–828)** | 497.7 MB/s (422–667) | +37.2% | **1037.9 MB/s (1008–1067)** | 845.6 MB/s (771–932) | +22.7% | 3.93 / 14.02 ms |
| `trojan-tls` | **742.0 MB/s (706–907)** | 558.0 MB/s (418–659) | +33.0% | **1121.7 MB/s (1033–1152)** | 891.4 MB/s (873–934) | +25.8% | 3.84 / 14.68 ms |
| `hysteria2` | **111.0 MB/s (105–116)** | 87.9 MB/s (85–107) | +26.2% | **146.5 MB/s (143–149)** | 153.4 MB/s (152–155) | -4.5% | 11.23 / 13.78 ms |
| `snell-v6` | **811.0 MB/s (661–1088)** | 368.8 MB/s (354–453) | +119.9% | **1268.1 MB/s (1174–1324)** | 726.8 MB/s (648–742) | +74.5% | 6.82 / 13.78 ms |
| `vmess` | **698.8 MB/s (565–711)** | 318.6 MB/s (267–399) | +119.4% | **928.5 MB/s (860–942)** | 810.2 MB/s (689–854) | +14.6% | 1.59 / 15.10 ms |
| `anytls` | **712.9 MB/s (609–908)** | 765.1 MB/s (639–841) | -6.8% | **1022.5 MB/s (916–1048)** | 1157.4 MB/s (1143–1278) | -11.6% | 1.42 / 1.59 ms |
| `tuic` | **119.5 MB/s (118–122)** | 93.1 MB/s (78–109) | +28.3% | **149.3 MB/s (147–155)** | 153.9 MB/s (149–157) | -3.0% | 11.45 / 2.06 ms |
| `http` | **2134.8 MB/s (953–2490)** | 522.0 MB/s (437–664) | +308.9% | **2449.6 MB/s (2130–2590)** | 1498.6 MB/s (1172–1748) | +63.5% | 1.49 / 15.27 ms |
| `socks` | **1346.7 MB/s (963–2326)** | 691.8 MB/s (485–1505) | +94.7% | **2079.8 MB/s (2054–2521)** | 1826.9 MB/s (1586–1933) | +13.8% | 1.60 / 1.92 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.58 / 14.62 ms | 1.53 / 15.83 ms |
| `ss-chacha20` | 0.62 / 14.48 ms | 1.61 / 15.55 ms |
| `ss-2022` | 0.56 / 13.21 ms | 1.49 / 14.29 ms |
| `vless-plain` | 10.28 / 14.58 ms | 11.29 / 15.69 ms |
| `vless-tls-vision` | 2.96 / 12.95 ms | 3.93 / 14.02 ms |
| `trojan-tls` | 2.92 / 13.59 ms | 3.84 / 14.68 ms |
| `hysteria2` | 9.98 / 12.40 ms | 11.23 / 13.78 ms |
| `snell-v6` | 5.45 / 12.38 ms | 6.82 / 13.78 ms |
| `vmess` | 0.59 / 14.00 ms | 1.59 / 15.10 ms |
| `anytls` | 0.40 / 0.47 ms | 1.42 / 1.59 ms |
| `tuic` | 10.28 / 0.52 ms | 11.45 / 2.06 ms |
| `http` | 0.70 / 14.39 ms | 1.49 / 15.27 ms |
| `socks` | 1.03 / 1.37 ms | 1.60 / 1.92 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **631.3 MB/s (248–896)** | 850.6 MB/s (482–921) | -25.8% | **1001.1 MB/s (906–1012)** | 927.1 MB/s (903–978) | +8.0% | 1.53 / 1.78 ms |
| `ss-chacha20` | **680.7 MB/s (583–779)** | 491.4 MB/s (350–558) | +38.5% | **809.3 MB/s (715–827)** | 747.9 MB/s (705–777) | +8.2% | 1.61 / 1.71 ms |
| `ss-2022` | **1443.9 MB/s (802–1549)** | 654.2 MB/s (546–1013) | +120.7% | **1660.6 MB/s (1537–1693)** | 1398.9 MB/s (1326–1552) | +18.7% | 1.49 / 1.67 ms |
| `vless-plain` | **1237.9 MB/s (1019–1697)** | 696.2 MB/s (382–1143) | +77.8% | **2054.7 MB/s (1773–2481)** | 1910.7 MB/s (1348–2162) | +7.5% | 11.29 / 6.83 ms |
| `vless-tls-vision` | **682.9 MB/s (508–828)** | 616.1 MB/s (462–956) | +10.8% | **1037.9 MB/s (1008–1067)** | 1000.9 MB/s (918–1017) | +3.7% | 3.93 / 2.77 ms |
| `trojan-tls` | **742.0 MB/s (706–907)** | 995.6 MB/s (814–1032) | -25.5% | **1121.7 MB/s (1033–1152)** | 1015.0 MB/s (933–1045) | +10.5% | 3.84 / 8.34 ms |
| `hysteria2` | **111.0 MB/s (105–116)** | 85.7 MB/s (78–97) | +29.5% | **146.5 MB/s (143–149)** | 78.4 MB/s (77–83) | +86.9% | 11.23 / 7.98 ms |
| `snell-v6` | **811.0 MB/s (661–1088)** | 926.2 MB/s (341–963) | -12.4% | **1268.1 MB/s (1174–1324)** | 1239.2 MB/s (1089–1255) | +2.3% | 6.82 / 2.12 ms |
| `vmess` | **698.8 MB/s (565–711)** | - | - | **928.5 MB/s (860–942)** | - | - | 1.59 / - ms |
| `anytls` | **712.9 MB/s (609–908)** | - | - | **1022.5 MB/s (916–1048)** | - | - | 1.42 / - ms |
| `tuic` | **119.5 MB/s (118–122)** | - | - | **149.3 MB/s (147–155)** | - | - | 11.45 / - ms |
| `http` | **2134.8 MB/s (953–2490)** | - | - | **2449.6 MB/s (2130–2590)** | - | - | 1.49 / - ms |
| `socks` | **1346.7 MB/s (963–2326)** | - | - | **2079.8 MB/s (2054–2521)** | - | - | 1.60 / - ms |
