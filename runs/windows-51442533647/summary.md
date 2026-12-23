## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `21.92 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

### 1. Functional E2E Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `ss-aes256` | **PASS** | 64 KiB SHA-256 verified |
| `routing-block` | **PASS** | blocked.invalid rejected |
| `ss-chacha20` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022-multi` | **PASS** | 64 KiB SHA-256 verified |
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. `¹` = already verified leading on 12-core real hardware / decoupled WSL2 server; tracked for reference only (not a primary 4-vCPU CI gate). Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **821.1 MB/s (668–870)** | 532.8 MB/s (422–705) | +54.1% | **847.8 MB/s (790–880)** | 1022.4 MB/s (872–1142) | -17.1% | 1.10 (0.92c) / 1.51 (1.27c) | 1.83 (1.85c) / 1.00 (1.01c) | 1.61 / 14.01 ms |
| `ss-chacha20` | **534.9 MB/s (506–889)** | 423.1 MB/s (259–635) | +26.4% | **778.7 MB/s (737–814)** | 983.6 MB/s (919–1001) | -20.8% | 1.37 (1.07c) / 1.69 (1.31c) | 1.85 (1.79c) / 1.27 (1.22c) | 12.07 / 1.36 ms |
| `ss-2022` | **792.0 MB/s (661–1328)** | 506.4 MB/s (290–733) | +56.4% | **1641.3 MB/s (1287–2079)** | 1808.9 MB/s (1609–2030) | -9.3% ⚠️ | 0.46 (0.77c) / 0.81 (1.33c) | 0.88 (1.58c) / 0.68 (1.23c) | 12.49 / 1.44 ms |
| `ss-2022-multi` | **919.5 MB/s (717–1137)** | 487.4 MB/s (400–690) | +88.7% | **1529.7 MB/s (1265–1966)** | 1717.9 MB/s (1459–1933) | -11.0% | 0.34 (0.55c) / 0.71 (1.13c) | 0.78 (1.32c) / 0.66 (1.11c) | 7.04 / 14.42 ms |
| `vless-plain` | **1591.6 MB/s (921–2375)** | 931.5 MB/s (591–1841) | +70.9% | **3203.9 MB/s (3081–4028)** | 2777.0 MB/s (2013–3346) | +15.4% | 0.20 (0.65c) / 0.34 (1.14c) | 0.15 (0.38c) / 0.44 (1.14c) | 11.87 / 1.41 ms |
| `vless-tls-vision` | **846.4 MB/s (685–1123)** | 581.1 MB/s (438–731) | +45.6% | **997.8 MB/s (903–1256)** | 1233.9 MB/s (1143–1241) | -19.1% | 0.98 (1.02c) / 1.39 (1.45c) | 1.25 (1.51c) / 1.12 (1.36c) | 12.73 / 14.85 ms |
| `trojan-tls` | **875.1 MB/s (680–944)** | 419.9 MB/s (364–571) | +108.4% | **967.5 MB/s (795–971)** | 1221.4 MB/s (1045–1274) | -20.8% ⚠️ | 0.83 (0.76c) / 1.56 (1.43c) | 1.39 (1.65c) / 1.17 (1.39c) | 2.16 / 2.05 ms |
| `hysteria2`¹ | **61.1 MB/s (59–71)** | 38.5 MB/s (33–169) | +58.7% | **118.0 MB/s (110–120)** | 138.7 MB/s (132–154) | -14.9% | 6.88 (0.80c) / 7.76 (0.90c) | 9.33 (1.30c) / 5.98 (0.83c) | 1.52 / 1.48 ms |
| `snell-v6` | **911.8 MB/s (721–972)** | 498.6 MB/s (366–640) | +82.9% | **1258.8 MB/s (995–1400)** | 951.3 MB/s (776–991) | +32.3% ⚠️ | 0.61 (0.74c) / 0.83 (1.00c) | 1.98 (1.83c) / 0.95 (0.88c) | 1.61 / 1.55 ms |
| `vmess` | **682.4 MB/s (676–697)** | 371.3 MB/s (305–547) | +83.8% | **1071.3 MB/s (906–1164)** | 969.5 MB/s (849–1056) | +10.5% | 1.07 (1.13c) / 1.69 (1.76c) | 1.83 (1.74c) / 1.00 (0.95c) | 12.13 / 15.09 ms |
| `anytls`¹ | **916.9 MB/s (869–1172)** | 1043.1 MB/s (677–1060) | -12.1% | **1473.1 MB/s (1065–1477)** | 1596.0 MB/s (1477–1723) | -7.7% | 1.10 (1.44c) / 1.15 (1.50c) | 0.68 (1.09c) / 1.29 (2.07c) | 11.96 / 14.04 ms |
| `tuic`¹ | **45.7 MB/s (32–58)** | 33.9 MB/s (32–36) | +34.8% | **125.4 MB/s (122–130)** | 138.7 MB/s (126–150) | -9.6% | 4.88 (0.61c) / 8.54 (1.07c) | 8.84 (1.22c) / 6.47 (0.89c) | 11.88 / 14.00 ms |
| `http` | **2040.4 MB/s (968–3787)** | 1302.4 MB/s (548–3679) | +56.7% | **4076.6 MB/s (3680–4299)** | 3872.7 MB/s (3186–4054) | +5.3% | 0.17 (0.68c) / 0.56 (2.25c) | 0.34 (1.27c) / 0.37 (1.36c) | 11.28 / 14.28 ms |
| `socks` | **1595.5 MB/s (1307–3916)** | 933.7 MB/s (425–3209) | +70.9% | **3756.0 MB/s (2929–4538)** | 3837.4 MB/s (1735–4131) | -2.1% ⚠️ | 0.17 (0.63c) / 0.51 (1.89c) | 0.34 (1.01c) / 0.29 (0.86c) | 1.07 / 1.04 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.59 / 13.12 ms | 1.61 / 14.01 ms | 12.42 / 16.60 ms |
| `ss-chacha20` | 10.82 / 0.54 ms | 12.07 / 1.36 ms | 12.65 / 21.48 ms |
| `ss-2022` | 10.96 / 0.65 ms | 12.49 / 1.44 ms | 14.35 / 16.63 ms |
| `ss-2022-multi` | 5.74 / 13.35 ms | 7.04 / 14.42 ms | 12.81 / 16.39 ms |
| `vless-plain` | 10.87 / 0.58 ms | 11.87 / 1.41 ms | 12.51 / 23.19 ms |
| `vless-tls-vision` | 11.62 / 13.65 ms | 12.73 / 14.85 ms | 13.38 / 27.32 ms |
| `trojan-tls` | 1.20 / 1.30 ms | 2.16 / 2.05 ms | 13.53 / 23.96 ms |
| `hysteria2` | 0.38 / 0.42 ms | 1.52 / 1.48 ms | 11.93 / 16.24 ms |
| `snell-v6` | 0.56 / 0.51 ms | 1.61 / 1.55 ms | 13.00 / 16.27 ms |
| `vmess` | 10.86 / 13.88 ms | 12.13 / 15.09 ms | 12.37 / 16.03 ms |
| `anytls` | 10.57 / 12.96 ms | 11.96 / 14.04 ms | 12.20 / 18.41 ms |
| `tuic` | 10.45 / 12.54 ms | 11.88 / 14.00 ms | 12.55 / 20.56 ms |
| `http` | 10.47 / 13.27 ms | 11.28 / 14.28 ms | 12.19 / 24.23 ms |
| `socks` | 0.69 / 0.70 ms | 1.07 / 1.04 ms | 12.10 / 16.02 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **821.1 MB/s (668–870)** | 718.0 MB/s (542–1098) | +14.4% | **847.8 MB/s (790–880)** | 1292.2 MB/s (1171–1318) | -34.4% ⚠️ | 1.10 (0.92c) / 1.51 (1.27c) | 1.32 (1.67c) / 1.34 (1.70c) | 1.61 / 15.31 ms |
| `ss-chacha20` | **534.9 MB/s (506–889)** | 747.5 MB/s (666–926) | -28.4% | **778.7 MB/s (737–814)** | 1167.5 MB/s (1085–1179) | -33.3% ⚠️ | 1.37 (1.07c) / 1.69 (1.31c) | 1.07 (1.23c) / 1.73 (1.99c) | 12.07 / 14.80 ms |
| `ss-2022` | **792.0 MB/s (661–1328)** | 743.1 MB/s (439–889) | +6.6% | **1641.3 MB/s (1287–2079)** | 1677.3 MB/s (1477–2265) | -2.1% ⚠️ | 0.46 (0.77c) / 0.81 (1.33c) | 0.78 (1.34c) / 0.90 (1.55c) | 12.49 / 13.10 ms |
| `ss-2022-multi` | **919.5 MB/s (717–1137)** | 981.2 MB/s (522–1630) | -6.3% | **1529.7 MB/s (1265–1966)** | 2036.5 MB/s (1878–2202) | -24.9% ⚠️ | 0.34 (0.55c) / 0.71 (1.13c) | 0.61 (1.25c) / 0.90 (1.84c) | 7.04 / 7.36 ms |
| `vless-plain` | **1591.6 MB/s (921–2375)** | 950.4 MB/s (425–1279) | +67.5% | **3203.9 MB/s (3081–4028)** | 3897.3 MB/s (2122–3990) | -17.8% | 0.20 (0.65c) / 0.34 (1.14c) | 0.27 (0.85c) / 0.39 (1.24c) | 11.87 / 15.45 ms |
| `vless-tls-vision` | **846.4 MB/s (685–1123)** | 520.2 MB/s (306–846) | +62.7% | **997.8 MB/s (903–1256)** | 1320.4 MB/s (1188–1328) | -24.4% ⚠️ | 0.98 (1.02c) / 1.39 (1.45c) | 0.90 (1.17c) / 1.66 (2.14c) | 12.73 / 14.89 ms |
| `trojan-tls` | **875.1 MB/s (680–944)** | 847.9 MB/s (632–1321) | +3.2% | **967.5 MB/s (795–971)** | 1372.4 MB/s (1290–1391) | -29.5% ⚠️ | 0.83 (0.76c) / 1.56 (1.43c) | 0.95 (1.29c) / 1.27 (1.72c) | 2.16 / 2.17 ms |
| `hysteria2`¹ | **61.1 MB/s (59–71)** | 61.9 MB/s (46–70) | -1.3% | **118.0 MB/s (110–120)** | 67.4 MB/s (66–86) | +75.1% | 6.88 (0.80c) / 7.76 (0.90c) | 11.28 (0.80c) / 10.77 (0.77c) | 1.52 / 14.32 ms |
| `snell-v6` | **911.8 MB/s (721–972)** | 580.9 MB/s (481–928) | +57.0% | **1258.8 MB/s (995–1400)** | 1701.0 MB/s (1588–1767) | -26.0% ⚠️ | 0.61 (0.74c) / 0.83 (1.00c) | 0.88 (1.48c) / 1.10 (1.85c) | 1.61 / 13.82 ms |
| `vmess` | **682.4 MB/s (676–697)** | N/A | N/A | **1071.3 MB/s (906–1164)** | N/A | N/A | 1.07 (1.13c) / 1.69 (1.76c) | N/A | 12.13 / N/A ms |
| `anytls`¹ | **916.9 MB/s (869–1172)** | N/A | N/A | **1473.1 MB/s (1065–1477)** | N/A | N/A | 1.10 (1.44c) / 1.15 (1.50c) | N/A | 11.96 / N/A ms |
| `tuic`¹ | **45.7 MB/s (32–58)** | N/A | N/A | **125.4 MB/s (122–130)** | N/A | N/A | 4.88 (0.61c) / 8.54 (1.07c) | N/A | 11.88 / N/A ms |
| `http` | **2040.4 MB/s (968–3787)** | N/A | N/A | **4076.6 MB/s (3680–4299)** | N/A | N/A | 0.17 (0.68c) / 0.56 (2.25c) | N/A | 11.28 / N/A ms |
| `socks` | **1595.5 MB/s (1307–3916)** | N/A | N/A | **3756.0 MB/s (2929–4538)** | N/A | N/A | 0.17 (0.63c) / 0.51 (1.89c) | N/A | 1.07 / N/A ms |
