## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **325.5 MB/s (245–399)** | 265.1 MB/s (244–278) | +22.8% | **377.2 MB/s (360–401)** | 387.8 MB/s (367–409) | -2.7% | 2.69 (1.03c) / 2.88 (1.10c) | 3.42 (1.33c) / 2.12 (0.82c) | 2.64 / 2.27 ms |
| `ss-chacha20` | **377.2 MB/s (353–407)** | 239.2 MB/s (200–267) | +57.7% | **359.4 MB/s (357–386)** | 502.4 MB/s (369–518) | -28.5% | 3.37 (1.23c) / 2.56 (0.93c) | 3.64 (1.70c) / 2.32 (1.09c) | 2.07 / 1.90 ms |
| `ss-2022` | **699.8 MB/s (586–739)** | 482.1 MB/s (331–727) | +45.1% | **802.8 MB/s (747–894)** | 1027.4 MB/s (901–1080) | -21.9% | 1.05 (0.85c) / 1.51 (1.23c) | 1.49 (1.48c) / 1.07 (1.07c) | 2.16 / 1.87 ms |
| `vless-plain` | **954.0 MB/s (760–1202)** | 1019.2 MB/s (844–1234) | -6.4% | **1837.6 MB/s (1742–1950)** | 2251.9 MB/s (1724–2484) | -18.4% | 0.39 (0.72c) / 0.46 (0.86c) | 0.44 (0.95c) / 0.54 (1.16c) | 1.90 / 1.86 ms |
| `vless-tls-vision` | **382.3 MB/s (317–481)** | 377.3 MB/s (361–386) | +1.3% | **505.9 MB/s (450–593)** | 587.4 MB/s (562–656) | -13.9% ⚠️ | 2.22 (1.14c) / 1.98 (1.01c) | 2.93 (1.74c) / 2.05 (1.22c) | 6.97 / 3.02 ms |
| `trojan-tls` | **412.3 MB/s (374–477)** | 366.3 MB/s (338–400) | +12.6% | **524.4 MB/s (474–606)** | 630.3 MB/s (555–658) | -16.8% | 2.15 (1.12c) / 2.15 (1.12c) | 2.59 (1.58c) / 2.05 (1.25c) | 5.25 / 3.24 ms |
| `hysteria2` | **102.8 MB/s (90–110)** | 92.1 MB/s (88–93) | +11.6% | **92.4 MB/s (58–101)** | 87.3 MB/s (86–88) | +5.9% ⚠️ | 10.77 (0.91c) / 14.38 (1.22c) | 22.05 (1.93c) / 14.62 (1.28c) | 1.94 / 1.87 ms |
| `snell-v6` | **514.3 MB/s (482–593)** | 293.2 MB/s (274–315) | +75.4% | **737.7 MB/s (627–756)** | 483.8 MB/s (466–497) | +52.5% ⚠️ | 1.17 (0.82c) / 1.93 (1.35c) | 4.44 (2.14c) / 1.95 (0.94c) | 2.47 / 2.39 ms |
| `vmess` | **326.6 MB/s (278–397)** | 312.7 MB/s (302–354) | +4.5% | **353.3 MB/s (329–373)** | 489.5 MB/s (345–550) | -27.8% | 3.15 (1.11c) / 2.93 (1.03c) | 3.42 (1.49c) / 2.44 (1.07c) | 2.14 / 1.97 ms |
| `anytls` | **404.1 MB/s (298–426)** | 499.1 MB/s (417–515) | -19.0% | **428.1 MB/s (404–471)** | 887.1 MB/s (841–890) | -51.7% ⚠️ | 2.17 (0.95c) / 2.66 (1.16c) | 1.59 (1.39c) / 1.90 (1.67c) | 11.31 / 1.62 ms |
| `tuic` | **93.5 MB/s (79–100)** | 92.2 MB/s (90–97) | +1.3% | **96.6 MB/s (89–108)** | 87.0 MB/s (86–87) | +11.0% ⚠️ | 9.35 (0.91c) / 13.82 (1.34c) | 22.53 (1.96c) / 15.16 (1.32c) | 1.97 / 1.92 ms |
| `http` | **1429.3 MB/s (711–1466)** | 803.9 MB/s (568–1479) | +77.8% | **1613.1 MB/s (1530–1814)** | 2128.8 MB/s (1704–2457) | -24.2% | 0.37 (0.60c) / 0.66 (1.08c) | 0.61 (1.26c) / 0.51 (1.06c) | 1.91 / 1.86 ms |
| `socks` | **1141.0 MB/s (661–1316)** | 959.4 MB/s (661–2126) | +18.9% | **1902.7 MB/s (1601–2040)** | 2391.1 MB/s (1929–2521) | -20.4% | 0.41 (0.76c) / 0.46 (0.85c) | 0.51 (1.15c) / 0.54 (1.20c) | 2.17 / 1.87 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.96 / 0.93 ms | 2.64 / 2.27 ms | 12.37 / 23.11 ms |
| `ss-chacha20` | 0.79 / 0.76 ms | 2.07 / 1.90 ms | 12.26 / 15.39 ms |
| `ss-2022` | 0.83 / 0.81 ms | 2.16 / 1.87 ms | 12.16 / 22.80 ms |
| `vless-plain` | 0.75 / 0.78 ms | 1.90 / 1.86 ms | 12.46 / 1.98 ms |
| `vless-tls-vision` | 5.80 / 1.91 ms | 6.97 / 3.02 ms | 17.11 / 17.60 ms |
| `trojan-tls` | 4.19 / 2.10 ms | 5.25 / 3.24 ms | 15.88 / 21.32 ms |
| `hysteria2` | 0.54 / 0.48 ms | 1.94 / 1.87 ms | 12.36 / 2.30 ms |
| `snell-v6` | 0.87 / 0.85 ms | 2.47 / 2.39 ms | 12.65 / 15.86 ms |
| `vmess` | 0.81 / 0.77 ms | 2.14 / 1.97 ms | 12.47 / 22.04 ms |
| `anytls` | 10.14 / 0.50 ms | 11.31 / 1.62 ms | 12.02 / 19.66 ms |
| `tuic` | 0.54 / 0.51 ms | 1.97 / 1.92 ms | 12.59 / 15.02 ms |
| `http` | 0.91 / 0.95 ms | 1.91 / 1.86 ms | 12.15 / 20.40 ms |
| `socks` | 1.38 / 1.29 ms | 2.17 / 1.87 ms | 12.71 / 19.37 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **325.5 MB/s (245–399)** | 569.8 MB/s (449–702) | -42.9% | **377.2 MB/s (360–401)** | 650.3 MB/s (642–685) | -42.0% ⚠️ | 2.69 (1.03c) / 2.88 (1.10c) | 2.71 (1.79c) / 2.42 (1.59c) | 2.64 / 1.80 ms |
| `ss-chacha20` | **377.2 MB/s (353–407)** | 546.8 MB/s (517–653) | -31.0% | **359.4 MB/s (357–386)** | 609.2 MB/s (573–618) | -41.0% ⚠️ | 3.37 (1.23c) / 2.56 (0.93c) | 2.88 (1.73c) / 2.76 (1.65c) | 2.07 / 1.77 ms |
| `ss-2022` | **699.8 MB/s (586–739)** | 571.2 MB/s (470–848) | +22.5% | **802.8 MB/s (747–894)** | 1274.0 MB/s (1001–1356) | -37.0% ⚠️ | 1.05 (0.85c) / 1.51 (1.23c) | 1.17 (1.41c) / 1.27 (1.53c) | 2.16 / 1.82 ms |
| `vless-plain` | **954.0 MB/s (760–1202)** | 1151.0 MB/s (461–1298) | -17.1% | **1837.6 MB/s (1742–1950)** | 2366.1 MB/s (2093–2396) | -22.3% ⚠️ | 0.39 (0.72c) / 0.46 (0.86c) | 0.41 (0.94c) / 0.81 (1.83c) | 1.90 / 1.74 ms |
| `vless-tls-vision` | **382.3 MB/s (317–481)** | 508.8 MB/s (418–722) | -24.9% | **505.9 MB/s (450–593)** | 693.0 MB/s (682–710) | -27.0% ⚠️ | 2.22 (1.14c) / 1.98 (1.01c) | 2.32 (1.61c) / 2.29 (1.59c) | 6.97 / 2.73 ms |
| `trojan-tls` | **412.3 MB/s (374–477)** | 636.0 MB/s (456–679) | -35.2% | **524.4 MB/s (474–606)** | 703.3 MB/s (657–723) | -25.4% ⚠️ | 2.15 (1.12c) / 2.15 (1.12c) | 2.22 (1.55c) / 2.12 (1.48c) | 5.25 / 2.70 ms |
| `hysteria2` | **102.8 MB/s (90–110)** | 72.2 MB/s (64–74) | +42.4% | **92.4 MB/s (58–101)** | 53.4 MB/s (52–56) | +72.9% | 10.77 (0.91c) / 14.38 (1.22c) | 28.78 (1.54c) / 22.83 (1.22c) | 1.94 / 1.76 ms |
| `snell-v6` | **514.3 MB/s (482–593)** | 476.3 MB/s (427–550) | +8.0% | **737.7 MB/s (627–756)** | 942.6 MB/s (881–982) | -21.7% ⚠️ | 1.17 (0.82c) / 1.93 (1.35c) | 1.78 (1.65c) / 1.76 (1.63c) | 2.47 / 2.07 ms |
| `vmess` | **326.6 MB/s (278–397)** | N/A | N/A | **353.3 MB/s (329–373)** | N/A | N/A | 3.15 (1.11c) / 2.93 (1.03c) | N/A | 2.14 / N/A ms |
| `anytls` | **404.1 MB/s (298–426)** | N/A | N/A | **428.1 MB/s (404–471)** | N/A | N/A | 2.17 (0.95c) / 2.66 (1.16c) | N/A | 11.31 / N/A ms |
| `tuic` | **93.5 MB/s (79–100)** | N/A | N/A | **96.6 MB/s (89–108)** | N/A | N/A | 9.35 (0.91c) / 13.82 (1.34c) | N/A | 1.97 / N/A ms |
| `http` | **1429.3 MB/s (711–1466)** | N/A | N/A | **1613.1 MB/s (1530–1814)** | N/A | N/A | 0.37 (0.60c) / 0.66 (1.08c) | N/A | 1.91 / N/A ms |
| `socks` | **1141.0 MB/s (661–1316)** | N/A | N/A | **1902.7 MB/s (1601–2040)** | N/A | N/A | 0.41 (0.76c) / 0.46 (0.85c) | N/A | 2.17 / N/A ms |
