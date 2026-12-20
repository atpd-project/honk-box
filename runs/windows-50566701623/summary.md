## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.94 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **531.3 MB/s (396–629)** | 321.1 MB/s (264–395) | +65.5% | **665.5 MB/s (624–680)** | 562.6 MB/s (549–574) | +18.3% | 2.15 (1.40c) / 2.61 (1.71c) | 3.10 (1.75c) / 2.27 (1.28c) | 11.91 / 2.13 ms |
| `ss-chacha20` | **520.4 MB/s (450–621)** | 292.2 MB/s (266–335) | +78.1% | **628.1 MB/s (603–643)** | 517.9 MB/s (500–535) | +21.3% | 2.56 (1.59c) / 2.76 (1.72c) | 3.47 (1.78c) / 2.37 (1.22c) | 1.96 / 1.91 ms |
| `ss-2022` | **1054.9 MB/s (610–1083)** | 432.9 MB/s (246–820) | +143.7% | **1284.3 MB/s (1204–1341)** | 1119.2 MB/s (878–1226) | +14.8% | 1.00 (1.28c) / 1.29 (1.66c) | 1.37 (1.46c) / 0.95 (1.02c) | 1.71 / 1.86 ms |
| `vless-plain` | **1367.3 MB/s (916–1543)** | 1103.4 MB/s (567–2204) | +23.9% | **2614.6 MB/s (2185–2684)** | 2403.6 MB/s (2218–2485) | +8.8% | 0.41 (1.03c) / 0.61 (1.51c) | 0.64 (1.50c) / 0.61 (1.44c) | 1.70 / 1.87 ms |
| `vless-tls-vision` | **464.4 MB/s (256–525)** | 377.0 MB/s (299–398) | +23.2% | **655.5 MB/s (581–660)** | 611.8 MB/s (604–655) | +7.1% | 2.10 (1.32c) / 1.93 (1.21c) | 2.69 (1.66c) / 2.12 (1.32c) | 5.65 / 3.12 ms |
| `trojan-tls` | **451.6 MB/s (411–646)** | 353.6 MB/s (336–391) | +27.7% | **772.5 MB/s (745–789)** | 622.1 MB/s (586–659) | +24.2% | 1.85 (1.42c) / 2.20 (1.69c) | 2.78 (1.74c) / 1.90 (1.19c) | 4.96 / 3.04 ms |
| `hysteria2` | **100.0 MB/s (98–106)** | 94.0 MB/s (91–95) | +6.4% | **110.0 MB/s (106–111)** | 90.1 MB/s (89–91) | +22.0% | 8.91 (0.98c) / 16.80 (1.84c) | 21.68 (1.95c) / 13.60 (1.23c) | 1.76 / 1.91 ms |
| `snell-v6` | **825.2 MB/s (634–888)** | 313.4 MB/s (266–330) | +163.3% | **1085.2 MB/s (1017–1109)** | 488.6 MB/s (482–507) | +122.1% | 1.39 (1.49c) / 1.47 (1.57c) | 4.00 (1.97c) / 1.95 (0.96c) | 2.05 / 2.33 ms |
| `vmess` | **500.0 MB/s (426–525)** | 332.3 MB/s (261–346) | +50.4% | **600.5 MB/s (571–621)** | 540.5 MB/s (529–560) | +11.1% | 2.44 (1.46c) / 2.98 (1.78c) | 3.20 (1.74c) / 2.39 (1.30c) | 1.80 / 2.00 ms |
| `anytls` | **555.9 MB/s (492–771)** | 511.1 MB/s (450–520) | +8.8% | **767.4 MB/s (714–780)** | 903.4 MB/s (855–942) | -15.1% | 1.81 (1.36c) / 2.64 (1.99c) | 1.76 (1.59c) / 1.83 (1.66c) | 1.51 / 1.68 ms |
| `tuic` | **109.0 MB/s (108–113)** | 91.3 MB/s (89–96) | +19.3% | **114.8 MB/s (112–124)** | 89.6 MB/s (89–91) | +28.1% | 8.25 (0.96c) / 14.40 (1.67c) | 22.17 (1.99c) / 14.11 (1.27c) | 1.69 / 1.89 ms |
| `http` | **1092.0 MB/s (991–2310)** | 1909.5 MB/s (1531–2226) | -42.8% | **2545.6 MB/s (1940–2795)** | 2156.4 MB/s (1904–2306) | +18.0% | 0.32 (0.77c) / 0.73 (1.77c) | 0.41 (0.89c) / 0.29 (0.63c) | 1.72 / 1.85 ms |
| `socks` | **1341.5 MB/s (927–1469)** | 1601.0 MB/s (1150–2001) | -16.2% | **2540.7 MB/s (2220–2615)** | 2404.8 MB/s (1927–2482) | +5.7% | 0.29 (0.73c) / 0.73 (1.81c) | 0.41 (0.95c) / 0.61 (1.39c) | 1.68 / 1.93 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 10.75 / 0.82 ms | 11.91 / 2.13 ms | 12.53 / 23.85 ms |
| `ss-chacha20` | 0.74 / 0.75 ms | 1.96 / 1.91 ms | 12.35 / 22.30 ms |
| `ss-2022` | 0.68 / 0.83 ms | 1.71 / 1.86 ms | 11.84 / 24.36 ms |
| `vless-plain` | 0.67 / 0.79 ms | 1.70 / 1.87 ms | 12.07 / 25.65 ms |
| `vless-tls-vision` | 4.48 / 1.98 ms | 5.65 / 3.12 ms | 15.58 / 26.28 ms |
| `trojan-tls` | 4.01 / 1.98 ms | 4.96 / 3.04 ms | 15.44 / 21.53 ms |
| `hysteria2` | 0.42 / 0.49 ms | 1.76 / 1.91 ms | 12.15 / 20.23 ms |
| `snell-v6` | 0.75 / 0.81 ms | 2.05 / 2.33 ms | 12.22 / 15.45 ms |
| `vmess` | 0.67 / 0.77 ms | 1.80 / 2.00 ms | 12.42 / 19.68 ms |
| `anytls` | 0.41 / 0.51 ms | 1.51 / 1.68 ms | 11.61 / 23.75 ms |
| `tuic` | 0.47 / 0.50 ms | 1.69 / 1.89 ms | 11.73 / 15.99 ms |
| `http` | 0.83 / 0.97 ms | 1.72 / 1.85 ms | 12.16 / 20.35 ms |
| `socks` | 1.12 / 1.33 ms | 1.68 / 1.93 ms | 1.79 / 2.17 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **531.3 MB/s (396–629)** | 584.8 MB/s (312–693) | -9.1% | **665.5 MB/s (624–680)** | 677.4 MB/s (644–691) | -1.8% | 2.15 (1.40c) / 2.61 (1.71c) | 2.66 (1.77c) / 2.08 (1.38c) | 11.91 / 1.78 ms |
| `ss-chacha20` | **520.4 MB/s (450–621)** | 574.9 MB/s (490–663) | -9.5% | **628.1 MB/s (603–643)** | 631.9 MB/s (582–645) | -0.6% | 2.56 (1.59c) / 2.76 (1.72c) | 2.56 (1.59c) / 2.76 (1.71c) | 1.96 / 1.75 ms |
| `ss-2022` | **1054.9 MB/s (610–1083)** | 750.4 MB/s (568–957) | +40.6% | **1284.3 MB/s (1204–1341)** | 1339.8 MB/s (1235–1361) | -4.1% | 1.00 (1.28c) / 1.29 (1.66c) | 1.17 (1.54c) / 1.15 (1.51c) | 1.71 / 1.76 ms |
| `vless-plain` | **1367.3 MB/s (916–1543)** | 876.5 MB/s (402–1384) | +56.0% | **2614.6 MB/s (2185–2684)** | 2162.8 MB/s (1553–2216) | +20.9% | 0.41 (1.03c) / 0.61 (1.51c) | 0.61 (1.21c) / 0.37 (0.72c) | 1.70 / 1.70 ms |
| `vless-tls-vision` | **464.4 MB/s (256–525)** | 608.5 MB/s (531–725) | -23.7% | **655.5 MB/s (581–660)** | 747.0 MB/s (685–748) | -12.2% | 2.10 (1.32c) / 1.93 (1.21c) | 2.27 (1.64c) / 2.29 (1.66c) | 5.65 / 2.61 ms |
| `trojan-tls` | **451.6 MB/s (411–646)** | 633.7 MB/s (387–673) | -28.7% | **772.5 MB/s (745–789)** | 754.7 MB/s (650–770) | +2.4% | 1.85 (1.42c) / 2.20 (1.69c) | 2.12 (1.55c) / 2.42 (1.76c) | 4.96 / 2.62 ms |
| `hysteria2` | **100.0 MB/s (98–106)** | 69.4 MB/s (64–81) | +44.1% | **110.0 MB/s (106–111)** | 52.0 MB/s (50–56) | +111.5% | 8.91 (0.98c) / 16.80 (1.84c) | 28.32 (1.48c) / 23.71 (1.24c) | 1.76 / 1.91 ms |
| `snell-v6` | **825.2 MB/s (634–888)** | 536.2 MB/s (459–674) | +53.9% | **1085.2 MB/s (1017–1109)** | 946.1 MB/s (836–964) | +14.7% | 1.39 (1.49c) / 1.47 (1.57c) | 1.88 (1.73c) / 1.83 (1.69c) | 2.05 / 2.58 ms |
| `vmess` | **500.0 MB/s (426–525)** | N/A | N/A | **600.5 MB/s (571–621)** | N/A | N/A | 2.44 (1.46c) / 2.98 (1.78c) | N/A | 1.80 / N/A ms |
| `anytls` | **555.9 MB/s (492–771)** | N/A | N/A | **767.4 MB/s (714–780)** | N/A | N/A | 1.81 (1.36c) / 2.64 (1.99c) | N/A | 1.51 / N/A ms |
| `tuic` | **109.0 MB/s (108–113)** | N/A | N/A | **114.8 MB/s (112–124)** | N/A | N/A | 8.25 (0.96c) / 14.40 (1.67c) | N/A | 1.69 / N/A ms |
| `http` | **1092.0 MB/s (991–2310)** | N/A | N/A | **2545.6 MB/s (1940–2795)** | N/A | N/A | 0.32 (0.77c) / 0.73 (1.77c) | N/A | 1.72 / N/A ms |
| `socks` | **1341.5 MB/s (927–1469)** | N/A | N/A | **2540.7 MB/s (2220–2615)** | N/A | N/A | 0.29 (0.73c) / 0.73 (1.81c) | N/A | 1.68 / N/A ms |
