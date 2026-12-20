## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.94 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **630.0 MB/s (514–886)** | 294.4 MB/s (258–380) | +114.0% | **897.1 MB/s (809–931)** | 762.3 MB/s (645–822) | +17.7% | 6.78 / 13.75 ms |
| `ss-chacha20` | **551.2 MB/s (542–598)** | 341.6 MB/s (282–389) | +61.3% | **724.4 MB/s (713–727)** | 658.8 MB/s (626–677) | +10.0% | 1.72 / 7.53 ms |
| `ss-2022` | **884.2 MB/s (837–1003)** | 402.1 MB/s (342–427) | +119.9% | **1398.9 MB/s (1140–1451)** | 1309.7 MB/s (880–1420) | +6.8% | 1.84 / 2.28 ms |
| `vless-plain` | **1156.6 MB/s (908–2007)** | 1103.0 MB/s (673–1604) | +4.9% | **2212.6 MB/s (2094–2264)** | 2077.1 MB/s (1513–2207) | +6.5% | 6.68 / 15.40 ms |
| `vless-tls-vision` | **468.5 MB/s (318–551)** | 532.2 MB/s (369–684) | -12.0% | **854.2 MB/s (823–918)** | 823.6 MB/s (811–858) | +3.7% | 14.36 / 12.96 ms |
| `trojan-tls` | **561.8 MB/s (348–648)** | 508.2 MB/s (477–697) | +10.5% | **950.6 MB/s (899–1000)** | 881.8 MB/s (785–887) | +7.8% | 14.14 / 3.04 ms |
| `hysteria2` | **109.7 MB/s (106–112)** | 103.1 MB/s (87–104) | +6.4% | **141.4 MB/s (137–150)** | 156.8 MB/s (152–160) | -9.8% | 11.74 / 2.00 ms |
| `snell-v6` | **723.1 MB/s (537–965)** | 368.7 MB/s (319–507) | +96.1% | **1198.2 MB/s (1029–1224)** | 676.7 MB/s (642–738) | +77.1% | 11.92 / 15.82 ms |
| `vmess` | **669.5 MB/s (516–896)** | 357.1 MB/s (205–452) | +87.5% | **843.2 MB/s (803–865)** | 783.9 MB/s (741–839) | +7.6% | 2.08 / 15.41 ms |
| `anytls` | **631.0 MB/s (600–910)** | 622.1 MB/s (579–861) | +1.4% | **907.6 MB/s (898–980)** | 1117.4 MB/s (1022–1210) | -18.8% | 2.71 / 1.69 ms |
| `tuic` | **110.0 MB/s (107–116)** | 91.3 MB/s (77–117) | +20.5% | **135.7 MB/s (131–149)** | 156.8 MB/s (155–160) | -13.5% | 11.64 / 1.87 ms |
| `http` | **1323.1 MB/s (1025–2087)** | 673.6 MB/s (623–781) | +96.4% | **2112.6 MB/s (1974–2339)** | 2020.1 MB/s (1638–2071) | +4.6% | 1.79 / 13.71 ms |
| `socks` | **1313.3 MB/s (1233–2080)** | 727.2 MB/s (576–1019) | +80.6% | **2288.9 MB/s (2209–2414)** | 2147.1 MB/s (1644–2161) | +6.6% | 11.89 / 15.25 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 5.70 / 12.49 ms | 6.78 / 13.75 ms |
| `ss-chacha20` | 0.65 / 6.18 ms | 1.72 / 7.53 ms |
| `ss-2022` | 0.72 / 0.99 ms | 1.84 / 2.28 ms |
| `vless-plain` | 5.63 / 14.27 ms | 6.68 / 15.40 ms |
| `vless-tls-vision` | 13.24 / 11.86 ms | 14.36 / 12.96 ms |
| `trojan-tls` | 13.07 / 1.90 ms | 14.14 / 3.04 ms |
| `hysteria2` | 10.47 / 0.56 ms | 11.74 / 2.00 ms |
| `snell-v6` | 10.76 / 14.30 ms | 11.92 / 15.82 ms |
| `vmess` | 0.67 / 14.27 ms | 2.08 / 15.41 ms |
| `anytls` | 0.79 / 0.51 ms | 2.71 / 1.69 ms |
| `tuic` | 10.41 / 0.49 ms | 11.64 / 1.87 ms |
| `http` | 0.89 / 12.83 ms | 1.79 / 13.71 ms |
| `socks` | 11.28 / 14.67 ms | 11.89 / 15.25 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **630.0 MB/s (514–886)** | 508.0 MB/s (343–691) | +24.0% | **897.1 MB/s (809–931)** | 884.6 MB/s (835–954) | +1.4% | 6.78 / 13.97 ms |
| `ss-chacha20` | **551.2 MB/s (542–598)** | 596.8 MB/s (421–621) | -7.6% | **724.4 MB/s (713–727)** | 763.4 MB/s (721–774) | -5.1% | 1.72 / 12.85 ms |
| `ss-2022` | **884.2 MB/s (837–1003)** | 814.9 MB/s (611–1053) | +8.5% | **1398.9 MB/s (1140–1451)** | 1409.5 MB/s (1154–1535) | -0.7% | 1.84 / 12.90 ms |
| `vless-plain` | **1156.6 MB/s (908–2007)** | 993.9 MB/s (720–1821) | +16.4% | **2212.6 MB/s (2094–2264)** | 1908.7 MB/s (1412–2060) | +15.9% | 6.68 / 12.97 ms |
| `vless-tls-vision` | **468.5 MB/s (318–551)** | 443.7 MB/s (326–690) | +5.6% | **854.2 MB/s (823–918)** | 974.4 MB/s (784–992) | -12.3% | 14.36 / 2.47 ms |
| `trojan-tls` | **561.8 MB/s (348–648)** | 566.7 MB/s (187–988) | -0.9% | **950.6 MB/s (899–1000)** | 930.9 MB/s (874–1013) | +2.1% | 14.14 / 2.54 ms |
| `hysteria2` | **109.7 MB/s (106–112)** | 86.0 MB/s (82–97) | +27.6% | **141.4 MB/s (137–150)** | 76.9 MB/s (75–78) | +83.8% | 11.74 / 1.81 ms |
| `snell-v6` | **723.1 MB/s (537–965)** | 544.6 MB/s (341–889) | +32.8% | **1198.2 MB/s (1029–1224)** | 1177.4 MB/s (1110–1207) | +1.8% | 11.92 / 13.42 ms |
| `vmess` | **669.5 MB/s (516–896)** | - | - | **843.2 MB/s (803–865)** | - | - | 2.08 / - ms |
| `anytls` | **631.0 MB/s (600–910)** | - | - | **907.6 MB/s (898–980)** | - | - | 2.71 / - ms |
| `tuic` | **110.0 MB/s (107–116)** | - | - | **135.7 MB/s (131–149)** | - | - | 11.64 / - ms |
| `http` | **1323.1 MB/s (1025–2087)** | - | - | **2112.6 MB/s (1974–2339)** | - | - | 1.79 / - ms |
| `socks` | **1313.3 MB/s (1233–2080)** | - | - | **2288.9 MB/s (2209–2414)** | - | - | 11.89 / - ms |
