## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **973.1 MB/s (846–1023)** | 475.4 MB/s (297–524) | +104.7% | **1298.9 MB/s (1195–1337)** | 1035.3 MB/s (904–1058) | +25.5% | 1.05 (1.33c) / 1.37 (1.74c) | 1.61 (1.60c) / 1.20 (1.19c) | 1.07 / 14.56 ms |
| `ss-chacha20` | **718.0 MB/s (624–746)** | 445.3 MB/s (387–630) | +61.2% | **1192.9 MB/s (1112–1221)** | 972.5 MB/s (964–1004) | +22.7% | 1.15 (1.34c) / 1.61 (1.89c) | 2.05 (2.00c) / 1.02 (1.00c) | 1.08 / 12.77 ms |
| `ss-2022` | **886.4 MB/s (744–1418)** | 462.7 MB/s (389–783) | +91.6% | **2361.2 MB/s (2252–2403)** | 1671.0 MB/s (1422–1853) | +41.3% | 0.51 (1.20c) / 0.64 (1.49c) | 0.73 (1.23c) / 0.71 (1.18c) | 1.12 / 15.58 ms |
| `vless-plain` | **1578.7 MB/s (1235–3797)** | 1726.0 MB/s (909–3455) | -8.5% | **4390.7 MB/s (3876–4487)** | 2957.1 MB/s (2897–3965) | +48.5% | 0.20 (0.83c) / 0.41 (1.76c) | 0.37 (1.19c) / 0.34 (1.11c) | 1.02 / 1.18 ms |
| `vless-tls-vision` | **715.3 MB/s (441–873)** | 636.2 MB/s (534–710) | +12.4% | **1407.2 MB/s (1380–1422)** | 1164.7 MB/s (1075–1264) | +20.8% | 0.88 (1.23c) / 1.10 (1.54c) | 1.34 (1.56c) / 1.25 (1.44c) | 2.76 / 15.12 ms |
| `trojan-tls` | **854.0 MB/s (764–1165)** | 721.2 MB/s (494–747) | +18.4% | **1414.0 MB/s (1237–1471)** | 1201.1 MB/s (1089–1298) | +17.7% | 0.76 (1.04c) / 1.15 (1.58c) | 1.47 (1.74c) / 0.95 (1.13c) | 3.34 / 2.28 ms |
| `hysteria2` | **45.2 MB/s (41–87)** | 31.0 MB/s (28–44) | +45.7% | **153.1 MB/s (123–157)** | 139.9 MB/s (109–146) | +9.5% | 4.66 (0.68c) / 7.91 (1.16c) | 9.62 (1.27c) / 6.25 (0.82c) | 1.07 / 14.23 ms |
| `snell-v6` | **651.5 MB/s (543–868)** | 424.6 MB/s (259–644) | +53.4% | **1937.8 MB/s (1732–2113)** | 988.5 MB/s (912–1003) | +96.0% | 0.49 (0.93c) / 0.85 (1.63c) | 2.05 (1.99c) / 0.78 (0.76c) | 1.48 / 1.48 ms |
| `vmess` | **1129.0 MB/s (706–1213)** | 499.5 MB/s (266–719) | +126.0% | **1236.8 MB/s (1158–1248)** | 1046.8 MB/s (989–1098) | +18.1% | 1.27 (1.54c) / 1.39 (1.69c) | 1.61 (1.68c) / 1.05 (1.10c) | 1.08 / 1.23 ms |
| `anytls` | **753.5 MB/s (564–939)** | 1026.2 MB/s (667–1074) | -26.6% | **1436.2 MB/s (1344–1457)** | 1661.0 MB/s (1610–1750) | -13.5% | 1.00 (1.42c) / 1.34 (1.91c) | 0.76 (1.26c) / 1.05 (1.75c) | 11.24 / 11.66 ms |
| `tuic` | **50.0 MB/s (43–75)** | 29.9 MB/s (24–36) | +67.2% | **156.9 MB/s (155–160)** | 138.3 MB/s (138–144) | +13.5% | 4.69 (0.74c) / 8.74 (1.37c) | 9.67 (1.35c) / 6.98 (0.98c) | 1.07 / 1.62 ms |
| `http` | **4010.9 MB/s (1458–4444)** | 869.0 MB/s (519–3816) | +361.6% | **4268.6 MB/s (3522–4330)** | 3966.2 MB/s (2463–4159) | +7.6% | 0.27 (1.07c) / 0.44 (1.76c) | 0.20 (0.70c) / 0.56 (2.00c) | 6.06 / 7.07 ms |
| `socks` | **1680.8 MB/s (891–2770)** | 903.6 MB/s (482–3025) | +86.0% | **4127.5 MB/s (3204–4224)** | 3818.3 MB/s (1707–4196) | +8.1% | 0.15 (0.56c) / 0.49 (1.88c) | 0.27 (0.79c) / 0.32 (0.93c) | 2.36 / 13.60 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.41 / 13.50 ms | 1.07 / 14.56 ms | 11.59 / 15.99 ms |
| `ss-chacha20` | 0.44 / 11.79 ms | 1.08 / 12.77 ms | 11.93 / 23.82 ms |
| `ss-2022` | 0.42 / 14.55 ms | 1.12 / 15.58 ms | 11.48 / 27.01 ms |
| `vless-plain` | 0.39 / 0.50 ms | 1.02 / 1.18 ms | 11.56 / 16.30 ms |
| `vless-tls-vision` | 2.12 / 13.98 ms | 2.76 / 15.12 ms | 13.14 / 16.90 ms |
| `trojan-tls` | 2.68 / 1.46 ms | 3.34 / 2.28 ms | 13.59 / 21.66 ms |
| `hysteria2` | 0.27 / 13.16 ms | 1.07 / 14.23 ms | 11.40 / 16.29 ms |
| `snell-v6` | 0.53 / 0.49 ms | 1.48 / 1.48 ms | 11.57 / 15.87 ms |
| `vmess` | 0.39 / 0.48 ms | 1.08 / 1.23 ms | 11.72 / 19.19 ms |
| `anytls` | 10.39 / 10.83 ms | 11.24 / 11.66 ms | 12.22 / 16.05 ms |
| `tuic` | 0.30 / 0.47 ms | 1.07 / 1.62 ms | 11.77 / 25.51 ms |
| `http` | 5.38 / 6.21 ms | 6.06 / 7.07 ms | 11.90 / 16.12 ms |
| `socks` | 1.36 / 13.06 ms | 2.36 / 13.60 ms | 12.97 / 15.78 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **973.1 MB/s (846–1023)** | 545.7 MB/s (325–882) | +78.3% | **1298.9 MB/s (1195–1337)** | 1311.9 MB/s (1230–1340) | -1.0% | 1.05 (1.33c) / 1.37 (1.74c) | 0.93 (1.21c) / 1.37 (1.78c) | 1.07 / 13.33 ms |
| `ss-chacha20` | **718.0 MB/s (624–746)** | 699.3 MB/s (659–1009) | +2.7% | **1192.9 MB/s (1112–1221)** | 1139.9 MB/s (995–1184) | +4.6% | 1.15 (1.34c) / 1.61 (1.89c) | 1.29 (1.44c) / 1.34 (1.50c) | 1.08 / 1.44 ms |
| `ss-2022` | **886.4 MB/s (744–1418)** | 825.9 MB/s (395–846) | +7.3% | **2361.2 MB/s (2252–2403)** | 2097.5 MB/s (1870–2125) | +12.6% | 0.51 (1.20c) / 0.64 (1.49c) | 0.71 (1.45c) / 0.83 (1.70c) | 1.12 / 12.91 ms |
| `vless-plain` | **1578.7 MB/s (1235–3797)** | 907.5 MB/s (491–1325) | +74.0% | **4390.7 MB/s (3876–4487)** | 2828.6 MB/s (1713–3646) | +55.2% | 0.20 (0.83c) / 0.41 (1.76c) | 0.34 (0.91c) / 0.44 (1.17c) | 1.02 / 1.72 ms |
| `vless-tls-vision` | **715.3 MB/s (441–873)** | 640.8 MB/s (414–1127) | +11.6% | **1407.2 MB/s (1380–1422)** | 1320.9 MB/s (1239–1344) | +6.5% | 0.88 (1.23c) / 1.10 (1.54c) | 1.07 (1.41c) / 1.32 (1.73c) | 2.76 / 14.46 ms |
| `trojan-tls` | **854.0 MB/s (764–1165)** | 713.4 MB/s (659–780) | +19.7% | **1414.0 MB/s (1237–1471)** | 1342.1 MB/s (1265–1377) | +5.4% | 0.76 (1.04c) / 1.15 (1.58c) | 1.29 (1.72c) / 1.22 (1.63c) | 3.34 / 14.97 ms |
| `hysteria2` | **45.2 MB/s (41–87)** | 50.9 MB/s (45–55) | -11.2% | **153.1 MB/s (123–157)** | 67.9 MB/s (65–80) | +125.4% | 4.66 (0.68c) / 7.91 (1.16c) | 10.96 (0.77c) / 10.45 (0.73c) | 1.07 / 13.97 ms |
| `snell-v6` | **651.5 MB/s (543–868)** | 630.4 MB/s (352–830) | +3.4% | **1937.8 MB/s (1732–2113)** | 1730.5 MB/s (1587–1757) | +12.0% | 0.49 (0.93c) / 0.85 (1.63c) | 0.93 (1.58c) / 0.93 (1.58c) | 1.48 / 6.79 ms |
| `vmess` | **1129.0 MB/s (706–1213)** | N/A | N/A | **1236.8 MB/s (1158–1248)** | N/A | N/A | 1.27 (1.54c) / 1.39 (1.69c) | N/A | 1.08 / N/A ms |
| `anytls` | **753.5 MB/s (564–939)** | N/A | N/A | **1436.2 MB/s (1344–1457)** | N/A | N/A | 1.00 (1.42c) / 1.34 (1.91c) | N/A | 11.24 / N/A ms |
| `tuic` | **50.0 MB/s (43–75)** | N/A | N/A | **156.9 MB/s (155–160)** | N/A | N/A | 4.69 (0.74c) / 8.74 (1.37c) | N/A | 1.07 / N/A ms |
| `http` | **4010.9 MB/s (1458–4444)** | N/A | N/A | **4268.6 MB/s (3522–4330)** | N/A | N/A | 0.27 (1.07c) / 0.44 (1.76c) | N/A | 6.06 / N/A ms |
| `socks` | **1680.8 MB/s (891–2770)** | N/A | N/A | **4127.5 MB/s (3204–4224)** | N/A | N/A | 0.15 (0.56c) / 0.49 (1.88c) | N/A | 2.36 / N/A ms |
