## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **638.5 MB/s (520–844)** | 342.6 MB/s (338–485) | +86.4% | **858.4 MB/s (776–885)** | 715.8 MB/s (706–775) | +19.9% | 1.37 (1.16c) / 2.22 (1.89c) | 2.15 (1.56c) / 1.69 (1.23c) | 1.74 / 15.38 ms |
| `ss-chacha20` | **537.5 MB/s (448–633)** | 314.7 MB/s (171–408) | +70.8% | **690.6 MB/s (658–698)** | 613.9 MB/s (587–630) | +12.5% | 2.34 (1.60c) / 2.05 (1.40c) | 2.98 (1.81c) / 2.15 (1.31c) | 1.72 / 15.49 ms |
| `ss-2022` | **942.9 MB/s (564–1200)** | 395.9 MB/s (294–421) | +138.2% | **1429.8 MB/s (1329–1504)** | 1221.0 MB/s (1118–1438) | +17.1% | 0.78 (1.10c) / 1.25 (1.75c) | 1.10 (1.37c) / 0.90 (1.13c) | 1.73 / 14.87 ms |
| `vless-plain` | **1414.9 MB/s (950–1973)** | 636.0 MB/s (537–1396) | +122.5% | **2228.8 MB/s (1758–2324)** | 2079.2 MB/s (1604–2195) | +7.2% | 0.27 (0.56c) / 0.78 (1.64c) | 0.51 (1.02c) / 0.46 (0.92c) | 1.61 / 15.47 ms |
| `vless-tls-vision` | **584.2 MB/s (400–733)** | 524.1 MB/s (453–597) | +11.5% | **880.3 MB/s (804–902)** | 775.8 MB/s (718–857) | +13.5% | 1.17 (1.00c) / 1.73 (1.48c) | 2.03 (1.57c) / 1.73 (1.34c) | 5.19 / 14.43 ms |
| `trojan-tls` | **595.9 MB/s (547–745)** | 433.7 MB/s (418–557) | +37.4% | **922.8 MB/s (802–953)** | 820.4 MB/s (754–852) | +12.5% | 1.42 (1.27c) / 1.73 (1.55c) | 2.00 (1.63c) / 1.12 (0.91c) | 14.13 / 15.48 ms |
| `hysteria2` | **114.0 MB/s (110–127)** | 93.7 MB/s (79–101) | +21.7% | **136.2 MB/s (134–141)** | 141.8 MB/s (140–143) | -3.9% | 6.59 (0.90c) / 11.77 (1.61c) | 13.40 (1.90c) / 9.01 (1.28c) | 1.75 / 1.93 ms |
| `snell-v6` | **833.0 MB/s (554–901)** | 366.6 MB/s (239–407) | +127.2% | **1243.4 MB/s (1126–1270)** | 676.4 MB/s (629–701) | +83.8% | 0.85 (1.04c) / 1.44 (1.76c) | 2.93 (1.95c) / 1.61 (1.07c) | 11.90 / 2.50 ms |
| `vmess` | **658.6 MB/s (543–717)** | 304.8 MB/s (244–347) | +116.1% | **809.4 MB/s (742–836)** | 729.4 MB/s (653–770) | +11.0% | 1.81 (1.43c) / 2.27 (1.80c) | 2.27 (1.63c) / 1.78 (1.28c) | 1.91 / 15.25 ms |
| `anytls` | **665.3 MB/s (425–880)** | 784.8 MB/s (752–790) | -15.2% | **901.1 MB/s (821–946)** | 1094.4 MB/s (1015–1144) | -17.7% | 1.59 (1.40c) / 1.73 (1.53c) | 1.37 (1.48c) / 1.47 (1.58c) | 1.54 / 7.04 ms |
| `tuic` | **121.2 MB/s (119–128)** | 89.6 MB/s (85–110) | +35.3% | **141.4 MB/s (135–142)** | 141.2 MB/s (141–143) | +0.2% | 6.64 (0.93c) / 12.06 (1.69c) | 13.99 (1.98c) / 9.25 (1.31c) | 1.70 / 1.90 ms |
| `http` | **1248.4 MB/s (921–1569)** | 783.7 MB/s (584–1273) | +59.3% | **2289.3 MB/s (1973–2296)** | 1781.9 MB/s (1771–2198) | +28.5% | 0.41 (0.92c) / 0.59 (1.30c) | 0.61 (1.15c) / 0.78 (1.47c) | 6.60 / 15.04 ms |
| `socks` | **1137.0 MB/s (782–1618)** | 899.7 MB/s (466–1460) | +26.4% | **2022.7 MB/s (1927–2231)** | 1999.0 MB/s (1691–2224) | +1.2% | 0.49 (1.00c) / 0.66 (1.35c) | 0.46 (0.89c) / 0.61 (1.17c) | 1.72 / 15.50 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.64 / 14.27 ms | 1.74 / 15.38 ms | 12.30 / 16.10 ms |
| `ss-chacha20` | 0.66 / 14.34 ms | 1.72 / 15.49 ms | 12.16 / 16.44 ms |
| `ss-2022` | 0.65 / 13.82 ms | 1.73 / 14.87 ms | 12.06 / 16.30 ms |
| `vless-plain` | 0.61 / 14.35 ms | 1.61 / 15.47 ms | 12.20 / 16.05 ms |
| `vless-tls-vision` | 4.09 / 13.29 ms | 5.19 / 14.43 ms | 15.44 / 26.69 ms |
| `trojan-tls` | 13.10 / 14.36 ms | 14.13 / 15.48 ms | 15.45 / 18.87 ms |
| `hysteria2` | 0.42 / 0.51 ms | 1.75 / 1.93 ms | 12.28 / 25.41 ms |
| `snell-v6` | 10.61 / 0.86 ms | 11.90 / 2.50 ms | 12.68 / 24.33 ms |
| `vmess` | 0.70 / 13.98 ms | 1.91 / 15.25 ms | 12.51 / 25.29 ms |
| `anytls` | 0.44 / 5.75 ms | 1.54 / 7.04 ms | 12.00 / 16.54 ms |
| `tuic` | 0.45 / 0.52 ms | 1.70 / 1.90 ms | 12.47 / 22.30 ms |
| `http` | 5.80 / 14.15 ms | 6.60 / 15.04 ms | 12.03 / 16.35 ms |
| `socks` | 1.09 / 14.94 ms | 1.72 / 15.50 ms | 12.19 / 16.54 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **638.5 MB/s (520–844)** | 663.4 MB/s (324–793) | -3.8% | **858.4 MB/s (776–885)** | 889.2 MB/s (806–892) | -3.5% | 1.37 (1.16c) / 2.22 (1.89c) | 1.78 (1.53c) / 1.69 (1.44c) | 1.74 / 1.80 ms |
| `ss-chacha20` | **537.5 MB/s (448–633)** | 541.8 MB/s (413–649) | -0.8% | **690.6 MB/s (658–698)** | 684.7 MB/s (668–717) | +0.9% | 2.34 (1.60c) / 2.05 (1.40c) | 2.10 (1.44c) / 2.49 (1.71c) | 1.72 / 1.94 ms |
| `ss-2022` | **942.9 MB/s (564–1200)** | 548.6 MB/s (395–694) | +71.9% | **1429.8 MB/s (1329–1504)** | 1149.1 MB/s (1079–1308) | +24.4% | 0.78 (1.10c) / 1.25 (1.75c) | 1.05 (1.24c) / 1.05 (1.24c) | 1.73 / 1.74 ms |
| `vless-plain` | **1414.9 MB/s (950–1973)** | 926.5 MB/s (688–1104) | +52.7% | **2228.8 MB/s (1758–2324)** | 1945.4 MB/s (1571–2222) | +14.6% | 0.27 (0.56c) / 0.78 (1.64c) | 0.46 (0.87c) / 0.71 (1.33c) | 1.61 / 6.79 ms |
| `vless-tls-vision` | **584.2 MB/s (400–733)** | 484.9 MB/s (259–809) | +20.5% | **880.3 MB/s (804–902)** | 862.9 MB/s (847–989) | +2.0% | 1.17 (1.00c) / 1.73 (1.48c) | 1.59 (1.42c) / 1.85 (1.66c) | 5.19 / 2.78 ms |
| `trojan-tls` | **595.9 MB/s (547–745)** | 543.0 MB/s (290–870) | +9.8% | **922.8 MB/s (802–953)** | 937.0 MB/s (787–977) | -1.5% | 1.42 (1.27c) / 1.73 (1.55c) | 1.34 (1.21c) / 1.93 (1.74c) | 14.13 / 2.56 ms |
| `hysteria2` | **114.0 MB/s (110–127)** | 90.6 MB/s (73–110) | +25.9% | **136.2 MB/s (134–141)** | 77.1 MB/s (73–80) | +76.5% | 6.59 (0.90c) / 11.77 (1.61c) | 16.68 (1.27c) / 14.62 (1.12c) | 1.75 / 7.36 ms |
| `snell-v6` | **833.0 MB/s (554–901)** | 524.2 MB/s (417–727) | +58.9% | **1243.4 MB/s (1126–1270)** | 1132.1 MB/s (1058–1194) | +9.8% | 0.85 (1.04c) / 1.44 (1.76c) | 1.22 (1.37c) / 1.59 (1.78c) | 11.90 / 7.21 ms |
| `vmess` | **658.6 MB/s (543–717)** | N/A | N/A | **809.4 MB/s (742–836)** | N/A | N/A | 1.81 (1.43c) / 2.27 (1.80c) | N/A | 1.91 / N/A ms |
| `anytls` | **665.3 MB/s (425–880)** | N/A | N/A | **901.1 MB/s (821–946)** | N/A | N/A | 1.59 (1.40c) / 1.73 (1.53c) | N/A | 1.54 / N/A ms |
| `tuic` | **121.2 MB/s (119–128)** | N/A | N/A | **141.4 MB/s (135–142)** | N/A | N/A | 6.64 (0.93c) / 12.06 (1.69c) | N/A | 1.70 / N/A ms |
| `http` | **1248.4 MB/s (921–1569)** | N/A | N/A | **2289.3 MB/s (1973–2296)** | N/A | N/A | 0.41 (0.92c) / 0.59 (1.30c) | N/A | 6.60 / N/A ms |
| `socks` | **1137.0 MB/s (782–1618)** | N/A | N/A | **2022.7 MB/s (1927–2231)** | N/A | N/A | 0.49 (1.00c) / 0.66 (1.35c) | N/A | 1.72 / N/A ms |
