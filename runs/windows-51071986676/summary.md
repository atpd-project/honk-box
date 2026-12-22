## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.27 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **402.5 MB/s (305–480)** | 302.3 MB/s (253–366) | +33.1% | **431.6 MB/s (404–468)** | 567.3 MB/s (542–574) | -23.9% | 2.71 (1.18c) / 2.42 (1.05c) | 3.17 (1.78c) / 1.93 (1.08c) | 2.37 / 1.94 ms |
| `ss-chacha20` | **433.5 MB/s (247–521)** | 301.1 MB/s (269–364) | +43.9% | **366.6 MB/s (335–383)** | 528.8 MB/s (494–532) | -30.7% ⚠️ | 2.64 (0.94c) / 3.08 (1.10c) | 3.44 (1.78c) / 2.27 (1.18c) | 2.14 / 1.93 ms |
| `ss-2022` | **560.1 MB/s (360–624)** | 379.5 MB/s (305–509) | +47.6% | **714.0 MB/s (651–779)** | 1092.0 MB/s (854–1174) | -34.6% ⚠️ | 1.15 (0.81c) / 1.29 (0.91c) | 1.39 (1.46c) / 1.32 (1.39c) | 2.38 / 1.91 ms |
| `ss-2022-multi` | **558.9 MB/s (480–614)** | 495.8 MB/s (369–711) | +12.7% | **779.8 MB/s (723–855)** | 1143.0 MB/s (997–1209) | -31.8% | 1.02 (0.81c) / 1.42 (1.12c) | 1.27 (1.40c) / 1.05 (1.16c) | 2.12 / 1.97 ms |
| `vless-plain` | **1212.4 MB/s (959–1474)** | 591.5 MB/s (433–2327) | +105.0% | **1773.8 MB/s (1497–1844)** | 2333.9 MB/s (1918–2558) | -24.0% | 0.32 (0.54c) / 0.71 (1.20c) | 0.46 (1.04c) / 0.56 (1.26c) | 2.03 / 1.87 ms |
| `vless-tls-vision` | **414.0 MB/s (280–420)** | 365.6 MB/s (358–387) | +13.2% | **434.4 MB/s (426–486)** | 588.3 MB/s (560–645) | -26.2% | 2.56 (1.15c) / 2.00 (0.90c) | 2.34 (1.40c) / 2.17 (1.30c) | 6.02 / 3.19 ms |
| `trojan-tls` | **359.7 MB/s (313–415)** | 388.6 MB/s (316–396) | -7.4% | **463.7 MB/s (402–508)** | 646.8 MB/s (587–648) | -28.3% ⚠️ | 2.03 (0.94c) / 2.32 (1.07c) | 2.56 (1.62c) / 2.10 (1.33c) | 6.22 / 3.06 ms |
| `hysteria2`¹ | **92.6 MB/s (84–106)** | 89.5 MB/s (87–96) | +3.4% | **96.7 MB/s (51–101)** | 87.7 MB/s (85–88) | +10.2% ⚠️ | 11.13 (0.91c) / 13.84 (1.14c) | 21.22 (1.84c) / 14.38 (1.25c) | 1.93 / 2.04 ms |
| `snell-v6` | **509.0 MB/s (447–607)** | 259.4 MB/s (226–318) | +96.2% | **731.9 MB/s (692–797)** | 493.4 MB/s (478–513) | +48.3% ⚠️ | 1.25 (0.93c) / 1.78 (1.32c) | 4.39 (2.16c) / 1.93 (0.95c) | 2.41 / 2.44 ms |
| `vmess` | **390.0 MB/s (362–421)** | 276.6 MB/s (268–364) | +41.0% | **393.9 MB/s (362–441)** | 544.8 MB/s (498–552) | -27.7% | 2.64 (1.05c) / 3.00 (1.19c) | 3.22 (1.71c) / 2.25 (1.20c) | 2.18 / 2.05 ms |
| `anytls`¹ | **282.8 MB/s (216–361)** | 509.7 MB/s (503–519) | -44.5% | **498.3 MB/s (456–534)** | 874.5 MB/s (868–929) | -43.0% ⚠️ | 2.05 (1.02c) / 2.64 (1.31c) | 1.61 (1.43c) / 2.00 (1.77c) | 1.80 / 1.79 ms |
| `tuic`¹ | **108.0 MB/s (105–112)** | 93.8 MB/s (86–97) | +15.1% | **110.7 MB/s (110–113)** | 88.1 MB/s (87–88) | +25.7% | 8.77 (0.98c) / 16.33 (1.82c) | 21.95 (1.93c) / 14.67 (1.29c) | 1.65 / 1.89 ms |
| `http` | **1071.4 MB/s (915–2490)** | 912.7 MB/s (657–1716) | +17.4% | **2321.0 MB/s (2009–2661)** | 2121.8 MB/s (1184–2426) | +9.4% | 0.49 (1.15c) / 0.46 (1.09c) | 0.56 (1.04c) / 0.71 (1.31c) | 1.68 / 1.86 ms |
| `socks` | **1287.7 MB/s (884–1735)** | 1670.1 MB/s (558–1929) | -22.9% | **2458.4 MB/s (2206–2756)** | 2301.1 MB/s (1852–2472) | +6.8% | 0.29 (0.72c) / 0.59 (1.45c) | 0.46 (1.01c) / 0.46 (1.01c) | 1.73 / 1.88 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.90 / 0.77 ms | 2.37 / 1.94 ms | 12.75 / 20.78 ms |
| `ss-chacha20` | 0.79 / 0.78 ms | 2.14 / 1.93 ms | 12.85 / 24.30 ms |
| `ss-2022` | 0.82 / 0.90 ms | 2.38 / 1.91 ms | 12.92 / 26.99 ms |
| `ss-2022-multi` | 0.83 / 0.92 ms | 2.12 / 1.97 ms | 12.67 / 26.05 ms |
| `vless-plain` | 0.82 / 0.81 ms | 2.03 / 1.87 ms | 12.48 / 26.54 ms |
| `vless-tls-vision` | 4.95 / 2.00 ms | 6.02 / 3.19 ms | 16.54 / 15.19 ms |
| `trojan-tls` | 5.13 / 1.98 ms | 6.22 / 3.06 ms | 16.66 / 15.65 ms |
| `hysteria2` | 0.50 / 0.54 ms | 1.93 / 2.04 ms | 12.41 / 27.31 ms |
| `snell-v6` | 0.84 / 0.86 ms | 2.41 / 2.44 ms | 13.67 / 13.32 ms |
| `vmess` | 0.81 / 0.81 ms | 2.18 / 2.05 ms | 12.78 / 24.24 ms |
| `anytls` | 0.55 / 0.56 ms | 1.80 / 1.79 ms | 12.19 / 24.87 ms |
| `tuic` | 0.45 / 0.50 ms | 1.65 / 1.89 ms | 11.87 / 2.59 ms |
| `http` | 0.81 / 0.95 ms | 1.68 / 1.86 ms | 12.20 / 20.83 ms |
| `socks` | 1.20 / 1.31 ms | 1.73 / 1.88 ms | 12.03 / 16.10 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **402.5 MB/s (305–480)** | 476.1 MB/s (387–499) | -15.5% | **431.6 MB/s (404–468)** | 663.8 MB/s (634–681) | -35.0% ⚠️ | 2.71 (1.18c) / 2.42 (1.05c) | 2.39 (1.59c) / 2.12 (1.41c) | 2.37 / 1.77 ms |
| `ss-chacha20` | **433.5 MB/s (247–521)** | 467.3 MB/s (403–510) | -7.2% | **366.6 MB/s (335–383)** | 607.4 MB/s (581–625) | -39.6% ⚠️ | 2.64 (0.94c) / 3.08 (1.10c) | 2.71 (1.63c) / 2.61 (1.58c) | 2.14 / 1.81 ms |
| `ss-2022` | **560.1 MB/s (360–624)** | 637.7 MB/s (387–867) | -12.2% | **714.0 MB/s (651–779)** | 1068.7 MB/s (981–1197) | -33.2% ⚠️ | 1.15 (0.81c) / 1.29 (0.91c) | 1.20 (1.28c) / 1.20 (1.28c) | 2.38 / 2.08 ms |
| `ss-2022-multi` | **558.9 MB/s (480–614)** | 541.6 MB/s (388–732) | +3.2% | **779.8 MB/s (723–855)** | 1275.1 MB/s (1158–1327) | -38.8% ⚠️ | 1.02 (0.81c) / 1.42 (1.12c) | 0.93 (1.16c) / 1.32 (1.65c) | 2.12 / 1.79 ms |
| `vless-plain` | **1212.4 MB/s (959–1474)** | 763.6 MB/s (538–1674) | +58.8% | **1773.8 MB/s (1497–1844)** | 2263.5 MB/s (2079–2315) | -21.6% ⚠️ | 0.32 (0.54c) / 0.71 (1.20c) | 0.44 (0.98c) / 0.71 (1.58c) | 2.03 / 1.72 ms |
| `vless-tls-vision` | **414.0 MB/s (280–420)** | 449.1 MB/s (213–517) | -7.8% | **434.4 MB/s (426–486)** | 718.2 MB/s (608–726) | -39.5% ⚠️ | 2.56 (1.15c) / 2.00 (0.90c) | 2.25 (1.54c) / 2.22 (1.52c) | 6.02 / 2.84 ms |
| `trojan-tls` | **359.7 MB/s (313–415)** | 668.5 MB/s (441–719) | -46.2% | **463.7 MB/s (402–508)** | 718.4 MB/s (679–732) | -35.5% ⚠️ | 2.03 (0.94c) / 2.32 (1.07c) | 2.00 (1.41c) / 2.59 (1.83c) | 6.22 / 2.66 ms |
| `hysteria2`¹ | **92.6 MB/s (84–106)** | 71.0 MB/s (64–73) | +30.4% | **96.7 MB/s (51–101)** | 52.4 MB/s (49–53) | +84.3% ⚠️ | 11.13 (0.91c) / 13.84 (1.14c) | 29.03 (1.50c) / 24.71 (1.28c) | 1.93 / 1.94 ms |
| `snell-v6` | **509.0 MB/s (447–607)** | 565.8 MB/s (447–684) | -10.0% | **731.9 MB/s (692–797)** | 935.7 MB/s (775–981) | -21.8% ⚠️ | 1.25 (0.93c) / 1.78 (1.32c) | 1.69 (1.53c) / 1.78 (1.62c) | 2.41 / 2.11 ms |
| `vmess` | **390.0 MB/s (362–421)** | N/A | N/A | **393.9 MB/s (362–441)** | N/A | N/A | 2.64 (1.05c) / 3.00 (1.19c) | N/A | 2.18 / N/A ms |
| `anytls`¹ | **282.8 MB/s (216–361)** | N/A | N/A | **498.3 MB/s (456–534)** | N/A | N/A | 2.05 (1.02c) / 2.64 (1.31c) | N/A | 1.80 / N/A ms |
| `tuic`¹ | **108.0 MB/s (105–112)** | N/A | N/A | **110.7 MB/s (110–113)** | N/A | N/A | 8.77 (0.98c) / 16.33 (1.82c) | N/A | 1.65 / N/A ms |
| `http` | **1071.4 MB/s (915–2490)** | N/A | N/A | **2321.0 MB/s (2009–2661)** | N/A | N/A | 0.49 (1.15c) / 0.46 (1.09c) | N/A | 1.68 / N/A ms |
| `socks` | **1287.7 MB/s (884–1735)** | N/A | N/A | **2458.4 MB/s (2206–2756)** | N/A | N/A | 0.29 (0.72c) / 0.59 (1.45c) | N/A | 1.73 / N/A ms |
