## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **751.5 MB/s (607–773)** | 426.5 MB/s (388–484) | +76.2% | **917.2 MB/s (798–920)** | 764.1 MB/s (702–803) | +20.0% | 1.44 (1.27c) / 2.05 (1.81c) | 2.17 (1.65c) / 1.64 (1.24c) | 1.33 / 1.78 ms |
| `ss-chacha20` | **550.8 MB/s (527–702)** | 398.7 MB/s (334–482) | +38.1% | **758.3 MB/s (741–777)** | 730.4 MB/s (670–735) | +3.8% | 1.83 (1.38c) / 2.10 (1.59c) | 2.59 (1.84c) / 1.56 (1.11c) | 1.60 / 1.62 ms |
| `ss-2022` | **734.0 MB/s (528–834)** | 647.8 MB/s (434–754) | +13.3% | **1472.7 MB/s (1194–1672)** | 1328.7 MB/s (1284–1569) | +10.8% | 0.73 (1.07c) / 1.25 (1.82c) | 1.12 (1.53c) / 0.90 (1.23c) | 1.34 / 1.65 ms |
| `vless-plain` | **1546.2 MB/s (1051–3230)** | 1001.1 MB/s (805–1420) | +54.5% | **3237.4 MB/s (2917–3347)** | 3049.0 MB/s (1560–3218) | +6.2% | 0.17 (0.54c) / 0.68 (2.14c) | 0.49 (1.27c) / 0.37 (0.95c) | 1.25 / 1.46 ms |
| `vless-tls-vision` | **612.2 MB/s (427–798)** | 545.5 MB/s (378–597) | +12.2% | **960.0 MB/s (927–989)** | 833.3 MB/s (783–890) | +15.2% | 1.69 (1.61c) / 1.49 (1.42c) | 1.69 (1.41c) / 1.47 (1.22c) | 3.96 / 2.74 ms |
| `trojan-tls` | **825.8 MB/s (609–849)** | 527.6 MB/s (455–547) | +56.5% | **1051.0 MB/s (893–1068)** | 892.1 MB/s (821–916) | +17.8% | 1.37 (1.39c) / 1.66 (1.69c) | 1.88 (1.65c) / 1.66 (1.46c) | 3.89 / 8.15 ms |
| `hysteria2` | **107.9 MB/s (104–114)** | 75.1 MB/s (64–86) | +43.7% | **152.0 MB/s (149–159)** | 130.7 MB/s (130–133) | +16.3% | 6.10 (0.93c) / 10.94 (1.67c) | 14.40 (1.89c) / 10.35 (1.36c) | 1.32 / 1.98 ms |
| `snell-v6` | **1001.5 MB/s (554–1108)** | 325.2 MB/s (252–422) | +208.0% | **1418.2 MB/s (1300–1511)** | 688.5 MB/s (666–713) | +106.0% | 0.88 (1.24c) / 1.32 (1.86c) | 2.93 (2.03c) / 1.37 (0.95c) | 1.70 / 1.88 ms |
| `vmess` | **468.1 MB/s (274–822)** | 228.3 MB/s (140–318) | +105.0% | **866.3 MB/s (803–878)** | 757.4 MB/s (658–784) | +14.4% | 1.76 (1.50c) / 2.08 (1.77c) | 2.17 (1.62c) / 1.83 (1.36c) | 1.66 / 1.57 ms |
| `anytls` | **624.8 MB/s (428–830)** | 679.0 MB/s (516–720) | -8.0% | **1019.9 MB/s (928–1040)** | 1221.3 MB/s (1098–1244) | -16.5% | 1.39 (1.38c) / 1.59 (1.58c) | 1.42 (1.69c) / 1.37 (1.63c) | 1.59 / 1.60 ms |
| `tuic` | **110.2 MB/s (106–113)** | 80.6 MB/s (70–89) | +36.8% | **153.7 MB/s (146–157)** | 132.3 MB/s (131–133) | +16.2% | 6.30 (0.97c) / 10.77 (1.65c) | 13.50 (1.79c) / 9.69 (1.28c) | 1.22 / 1.72 ms |
| `http` | **1944.9 MB/s (1112–3023)** | 951.6 MB/s (529–2551) | +104.4% | **3263.1 MB/s (3053–3306)** | 3022.2 MB/s (2847–3106) | +8.0% | 0.27 (0.87c) / 0.56 (1.81c) | 0.34 (1.03c) / 0.54 (1.61c) | 1.29 / 12.38 ms |
| `socks` | **1483.3 MB/s (1415–2795)** | 1497.6 MB/s (668–2794) | -1.0% | **3205.8 MB/s (2681–3431)** | 2872.1 MB/s (2651–3032) | +11.6% | 0.27 (0.85c) / 0.41 (1.31c) | 0.32 (0.91c) / 0.51 (1.47c) | 1.37 / 15.80 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.51 / 0.71 ms | 1.33 / 1.78 ms | 12.22 / 26.30 ms |
| `ss-chacha20` | 0.60 / 0.64 ms | 1.60 / 1.62 ms | 12.52 / 26.96 ms |
| `ss-2022` | 0.52 / 0.72 ms | 1.34 / 1.65 ms | 12.26 / 23.43 ms |
| `vless-plain` | 0.49 / 0.63 ms | 1.25 / 1.46 ms | 12.28 / 23.31 ms |
| `vless-tls-vision` | 3.07 / 1.69 ms | 3.96 / 2.74 ms | 14.69 / 28.58 ms |
| `trojan-tls` | 3.04 / 6.90 ms | 3.89 / 8.15 ms | 14.64 / 25.09 ms |
| `hysteria2` | 0.32 / 0.51 ms | 1.32 / 1.98 ms | 11.73 / 24.08 ms |
| `snell-v6` | 0.60 / 0.61 ms | 1.70 / 1.88 ms | 12.37 / 13.70 ms |
| `vmess` | 0.62 / 0.61 ms | 1.66 / 1.57 ms | 12.60 / 16.71 ms |
| `anytls` | 0.45 / 0.63 ms | 1.59 / 1.60 ms | 12.52 / 14.33 ms |
| `tuic` | 0.34 / 0.50 ms | 1.22 / 1.72 ms | 1.29 / 24.49 ms |
| `http` | 0.62 / 11.35 ms | 1.29 / 12.38 ms | 12.26 / 16.11 ms |
| `socks` | 0.89 / 15.03 ms | 1.37 / 15.80 ms | 12.55 / 26.08 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **751.5 MB/s (607–773)** | 701.0 MB/s (533–957) | +7.2% | **917.2 MB/s (798–920)** | 928.3 MB/s (873–948) | -1.2% | 1.44 (1.27c) / 2.05 (1.81c) | 1.78 (1.62c) / 1.85 (1.69c) | 1.33 / 1.38 ms |
| `ss-chacha20` | **550.8 MB/s (527–702)** | 744.2 MB/s (399–775) | -26.0% | **758.3 MB/s (741–777)** | 823.5 MB/s (768–834) | -7.9% | 1.83 (1.38c) / 2.10 (1.59c) | 2.00 (1.61c) / 1.90 (1.54c) | 1.60 / 1.56 ms |
| `ss-2022` | **734.0 MB/s (528–834)** | 701.8 MB/s (543–901) | +4.6% | **1472.7 MB/s (1194–1672)** | 1626.8 MB/s (1478–1672) | -9.5% | 0.73 (1.07c) / 1.25 (1.82c) | 0.85 (1.36c) / 1.12 (1.79c) | 1.34 / 1.52 ms |
| `vless-plain` | **1546.2 MB/s (1051–3230)** | 1145.8 MB/s (503–1653) | +34.9% | **3237.4 MB/s (2917–3347)** | 2541.0 MB/s (1989–2991) | +27.4% | 0.17 (0.54c) / 0.68 (2.14c) | 0.37 (0.87c) / 0.49 (1.17c) | 1.25 / 1.28 ms |
| `vless-tls-vision` | **612.2 MB/s (427–798)** | 527.3 MB/s (428–668) | +16.1% | **960.0 MB/s (927–989)** | 968.4 MB/s (896–982) | -0.9% | 1.69 (1.61c) / 1.49 (1.42c) | 1.66 (1.57c) / 1.54 (1.45c) | 3.96 / 2.21 ms |
| `trojan-tls` | **825.8 MB/s (609–849)** | 839.2 MB/s (554–1018) | -1.6% | **1051.0 MB/s (893–1068)** | 976.2 MB/s (877–991) | +7.7% | 1.37 (1.39c) / 1.66 (1.69c) | 1.56 (1.47c) / 1.71 (1.61c) | 3.89 / 2.43 ms |
| `hysteria2` | **107.9 MB/s (104–114)** | 100.3 MB/s (88–113) | +7.5% | **152.0 MB/s (149–159)** | 76.0 MB/s (73–78) | +100.1% | 6.10 (0.93c) / 10.94 (1.67c) | 16.53 (1.25c) / 15.38 (1.17c) | 1.32 / 1.40 ms |
| `snell-v6` | **1001.5 MB/s (554–1108)** | 780.1 MB/s (403–973) | +28.4% | **1418.2 MB/s (1300–1511)** | 1265.4 MB/s (1200–1309) | +12.1% | 0.88 (1.24c) / 1.32 (1.86c) | 1.29 (1.63c) / 1.37 (1.73c) | 1.70 / 1.65 ms |
| `vmess` | **468.1 MB/s (274–822)** | N/A | N/A | **866.3 MB/s (803–878)** | N/A | N/A | 1.76 (1.50c) / 2.08 (1.77c) | N/A | 1.66 / N/A ms |
| `anytls` | **624.8 MB/s (428–830)** | N/A | N/A | **1019.9 MB/s (928–1040)** | N/A | N/A | 1.39 (1.38c) / 1.59 (1.58c) | N/A | 1.59 / N/A ms |
| `tuic` | **110.2 MB/s (106–113)** | N/A | N/A | **153.7 MB/s (146–157)** | N/A | N/A | 6.30 (0.97c) / 10.77 (1.65c) | N/A | 1.22 / N/A ms |
| `http` | **1944.9 MB/s (1112–3023)** | N/A | N/A | **3263.1 MB/s (3053–3306)** | N/A | N/A | 0.27 (0.87c) / 0.56 (1.81c) | N/A | 1.29 / N/A ms |
| `socks` | **1483.3 MB/s (1415–2795)** | N/A | N/A | **3205.8 MB/s (2681–3431)** | N/A | N/A | 0.27 (0.85c) / 0.41 (1.31c) | N/A | 1.37 / N/A ms |
