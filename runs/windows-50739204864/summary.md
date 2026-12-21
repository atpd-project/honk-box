## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **784.4 MB/s (576–847)** | 456.3 MB/s (275–539) | +71.9% | **815.5 MB/s (744–935)** | 787.2 MB/s (767–832) | +3.6% | 1.61 (1.33c) / 2.05 (1.69c) | 2.05 (1.62c) / 1.73 (1.37c) | 1.33 / 1.89 ms |
| `ss-chacha20` | **672.1 MB/s (528–700)** | 345.3 MB/s (294–451) | +94.6% | **802.5 MB/s (737–840)** | 706.9 MB/s (610–745) | +13.5% | 1.95 (1.53c) / 2.03 (1.59c) | 2.59 (1.79c) / 1.73 (1.20c) | 1.34 / 11.88 ms |
| `ss-2022` | **735.9 MB/s (590–1031)** | 486.9 MB/s (429–628) | +51.1% | **1338.6 MB/s (1179–1454)** | 1359.5 MB/s (1253–1592) | -1.5% | 0.68 (0.91c) / 1.15 (1.53c) | 0.88 (1.21c) / 0.81 (1.11c) | 1.85 / 1.58 ms |
| `vless-plain` | **1196.5 MB/s (1125–1429)** | 839.9 MB/s (531–2459) | +42.4% | **2304.2 MB/s (2082–2332)** | 3168.7 MB/s (2620–3386) | -27.3% | 0.20 (0.44c) / 0.56 (1.27c) | 0.34 (1.05c) / 0.37 (1.13c) | 1.22 / 1.45 ms |
| `vless-tls-vision` | **690.4 MB/s (593–825)** | 402.2 MB/s (336–530) | +71.6% | **961.1 MB/s (935–1007)** | 853.8 MB/s (826–912) | +12.6% | 1.64 (1.58c) / 1.64 (1.58c) | 2.03 (1.75c) / 1.56 (1.35c) | 4.00 / 12.99 ms |
| `trojan-tls` | **684.1 MB/s (661–912)** | 441.4 MB/s (336–554) | +55.0% | **1061.6 MB/s (987–1067)** | 880.8 MB/s (834–916) | +20.5% | 1.37 (1.43c) / 1.47 (1.53c) | 1.85 (1.62c) / 1.44 (1.26c) | 3.85 / 2.53 ms |
| `hysteria2` | **106.2 MB/s (101–116)** | 76.4 MB/s (67–97) | +38.9% | **153.0 MB/s (148–154)** | 131.0 MB/s (130–137) | +16.8% | 6.25 (0.95c) / 11.04 (1.67c) | 11.47 (1.51c) / 9.08 (1.20c) | 1.32 / 1.58 ms |
| `snell-v6` | **808.1 MB/s (690–1050)** | 340.1 MB/s (320–438) | +137.6% | **1503.5 MB/s (1344–1550)** | 657.8 MB/s (623–671) | +128.6% | 0.90 (1.33c) / 1.29 (1.90c) | 2.98 (1.93c) / 1.59 (1.03c) | 1.58 / 1.91 ms |
| `vmess` | **603.7 MB/s (338–857)** | 403.8 MB/s (294–504) | +49.5% | **865.6 MB/s (795–883)** | 561.6 MB/s (539–586) | +54.1% ⚠️ | 1.83 (1.56c) / 2.17 (1.85c) | 2.17 (1.22c) / 2.05 (1.15c) | 1.41 / 1.78 ms |
| `anytls` | **644.1 MB/s (356–930)** | 685.1 MB/s (629–717) | -6.0% | **1042.4 MB/s (981–1064)** | 917.2 MB/s (789–930) | +13.6% | 1.22 (1.26c) / 1.98 (2.04c) | 1.32 (1.16c) / 1.49 (1.32c) | 1.15 / 1.30 ms |
| `tuic` | **115.4 MB/s (106–124)** | 129.6 MB/s (116–141) | -10.9% | **152.3 MB/s (149–155)** | 130.0 MB/s (124–143) | +17.2% | 6.30 (0.96c) / 10.96 (1.67c) | 10.43 (1.38c) / 8.11 (1.07c) | 1.31 / 1.74 ms |
| `http` | **2709.0 MB/s (1554–3159)** | 440.1 MB/s (338–955) | +515.5% | **2762.2 MB/s (2666–3286)** | 1442.4 MB/s (1162–2369) | +91.5% ⚠️ | 0.37 (1.06c) / 0.54 (1.55c) | 0.34 (0.52c) / 0.46 (0.70c) | 1.24 / 1.64 ms |
| `socks` | **2984.7 MB/s (1064–3156)** | 1033.4 MB/s (503–1989) | +188.8% | **2423.5 MB/s (2213–3183)** | 3072.9 MB/s (1417–3215) | -21.1% | 0.34 (0.88c) / 0.39 (1.00c) | 0.51 (1.16c) / 0.37 (0.83c) | 1.30 / 1.46 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.52 / 0.73 ms | 1.33 / 1.89 ms | 12.04 / 25.79 ms |
| `ss-chacha20` | 0.51 / 10.76 ms | 1.34 / 11.88 ms | 11.57 / 16.44 ms |
| `ss-2022` | 0.65 / 0.70 ms | 1.85 / 1.58 ms | 12.61 / 25.84 ms |
| `vless-plain` | 0.47 / 0.61 ms | 1.22 / 1.45 ms | 11.83 / 21.51 ms |
| `vless-tls-vision` | 3.11 / 12.00 ms | 4.00 / 12.99 ms | 14.62 / 16.40 ms |
| `trojan-tls` | 3.08 / 1.65 ms | 3.85 / 2.53 ms | 14.25 / 24.99 ms |
| `hysteria2` | 0.32 / 0.43 ms | 1.32 / 1.58 ms | 11.81 / 27.22 ms |
| `snell-v6` | 0.57 / 0.66 ms | 1.58 / 1.91 ms | 12.04 / 22.78 ms |
| `vmess` | 0.55 / 0.69 ms | 1.41 / 1.78 ms | 11.90 / 22.74 ms |
| `anytls` | 0.31 / 0.42 ms | 1.15 / 1.30 ms | 11.66 / 1.40 ms |
| `tuic` | 0.37 / 0.52 ms | 1.31 / 1.74 ms | 1.39 / 24.45 ms |
| `http` | 0.60 / 0.82 ms | 1.24 / 1.64 ms | 1.33 / 25.58 ms |
| `socks` | 0.88 / 0.98 ms | 1.30 / 1.46 ms | 11.92 / 16.38 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **784.4 MB/s (576–847)** | 660.5 MB/s (571–827) | +18.8% | **815.5 MB/s (744–935)** | 785.1 MB/s (713–919) | +3.9% | 1.61 (1.33c) / 2.05 (1.69c) | 2.05 (1.65c) / 1.37 (1.10c) | 1.33 / 1.36 ms |
| `ss-chacha20` | **672.1 MB/s (528–700)** | 664.0 MB/s (462–774) | +1.2% | **802.5 MB/s (737–840)** | 740.1 MB/s (685–796) | +8.4% | 1.95 (1.53c) / 2.03 (1.59c) | 1.98 (1.45c) / 2.00 (1.47c) | 1.34 / 1.44 ms |
| `ss-2022` | **735.9 MB/s (590–1031)** | 699.6 MB/s (592–806) | +5.2% | **1338.6 MB/s (1179–1454)** | 1701.7 MB/s (1093–1724) | -21.3% | 0.68 (0.91c) / 1.15 (1.53c) | 0.85 (1.30c) / 0.90 (1.37c) | 1.85 / 1.37 ms |
| `vless-plain` | **1196.5 MB/s (1125–1429)** | 795.5 MB/s (733–1214) | +50.4% | **2304.2 MB/s (2082–2332)** | 2619.7 MB/s (2149–3247) | -12.0% | 0.20 (0.44c) / 0.56 (1.27c) | 0.39 (1.01c) / 0.44 (1.14c) | 1.22 / 1.26 ms |
| `vless-tls-vision` | **690.4 MB/s (593–825)** | 531.3 MB/s (390–602) | +29.9% | **961.1 MB/s (935–1007)** | 968.4 MB/s (773–1007) | -0.8% | 1.64 (1.58c) / 1.64 (1.58c) | 1.47 (1.36c) / 1.71 (1.59c) | 4.00 / 2.11 ms |
| `trojan-tls` | **684.1 MB/s (661–912)** | 873.0 MB/s (441–881) | -21.6% | **1061.6 MB/s (987–1067)** | 988.8 MB/s (838–992) | +7.4% | 1.37 (1.43c) / 1.47 (1.53c) | 1.29 (1.22c) / 1.78 (1.67c) | 3.85 / 2.06 ms |
| `hysteria2` | **106.2 MB/s (101–116)** | 90.0 MB/s (78–97) | +17.9% | **153.0 MB/s (148–154)** | 74.8 MB/s (73–76) | +104.4% | 6.25 (0.95c) / 11.04 (1.67c) | 18.21 (1.36c) / 15.85 (1.18c) | 1.32 / 1.33 ms |
| `snell-v6` | **808.1 MB/s (690–1050)** | 795.1 MB/s (472–897) | +1.6% | **1503.5 MB/s (1344–1550)** | 1222.2 MB/s (1171–1332) | +23.0% | 0.90 (1.33c) / 1.29 (1.90c) | 1.15 (1.42c) / 1.39 (1.73c) | 1.58 / 1.66 ms |
| `vmess` | **603.7 MB/s (338–857)** | N/A | N/A | **865.6 MB/s (795–883)** | N/A | N/A | 1.83 (1.56c) / 2.17 (1.85c) | N/A | 1.41 / N/A ms |
| `anytls` | **644.1 MB/s (356–930)** | N/A | N/A | **1042.4 MB/s (981–1064)** | N/A | N/A | 1.22 (1.26c) / 1.98 (2.04c) | N/A | 1.15 / N/A ms |
| `tuic` | **115.4 MB/s (106–124)** | N/A | N/A | **152.3 MB/s (149–155)** | N/A | N/A | 6.30 (0.96c) / 10.96 (1.67c) | N/A | 1.31 / N/A ms |
| `http` | **2709.0 MB/s (1554–3159)** | N/A | N/A | **2762.2 MB/s (2666–3286)** | N/A | N/A | 0.37 (1.06c) / 0.54 (1.55c) | N/A | 1.24 / N/A ms |
| `socks` | **2984.7 MB/s (1064–3156)** | N/A | N/A | **2423.5 MB/s (2213–3183)** | N/A | N/A | 0.34 (0.88c) / 0.39 (1.00c) | N/A | 1.30 / N/A ms |
