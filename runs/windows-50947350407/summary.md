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
| `ss-aes256` | **781.4 MB/s (506–1310)** | 492.1 MB/s (324–771) | +58.8% | **1389.0 MB/s (1364–1425)** | 1131.2 MB/s (1067–1173) | +22.8% | 1.00 (1.39c) / 1.34 (1.87c) | 1.39 (1.56c) / 1.10 (1.23c) | 1.18 / 14.09 ms |
| `ss-chacha20` | **785.3 MB/s (533–1061)** | 336.0 MB/s (292–465) | +133.7% | **1249.3 MB/s (1113–1267)** | 1039.3 MB/s (995–1094) | +20.2% | 1.22 (1.48c) / 1.37 (1.66c) | 1.56 (1.63c) / 1.32 (1.38c) | 11.37 / 1.29 ms |
| `ss-2022` | **965.6 MB/s (714–978)** | 677.4 MB/s (414–1605) | +42.5% | **2026.4 MB/s (1817–2344)** | 2084.0 MB/s (1643–2138) | -2.8% | 0.59 (1.21c) / 0.73 (1.51c) | 0.95 (1.82c) / 0.66 (1.26c) | 6.67 / 1.28 ms |
| `vless-plain` | **1550.5 MB/s (869–3235)** | 1037.2 MB/s (728–4208) | +49.5% | **4392.8 MB/s (3909–4818)** | 3839.4 MB/s (1771–4224) | +14.4% ⚠️ | 0.17 (0.74c) / 0.41 (1.80c) | 0.15 (0.44c) / 0.34 (1.02c) | 11.78 / 1.37 ms |
| `vless-tls-vision` | **815.1 MB/s (467–1118)** | 553.9 MB/s (490–806) | +47.2% | **1466.0 MB/s (1423–1511)** | 1291.7 MB/s (1221–1317) | +13.5% | 0.95 (1.39c) / 1.25 (1.81c) | 1.12 (1.44c) / 1.29 (1.66c) | 13.19 / 14.83 ms |
| `trojan-tls` | **901.6 MB/s (878–1238)** | 774.3 MB/s (520–823) | +16.5% | **1504.5 MB/s (1379–1600)** | 1202.7 MB/s (1196–1294) | +25.1% | 0.88 (1.30c) / 1.22 (1.81c) | 1.27 (1.56c) / 1.05 (1.29c) | 2.77 / 2.00 ms |
| `hysteria2` | **89.0 MB/s (45–120)** | 38.5 MB/s (32–44) | +130.8% | **167.5 MB/s (133–176)** | 133.0 MB/s (110–148) | +25.9% | 3.78 (0.61c) / 6.76 (1.09c) | 8.42 (1.09c) / 6.54 (0.85c) | 1.06 / 6.76 ms |
| `snell-v6` | **1049.0 MB/s (557–1580)** | 537.9 MB/s (453–625) | +95.0% | **2041.2 MB/s (1996–2132)** | 976.8 MB/s (924–1029) | +109.0% | 0.46 (0.95c) / 0.85 (1.75c) | 1.88 (1.83c) / 1.25 (1.21c) | 1.24 / 1.43 ms |
| `vmess` | **842.4 MB/s (416–1171)** | 559.9 MB/s (415–710) | +50.5% | **1285.3 MB/s (1165–1291)** | 1097.6 MB/s (1027–1176) | +17.1% | 1.25 (1.56c) / 1.27 (1.59c) | 1.61 (1.78c) / 1.00 (1.11c) | 6.34 / 1.51 ms |
| `anytls` | **962.2 MB/s (786–984)** | 694.9 MB/s (681–1157) | +38.5% | **1548.1 MB/s (1392–1571)** | 1727.4 MB/s (1650–1905) | -10.4% | 0.88 (1.33c) / 1.15 (1.73c) | 0.76 (1.31c) / 0.83 (1.44c) | 1.02 / 1.11 ms |
| `tuic` | **48.0 MB/s (44–101)** | 32.9 MB/s (27–47) | +46.1% | **174.5 MB/s (167–182)** | 142.5 MB/s (114–152) | +22.5% | 4.17 (0.73c) / 6.81 (1.19c) | 8.64 (1.17c) / 6.35 (0.86c) | 1.11 / 1.20 ms |
| `http` | **1307.6 MB/s (702–1790)** | 702.4 MB/s (347–1975) | +86.2% | **4721.4 MB/s (3946–4883)** | 2949.1 MB/s (2299–3841) | +60.1% | 0.29 (1.33c) / 0.17 (0.77c) | 0.22 (0.64c) / 0.37 (1.07c) | 1.21 / 1.10 ms |
| `socks` | **1762.3 MB/s (1094–4228)** | 657.2 MB/s (514–1668) | +168.1% | **3923.2 MB/s (3589–4823)** | 3055.8 MB/s (2074–3816) | +28.4% ⚠️ | 0.24 (0.98c) / 0.39 (1.57c) | 0.24 (0.68c) / 0.29 (0.82c) | 1.40 / 12.64 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.45 / 12.98 ms | 1.18 / 14.09 ms | 11.85 / 16.23 ms |
| `ss-chacha20` | 10.69 / 0.51 ms | 11.37 / 1.29 ms | 11.65 / 25.20 ms |
| `ss-2022` | 5.68 / 0.57 ms | 6.67 / 1.28 ms | 12.40 / 15.69 ms |
| `vless-plain` | 10.75 / 0.60 ms | 11.78 / 1.37 ms | 12.24 / 23.77 ms |
| `vless-tls-vision` | 12.37 / 13.80 ms | 13.19 / 14.83 ms | 14.33 / 25.20 ms |
| `trojan-tls` | 2.14 / 1.27 ms | 2.77 / 2.00 ms | 13.21 / 26.88 ms |
| `hysteria2` | 0.27 / 5.63 ms | 1.06 / 6.76 ms | 11.38 / 15.86 ms |
| `snell-v6` | 0.42 / 0.47 ms | 1.24 / 1.43 ms | 11.74 / 1.66 ms |
| `vmess` | 5.40 / 0.57 ms | 6.34 / 1.51 ms | 12.33 / 23.76 ms |
| `anytls` | 0.26 / 0.33 ms | 1.02 / 1.11 ms | 11.33 / 24.33 ms |
| `tuic` | 0.29 / 0.35 ms | 1.11 / 1.20 ms | 11.65 / 15.51 ms |
| `http` | 0.54 / 0.56 ms | 1.21 / 1.10 ms | 12.23 / 15.48 ms |
| `socks` | 0.86 / 11.93 ms | 1.40 / 12.64 ms | 12.16 / 16.31 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **781.4 MB/s (506–1310)** | 489.8 MB/s (355–1177) | +59.5% | **1389.0 MB/s (1364–1425)** | 1343.4 MB/s (1189–1387) | +3.4% | 1.00 (1.39c) / 1.34 (1.87c) | 1.17 (1.55c) / 1.12 (1.48c) | 1.18 / 15.55 ms |
| `ss-chacha20` | **785.3 MB/s (533–1061)** | 613.2 MB/s (532–906) | +28.1% | **1249.3 MB/s (1113–1267)** | 999.4 MB/s (972–1151) | +25.0% | 1.22 (1.48c) / 1.37 (1.66c) | 1.51 (1.56c) / 1.07 (1.11c) | 11.37 / 14.02 ms |
| `ss-2022` | **965.6 MB/s (714–978)** | 661.3 MB/s (460–987) | +46.0% | **2026.4 MB/s (1817–2344)** | 1810.8 MB/s (1526–1871) | +11.9% | 0.59 (1.21c) / 0.73 (1.51c) | 0.46 (0.81c) / 0.88 (1.54c) | 6.67 / 1.23 ms |
| `vless-plain` | **1550.5 MB/s (869–3235)** | 883.6 MB/s (495–954) | +75.5% | **4392.8 MB/s (3909–4818)** | 2886.1 MB/s (2706–3091) | +52.2% | 0.17 (0.74c) / 0.41 (1.80c) | 0.29 (0.85c) / 0.37 (1.07c) | 11.78 / 15.38 ms |
| `vless-tls-vision` | **815.1 MB/s (467–1118)** | 660.5 MB/s (433–957) | +23.4% | **1466.0 MB/s (1423–1511)** | 1058.3 MB/s (943–1154) | +38.5% | 0.95 (1.39c) / 1.25 (1.81c) | 1.17 (1.24c) / 1.42 (1.49c) | 13.19 / 15.26 ms |
| `trojan-tls` | **901.6 MB/s (878–1238)** | 701.8 MB/s (563–1105) | +28.5% | **1504.5 MB/s (1379–1600)** | 1003.0 MB/s (955–1090) | +50.0% ⚠️ | 0.88 (1.30c) / 1.22 (1.81c) | 1.15 (1.16c) / 1.10 (1.11c) | 2.77 / 13.13 ms |
| `hysteria2` | **89.0 MB/s (45–120)** | 67.3 MB/s (48–89) | +32.2% | **167.5 MB/s (133–176)** | 76.6 MB/s (68–88) | +118.7% | 3.78 (0.61c) / 6.76 (1.09c) | 10.35 (0.79c) / 9.33 (0.71c) | 1.06 / 1.37 ms |
| `snell-v6` | **1049.0 MB/s (557–1580)** | 700.8 MB/s (567–1368) | +49.7% | **2041.2 MB/s (1996–2132)** | 1658.1 MB/s (1405–1738) | +23.1% | 0.46 (0.95c) / 0.85 (1.75c) | 1.05 (1.68c) / 0.88 (1.41c) | 1.24 / 1.58 ms |
| `vmess` | **842.4 MB/s (416–1171)** | N/A | N/A | **1285.3 MB/s (1165–1291)** | N/A | N/A | 1.25 (1.56c) / 1.27 (1.59c) | N/A | 6.34 / N/A ms |
| `anytls` | **962.2 MB/s (786–984)** | N/A | N/A | **1548.1 MB/s (1392–1571)** | N/A | N/A | 0.88 (1.33c) / 1.15 (1.73c) | N/A | 1.02 / N/A ms |
| `tuic` | **48.0 MB/s (44–101)** | N/A | N/A | **174.5 MB/s (167–182)** | N/A | N/A | 4.17 (0.73c) / 6.81 (1.19c) | N/A | 1.11 / N/A ms |
| `http` | **1307.6 MB/s (702–1790)** | N/A | N/A | **4721.4 MB/s (3946–4883)** | N/A | N/A | 0.29 (1.33c) / 0.17 (0.77c) | N/A | 1.21 / N/A ms |
| `socks` | **1762.3 MB/s (1094–4228)** | N/A | N/A | **3923.2 MB/s (3589–4823)** | N/A | N/A | 0.24 (0.98c) / 0.39 (1.57c) | N/A | 1.40 / N/A ms |
