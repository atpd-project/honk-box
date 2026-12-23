## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `21.86 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **549.9 MB/s (438–682)** | 353.0 MB/s (308–397) | +55.8% | **671.3 MB/s (636–685)** | 535.6 MB/s (526–567) | +25.3% | 2.20 (1.46c) / 2.54 (1.68c) | 3.32 (1.79c) / 2.20 (1.19c) | 1.79 / 1.97 ms |
| `ss-chacha20` | **509.4 MB/s (395–628)** | 298.2 MB/s (228–324) | +70.8% | **581.2 MB/s (576–613)** | 517.0 MB/s (492–526) | +12.4% | 2.83 (1.67c) / 2.83 (1.67c) | 3.64 (1.86c) / 2.08 (1.06c) | 1.74 / 2.08 ms |
| `ss-2022` | **503.3 MB/s (469–612)** | 620.2 MB/s (503–689) | -18.8% | **1112.4 MB/s (995–1188)** | 1108.8 MB/s (887–1138) | +0.3% | 1.05 (1.15c) / 1.34 (1.47c) | 1.20 (1.23c) / 1.37 (1.41c) | 2.02 / 2.02 ms |
| `ss-2022-multi` | **604.2 MB/s (510–820)** | 461.8 MB/s (404–739) | +30.9% | **1100.9 MB/s (1025–1168)** | 997.9 MB/s (944–1179) | +10.3% | 1.17 (1.27c) / 1.34 (1.46c) | 1.37 (1.40c) / 1.29 (1.32c) | 1.95 / 2.03 ms |
| `vless-plain` | **1699.3 MB/s (953–2272)** | 1592.1 MB/s (671–2304) | +6.7% | **2575.4 MB/s (2176–2636)** | 2332.7 MB/s (1816–2429) | +10.4% | 0.39 (0.98c) / 0.76 (1.89c) | 0.46 (1.01c) / 0.56 (1.23c) | 1.72 / 1.93 ms |
| `vless-tls-vision` | **539.8 MB/s (501–683)** | 303.6 MB/s (287–378) | +77.8% | **762.7 MB/s (750–795)** | 611.1 MB/s (574–655) | +24.8% | 1.49 (1.14c) / 2.71 (2.08c) | 3.00 (1.84c) / 1.95 (1.20c) | 2.58 / 3.09 ms |
| `trojan-tls` | **581.7 MB/s (471–709)** | 357.4 MB/s (281–371) | +62.8% | **815.5 MB/s (752–820)** | 619.2 MB/s (613–672) | +31.7% | 1.51 (1.21c) / 2.39 (1.92c) | 2.52 (1.58c) / 2.05 (1.29c) | 2.48 / 3.17 ms |
| `hysteria2`¹ | **93.0 MB/s (89–100)** | 89.1 MB/s (86–95) | +4.3% | **85.1 MB/s (55–93)** | 87.6 MB/s (87–88) | -2.9% ⚠️ | 12.18 (0.90c) / 17.14 (1.26c) | 23.32 (2.04c) / 14.01 (1.23c) | 1.83 / 1.95 ms |
| `snell-v6` | **564.9 MB/s (477–701)** | 272.9 MB/s (192–315) | +107.0% | **1146.9 MB/s (979–1184)** | 484.2 MB/s (464–504) | +136.9% | 0.88 (0.97c) / 1.85 (2.05c) | 4.44 (2.15c) / 1.88 (0.91c) | 2.08 / 2.41 ms |
| `vmess` | **457.0 MB/s (441–565)** | 300.4 MB/s (230–338) | +52.1% | **607.6 MB/s (578–629)** | 521.2 MB/s (516–534) | +16.6% | 2.29 (1.38c) / 2.78 (1.67c) | 3.39 (1.78c) / 2.03 (1.06c) | 1.87 / 2.01 ms |
| `anytls`¹ | **619.7 MB/s (453–673)** | 502.5 MB/s (406–513) | +23.3% | **731.4 MB/s (696–758)** | 881.0 MB/s (845–898) | -17.0% | 1.71 (1.24c) / 2.52 (1.82c) | 1.64 (1.43c) / 2.05 (1.79c) | 1.57 / 2.09 ms |
| `tuic`¹ | **94.9 MB/s (91–103)** | 93.8 MB/s (90–97) | +1.2% | **97.9 MB/s (95–100)** | 88.2 MB/s (87–89) | +11.1% | 9.84 (0.96c) / 16.43 (1.60c) | 21.39 (1.88c) / 14.26 (1.26c) | 1.74 / 1.93 ms |
| `http` | **1391.8 MB/s (994–1929)** | 706.5 MB/s (629–1110) | +97.0% | **2513.0 MB/s (2195–2745)** | 2359.5 MB/s (2029–2443) | +6.5% | 0.54 (1.32c) / 0.41 (1.02c) | 0.41 (0.95c) / 0.49 (1.12c) | 1.83 / 1.85 ms |
| `socks` | **1689.5 MB/s (906–2262)** | 1313.5 MB/s (1210–2022) | +28.6% | **2582.2 MB/s (2553–2649)** | 2338.5 MB/s (1985–2520) | +10.4% | 0.37 (0.95c) / 0.56 (1.46c) | 0.32 (0.71c) / 0.51 (1.14c) | 1.77 / 1.88 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.69 / 0.79 ms | 1.79 / 1.97 ms | 11.88 / 25.95 ms |
| `ss-chacha20` | 0.69 / 0.84 ms | 1.74 / 2.08 ms | 12.02 / 26.75 ms |
| `ss-2022` | 0.76 / 0.95 ms | 2.02 / 2.02 ms | 12.06 / 16.11 ms |
| `ss-2022-multi` | 0.75 / 0.90 ms | 1.95 / 2.03 ms | 12.07 / 24.45 ms |
| `vless-plain` | 0.70 / 0.81 ms | 1.72 / 1.93 ms | 12.01 / 23.94 ms |
| `vless-tls-vision` | 1.55 / 1.96 ms | 2.58 / 3.09 ms | 13.14 / 3.88 ms |
| `trojan-tls` | 1.52 / 2.03 ms | 2.48 / 3.17 ms | 12.65 / 24.79 ms |
| `hysteria2` | 0.48 / 0.50 ms | 1.83 / 1.95 ms | 12.18 / 24.70 ms |
| `snell-v6` | 0.76 / 0.84 ms | 2.08 / 2.41 ms | 12.43 / 16.06 ms |
| `vmess` | 0.73 / 0.78 ms | 1.87 / 2.01 ms | 12.23 / 13.30 ms |
| `anytls` | 0.43 / 0.63 ms | 1.57 / 2.09 ms | 11.68 / 22.88 ms |
| `tuic` | 0.48 / 0.52 ms | 1.74 / 1.93 ms | 11.80 / 15.67 ms |
| `http` | 0.89 / 0.93 ms | 1.83 / 1.85 ms | 11.73 / 1.95 ms |
| `socks` | 1.20 / 1.30 ms | 1.77 / 1.88 ms | 12.26 / 12.81 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **549.9 MB/s (438–682)** | 538.3 MB/s (417–716) | +2.2% | **671.3 MB/s (636–685)** | 631.7 MB/s (577–692) | +6.3% | 2.20 (1.46c) / 2.54 (1.68c) | 2.52 (1.60c) / 2.25 (1.43c) | 1.79 / 2.60 ms |
| `ss-chacha20` | **509.4 MB/s (395–628)** | 380.8 MB/s (231–520) | +33.8% | **581.2 MB/s (576–613)** | 409.7 MB/s (374–454) | +41.9% ⚠️ | 2.83 (1.67c) / 2.83 (1.67c) | 2.93 (1.19c) / 2.76 (1.13c) | 1.74 / 1.91 ms |
| `ss-2022` | **503.3 MB/s (469–612)** | 750.5 MB/s (637–845) | -32.9% | **1112.4 MB/s (995–1188)** | 1279.2 MB/s (1188–1326) | -13.0% | 1.05 (1.15c) / 1.34 (1.47c) | 1.15 (1.45c) / 1.44 (1.81c) | 2.02 / 1.82 ms |
| `ss-2022-multi` | **604.2 MB/s (510–820)** | 548.9 MB/s (493–716) | +10.1% | **1100.9 MB/s (1025–1168)** | 1176.4 MB/s (1042–1272) | -6.4% | 1.17 (1.27c) / 1.34 (1.46c) | 1.10 (1.28c) / 1.37 (1.59c) | 1.95 / 2.16 ms |
| `vless-plain` | **1699.3 MB/s (953–2272)** | 600.1 MB/s (483–1306) | +183.2% | **2575.4 MB/s (2176–2636)** | 2102.5 MB/s (1809–2329) | +22.5% | 0.39 (0.98c) / 0.76 (1.89c) | 0.54 (1.10c) / 0.59 (1.20c) | 1.72 / 2.32 ms |
| `vless-tls-vision` | **539.8 MB/s (501–683)** | 442.6 MB/s (244–668) | +22.0% | **762.7 MB/s (750–795)** | 719.6 MB/s (674–729) | +6.0% | 1.49 (1.14c) / 2.71 (2.08c) | 2.32 (1.63c) / 2.25 (1.58c) | 2.58 / 2.79 ms |
| `trojan-tls` | **581.7 MB/s (471–709)** | 617.2 MB/s (463–748) | -5.8% | **815.5 MB/s (752–820)** | 707.7 MB/s (675–734) | +15.2% | 1.51 (1.21c) / 2.39 (1.92c) | 2.03 (1.42c) / 2.56 (1.80c) | 2.48 / 2.86 ms |
| `hysteria2`¹ | **93.0 MB/s (89–100)** | 69.1 MB/s (62–71) | +34.6% | **85.1 MB/s (55–93)** | 51.6 MB/s (50–53) | +64.7% | 12.18 (0.90c) / 17.14 (1.26c) | 29.88 (1.54c) / 25.34 (1.30c) | 1.83 / 1.84 ms |
| `snell-v6` | **564.9 MB/s (477–701)** | 449.6 MB/s (334–595) | +25.6% | **1146.9 MB/s (979–1184)** | 947.2 MB/s (877–982) | +21.1% | 0.88 (0.97c) / 1.85 (2.05c) | 1.56 (1.46c) / 1.71 (1.60c) | 2.08 / 2.10 ms |
| `vmess` | **457.0 MB/s (441–565)** | N/A | N/A | **607.6 MB/s (578–629)** | N/A | N/A | 2.29 (1.38c) / 2.78 (1.67c) | N/A | 1.87 / N/A ms |
| `anytls`¹ | **619.7 MB/s (453–673)** | N/A | N/A | **731.4 MB/s (696–758)** | N/A | N/A | 1.71 (1.24c) / 2.52 (1.82c) | N/A | 1.57 / N/A ms |
| `tuic`¹ | **94.9 MB/s (91–103)** | N/A | N/A | **97.9 MB/s (95–100)** | N/A | N/A | 9.84 (0.96c) / 16.43 (1.60c) | N/A | 1.74 / N/A ms |
| `http` | **1391.8 MB/s (994–1929)** | N/A | N/A | **2513.0 MB/s (2195–2745)** | N/A | N/A | 0.54 (1.32c) / 0.41 (1.02c) | N/A | 1.83 / N/A ms |
| `socks` | **1689.5 MB/s (906–2262)** | N/A | N/A | **2582.2 MB/s (2553–2649)** | N/A | N/A | 0.37 (0.95c) / 0.56 (1.46c) | N/A | 1.77 / N/A ms |
