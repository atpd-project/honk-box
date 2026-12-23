## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.34 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **522.1 MB/s (462–627)** | 305.5 MB/s (294–365) | +70.9% | **650.5 MB/s (610–675)** | 553.1 MB/s (509–569) | +17.6% | 2.32 (1.50c) / 2.42 (1.56c) | 3.15 (1.72c) / 2.15 (1.17c) | 1.76 / 1.98 ms |
| `ss-chacha20` | **535.4 MB/s (482–577)** | 314.2 MB/s (277–353) | +70.4% | **587.5 MB/s (565–625)** | 511.7 MB/s (500–526) | +14.8% | 2.73 (1.62c) / 2.59 (1.53c) | 3.54 (1.82c) / 2.22 (1.14c) | 1.83 / 2.06 ms |
| `ss-2022` | **941.0 MB/s (636–1071)** | 518.8 MB/s (427–602) | +81.4% | **1283.2 MB/s (1121–1317)** | 1077.8 MB/s (997–1205) | +19.1% | 1.02 (1.28c) / 1.49 (1.86c) | 1.37 (1.50c) / 1.17 (1.28c) | 1.75 / 1.92 ms |
| `ss-2022-multi` | **666.2 MB/s (291–736)** | 450.6 MB/s (340–647) | +47.8% | **865.2 MB/s (709–949)** | 1024.4 MB/s (934–1160) | -15.5% | 1.12 (0.92c) / 1.25 (1.02c) | 1.27 (1.32c) / 1.15 (1.20c) | 2.21 / 1.88 ms |
| `vless-plain` | **937.6 MB/s (405–1177)** | 863.5 MB/s (477–2005) | +8.6% | **2073.2 MB/s (1754–2201)** | 2225.8 MB/s (1800–2479) | -6.9% | 0.37 (0.75c) / 0.61 (1.24c) | 0.56 (1.20c) / 0.64 (1.36c) | 1.99 / 1.88 ms |
| `vless-tls-vision` | **447.6 MB/s (394–506)** | 369.3 MB/s (313–378) | +21.2% | **637.2 MB/s (608–656)** | 644.3 MB/s (587–648) | -1.1% | 1.90 (1.21c) / 1.93 (1.23c) | 2.56 (1.62c) / 2.29 (1.45c) | 5.48 / 3.16 ms |
| `trojan-tls` | **637.3 MB/s (574–687)** | 323.6 MB/s (298–325) | +96.9% | **774.1 MB/s (725–788)** | 606.4 MB/s (559–651) | +27.7% | 1.78 (1.36c) / 2.25 (1.71c) | 2.61 (1.59c) / 1.98 (1.20c) | 5.00 / 3.15 ms |
| `hysteria2`¹ | **99.3 MB/s (95–101)** | 90.8 MB/s (89–99) | +9.3% | **106.4 MB/s (105–114)** | 87.5 MB/s (87–88) | +21.5% | 9.18 (0.99c) / 16.87 (1.81c) | 22.12 (1.93c) / 14.72 (1.28c) | 1.93 / 2.06 ms |
| `snell-v6` | **697.1 MB/s (520–826)** | 319.2 MB/s (232–337) | +118.4% | **1091.3 MB/s (1004–1110)** | 495.3 MB/s (484–512) | +120.3% | 1.22 (1.31c) / 1.78 (1.92c) | 4.76 (2.35c) / 1.73 (0.86c) | 2.02 / 2.44 ms |
| `vmess` | **501.8 MB/s (461–565)** | 291.2 MB/s (234–310) | +72.3% | **600.2 MB/s (583–609)** | 536.9 MB/s (503–547) | +11.8% | 2.44 (1.46c) / 3.08 (1.84c) | 3.37 (1.78c) / 2.34 (1.24c) | 1.78 / 2.17 ms |
| `anytls`¹ | **584.6 MB/s (526–694)** | 507.9 MB/s (503–516) | +15.1% | **756.4 MB/s (700–758)** | 873.6 MB/s (795–900) | -13.4% | 2.05 (1.52c) / 2.44 (1.81c) | 1.83 (1.57c) / 1.90 (1.64c) | 1.63 / 1.83 ms |
| `tuic`¹ | **104.7 MB/s (104–111)** | 89.1 MB/s (84–93) | +17.6% | **107.2 MB/s (103–109)** | 86.9 MB/s (87–87) | +23.3% | 9.03 (0.97c) / 17.16 (1.83c) | 21.31 (1.85c) / 14.77 (1.28c) | 1.77 / 1.94 ms |
| `http` | **1250.4 MB/s (1119–2331)** | 1502.8 MB/s (657–2148) | -16.8% | **2625.4 MB/s (2225–2808)** | 2380.3 MB/s (2346–2488) | +10.3% | 0.39 (0.98c) / 0.73 (1.84c) | 0.64 (1.52c) / 0.44 (1.05c) | 1.78 / 1.96 ms |
| `socks` | **1905.8 MB/s (1391–2239)** | 1232.1 MB/s (647–2286) | +54.7% | **2593.9 MB/s (1903–2664)** | 2337.1 MB/s (2056–2519) | +11.0% | 0.39 (0.90c) / 0.41 (0.96c) | 0.54 (1.23c) / 0.46 (1.06c) | 1.76 / 2.08 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.69 / 0.78 ms | 1.76 / 1.98 ms | 12.06 / 13.05 ms |
| `ss-chacha20` | 0.71 / 0.79 ms | 1.83 / 2.06 ms | 2.14 / 21.21 ms |
| `ss-2022` | 0.70 / 0.88 ms | 1.75 / 1.92 ms | 12.08 / 24.21 ms |
| `ss-2022-multi` | 0.83 / 0.84 ms | 2.21 / 1.88 ms | 12.71 / 24.85 ms |
| `vless-plain` | 0.76 / 0.79 ms | 1.99 / 1.88 ms | 12.80 / 2.07 ms |
| `vless-tls-vision` | 4.25 / 1.98 ms | 5.48 / 3.16 ms | 15.69 / 24.37 ms |
| `trojan-tls` | 4.00 / 2.03 ms | 5.00 / 3.15 ms | 14.93 / 16.14 ms |
| `hysteria2` | 0.53 / 0.54 ms | 1.93 / 2.06 ms | 12.44 / 18.35 ms |
| `snell-v6` | 0.74 / 0.88 ms | 2.02 / 2.44 ms | 12.35 / 2.65 ms |
| `vmess` | 0.70 / 0.82 ms | 1.78 / 2.17 ms | 1.97 / 27.17 ms |
| `anytls` | 0.45 / 0.58 ms | 1.63 / 1.83 ms | 12.25 / 24.28 ms |
| `tuic` | 0.50 / 0.53 ms | 1.77 / 1.94 ms | 12.55 / 2.15 ms |
| `http` | 0.85 / 1.02 ms | 1.78 / 1.96 ms | 12.30 / 25.16 ms |
| `socks` | 1.16 / 1.38 ms | 1.76 / 2.08 ms | 12.26 / 15.37 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **522.1 MB/s (462–627)** | 496.8 MB/s (462–555) | +5.1% | **650.5 MB/s (610–675)** | 674.6 MB/s (633–680) | -3.6% | 2.32 (1.50c) / 2.42 (1.56c) | 2.20 (1.45c) / 2.76 (1.82c) | 1.76 / 1.91 ms |
| `ss-chacha20` | **535.4 MB/s (482–577)** | 460.8 MB/s (295–539) | +16.2% | **587.5 MB/s (565–625)** | 565.4 MB/s (533–588) | +3.9% | 2.73 (1.62c) / 2.59 (1.53c) | 2.49 (1.40c) / 2.66 (1.49c) | 1.83 / 2.07 ms |
| `ss-2022` | **941.0 MB/s (636–1071)** | 771.2 MB/s (434–949) | +22.0% | **1283.2 MB/s (1121–1317)** | 1262.3 MB/s (1144–1319) | +1.7% | 1.02 (1.28c) / 1.49 (1.86c) | 1.12 (1.39c) / 1.25 (1.54c) | 1.75 / 1.86 ms |
| `ss-2022-multi` | **666.2 MB/s (291–736)** | 692.4 MB/s (626–1001) | -3.8% | **865.2 MB/s (709–949)** | 1249.2 MB/s (1024–1305) | -30.7% ⚠️ | 1.12 (0.92c) / 1.25 (1.02c) | 1.07 (1.29c) / 1.17 (1.41c) | 2.21 / 1.86 ms |
| `vless-plain` | **937.6 MB/s (405–1177)** | 655.0 MB/s (536–1079) | +43.1% | **2073.2 MB/s (1754–2201)** | 2235.3 MB/s (1347–2495) | -7.3% | 0.37 (0.75c) / 0.61 (1.24c) | 0.44 (0.80c) / 0.49 (0.89c) | 1.99 / 1.71 ms |
| `vless-tls-vision` | **447.6 MB/s (394–506)** | 441.1 MB/s (321–573) | +1.5% | **637.2 MB/s (608–656)** | 712.4 MB/s (706–728) | -10.5% | 1.90 (1.21c) / 1.93 (1.23c) | 2.29 (1.64c) / 2.17 (1.55c) | 5.48 / 2.80 ms |
| `trojan-tls` | **637.3 MB/s (574–687)** | 676.6 MB/s (669–708) | -5.8% | **774.1 MB/s (725–788)** | 678.3 MB/s (660–733) | +14.1% | 1.78 (1.36c) / 2.25 (1.71c) | 2.49 (1.72c) / 2.12 (1.47c) | 5.00 / 2.69 ms |
| `hysteria2`¹ | **99.3 MB/s (95–101)** | 73.3 MB/s (58–78) | +35.4% | **106.4 MB/s (105–114)** | 50.6 MB/s (49–52) | +110.2% | 9.18 (0.99c) / 16.87 (1.81c) | 30.03 (1.51c) / 25.76 (1.30c) | 1.93 / 1.88 ms |
| `snell-v6` | **697.1 MB/s (520–826)** | 608.9 MB/s (382–669) | +14.5% | **1091.3 MB/s (1004–1110)** | 929.9 MB/s (910–982) | +17.4% | 1.22 (1.31c) / 1.78 (1.92c) | 1.42 (1.33c) / 1.49 (1.40c) | 2.02 / 2.10 ms |
| `vmess` | **501.8 MB/s (461–565)** | N/A | N/A | **600.2 MB/s (583–609)** | N/A | N/A | 2.44 (1.46c) / 3.08 (1.84c) | N/A | 1.78 / N/A ms |
| `anytls`¹ | **584.6 MB/s (526–694)** | N/A | N/A | **756.4 MB/s (700–758)** | N/A | N/A | 2.05 (1.52c) / 2.44 (1.81c) | N/A | 1.63 / N/A ms |
| `tuic`¹ | **104.7 MB/s (104–111)** | N/A | N/A | **107.2 MB/s (103–109)** | N/A | N/A | 9.03 (0.97c) / 17.16 (1.83c) | N/A | 1.77 / N/A ms |
| `http` | **1250.4 MB/s (1119–2331)** | N/A | N/A | **2625.4 MB/s (2225–2808)** | N/A | N/A | 0.39 (0.98c) / 0.73 (1.84c) | N/A | 1.78 / N/A ms |
| `socks` | **1905.8 MB/s (1391–2239)** | N/A | N/A | **2593.9 MB/s (1903–2664)** | N/A | N/A | 0.39 (0.90c) / 0.41 (0.96c) | N/A | 1.76 / N/A ms |
