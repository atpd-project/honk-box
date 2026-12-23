## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `21.90 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **722.7 MB/s (628–851)** | 391.3 MB/s (311–440) | +84.7% | **911.7 MB/s (816–918)** | 741.0 MB/s (719–809) | +23.0% | 1.17 (1.04c) / 2.27 (2.02c) | 2.20 (1.65c) / 1.42 (1.06c) | 1.38 / 7.19 ms |
| `ss-chacha20` | **575.3 MB/s (522–658)** | 395.6 MB/s (261–478) | +45.4% | **825.6 MB/s (758–831)** | 693.8 MB/s (681–737) | +19.0% | 1.78 (1.44c) / 2.00 (1.62c) | 2.56 (1.80c) / 1.66 (1.17c) | 1.38 / 14.76 ms |
| `ss-2022` | **948.2 MB/s (794–1223)** | 523.5 MB/s (484–815) | +81.1% | **1644.6 MB/s (1482–1708)** | 1266.8 MB/s (1221–1414) | +29.8% | 0.71 (1.13c) / 1.10 (1.76c) | 1.00 (1.30c) / 0.98 (1.27c) | 1.36 / 14.71 ms |
| `ss-2022-multi` | **999.5 MB/s (809–1359)** | 571.8 MB/s (281–654) | +74.8% | **1344.4 MB/s (1174–1494)** | 1364.7 MB/s (1278–1482) | -1.5% | 0.66 (0.88c) / 1.25 (1.66c) | 1.12 (1.54c) / 1.10 (1.51c) | 1.72 / 15.48 ms |
| `vless-plain` | **1228.8 MB/s (899–2020)** | 972.0 MB/s (614–2827) | +26.4% | **2785.5 MB/s (2321–2827)** | 2884.5 MB/s (2533–3059) | -3.4% ⚠️ | 0.22 (0.59c) / 0.41 (1.11c) | 0.51 (1.45c) / 0.44 (1.24c) | 1.51 / 7.05 ms |
| `vless-tls-vision` | **583.4 MB/s (392–866)** | 399.7 MB/s (354–531) | +46.0% | **1053.3 MB/s (975–1078)** | 812.6 MB/s (770–897) | +29.6% | 0.98 (1.02c) / 2.25 (2.34c) | 1.88 (1.57c) / 1.66 (1.38c) | 12.91 / 15.55 ms |
| `trojan-tls` | **847.7 MB/s (685–883)** | 433.0 MB/s (390–543) | +95.8% | **1066.4 MB/s (964–1111)** | 839.4 MB/s (750–908) | +27.0% | 1.12 (1.19c) / 1.90 (2.01c) | 2.20 (1.83c) / 1.25 (1.04c) | 1.88 / 2.48 ms |
| `hysteria2`¹ | **89.8 MB/s (82–91)** | 74.2 MB/s (63–82) | +21.0% | **132.8 MB/s (131–136)** | 133.1 MB/s (131–134) | -0.2% | 6.93 (0.92c) / 13.01 (1.73c) | 13.77 (1.83c) / 9.96 (1.32c) | 1.50 / 6.72 ms |
| `snell-v6` | **777.5 MB/s (767–1046)** | 393.7 MB/s (249–472) | +97.5% | **1488.6 MB/s (1346–1572)** | 692.0 MB/s (670–727) | +115.1% | 0.83 (1.23c) / 1.22 (1.81c) | 3.17 (2.21c) / 1.22 (0.85c) | 1.58 / 1.85 ms |
| `vmess` | **738.5 MB/s (624–808)** | 290.2 MB/s (263–405) | +154.5% | **851.6 MB/s (788–870)** | 741.1 MB/s (651–761) | +14.9% | 1.85 (1.56c) / 2.27 (1.91c) | 2.27 (1.64c) / 1.64 (1.18c) | 1.42 / 15.56 ms |
| `anytls`¹ | **842.4 MB/s (677–865)** | 709.3 MB/s (471–740) | +18.8% | **1028.9 MB/s (942–1037)** | 1209.4 MB/s (1118–1239) | -14.9% | 1.29 (1.31c) / 1.83 (1.85c) | 1.10 (1.30c) / 1.49 (1.76c) | 1.42 / 1.38 ms |
| `tuic`¹ | **91.3 MB/s (89–94)** | 74.1 MB/s (58–88) | +23.3% | **133.4 MB/s (130–137)** | 131.6 MB/s (131–134) | +1.4% | 6.79 (0.91c) / 11.77 (1.57c) | 13.55 (1.79c) / 9.77 (1.29c) | 1.26 / 1.46 ms |
| `http` | **1473.3 MB/s (1260–2986)** | 599.8 MB/s (350–2733) | +145.6% | **3181.1 MB/s (2737–3358)** | 2868.0 MB/s (2050–3063) | +10.9% | 0.32 (0.99c) / 0.68 (2.13c) | 0.49 (1.25c) / 0.54 (1.37c) | 1.27 / 1.48 ms |
| `socks` | **1457.0 MB/s (1065–2564)** | 1723.8 MB/s (522–3027) | -15.5% | **3163.0 MB/s (2858–3243)** | 2911.7 MB/s (2480–3039) | +8.6% | 0.37 (1.12c) / 0.49 (1.50c) | 0.24 (0.69c) / 0.46 (1.32c) | 1.33 / 1.41 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.52 / 6.01 ms | 1.38 / 7.19 ms | 12.34 / 16.14 ms |
| `ss-chacha20` | 0.54 / 13.41 ms | 1.38 / 14.76 ms | 12.57 / 17.58 ms |
| `ss-2022` | 0.51 / 13.53 ms | 1.36 / 14.71 ms | 12.58 / 16.18 ms |
| `ss-2022-multi` | 0.65 / 14.28 ms | 1.72 / 15.48 ms | 12.98 / 18.77 ms |
| `vless-plain` | 0.58 / 5.90 ms | 1.51 / 7.05 ms | 12.95 / 25.89 ms |
| `vless-tls-vision` | 11.72 / 14.27 ms | 12.91 / 15.55 ms | 13.60 / 27.91 ms |
| `trojan-tls` | 1.15 / 1.62 ms | 1.88 / 2.48 ms | 2.04 / 16.12 ms |
| `hysteria2` | 0.41 / 5.41 ms | 1.50 / 6.72 ms | 13.28 / 17.44 ms |
| `snell-v6` | 0.57 / 0.62 ms | 1.58 / 1.85 ms | 12.52 / 15.24 ms |
| `vmess` | 0.55 / 14.14 ms | 1.42 / 15.56 ms | 12.75 / 19.70 ms |
| `anytls` | 0.41 / 0.47 ms | 1.42 / 1.38 ms | 12.40 / 27.23 ms |
| `tuic` | 0.36 / 0.41 ms | 1.26 / 1.46 ms | 12.32 / 26.14 ms |
| `http` | 0.63 / 0.75 ms | 1.27 / 1.48 ms | 12.07 / 22.28 ms |
| `socks` | 0.87 / 0.96 ms | 1.33 / 1.41 ms | 12.15 / 16.43 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **722.7 MB/s (628–851)** | 807.6 MB/s (643–878) | -10.5% | **911.7 MB/s (816–918)** | 928.9 MB/s (858–939) | -1.9% | 1.17 (1.04c) / 2.27 (2.02c) | 1.88 (1.72c) / 1.69 (1.54c) | 1.38 / 1.44 ms |
| `ss-chacha20` | **575.3 MB/s (522–658)** | 475.2 MB/s (350–776) | +21.1% | **825.6 MB/s (758–831)** | 758.7 MB/s (581–818) | +8.8% | 1.78 (1.44c) / 2.00 (1.62c) | 2.03 (1.46c) / 2.17 (1.57c) | 1.38 / 1.36 ms |
| `ss-2022` | **948.2 MB/s (794–1223)** | 738.8 MB/s (434–1198) | +28.3% | **1644.6 MB/s (1482–1708)** | 1560.8 MB/s (1492–1659) | +5.4% | 0.71 (1.13c) / 1.10 (1.76c) | 0.78 (1.23c) / 1.25 (1.96c) | 1.36 / 1.39 ms |
| `ss-2022-multi` | **999.5 MB/s (809–1359)** | 619.4 MB/s (459–801) | +61.4% | **1344.4 MB/s (1174–1494)** | 1543.5 MB/s (1384–1584) | -12.9% | 0.66 (0.88c) / 1.25 (1.66c) | 0.83 (1.26c) / 1.22 (1.85c) | 1.72 / 1.45 ms |
| `vless-plain` | **1228.8 MB/s (899–2020)** | 931.5 MB/s (423–2235) | +31.9% | **2785.5 MB/s (2321–2827)** | 2702.3 MB/s (1971–2890) | +3.1% ⚠️ | 0.22 (0.59c) / 0.41 (1.11c) | 0.59 (1.49c) / 0.41 (1.05c) | 1.51 / 1.26 ms |
| `vless-tls-vision` | **583.4 MB/s (392–866)** | 503.7 MB/s (246–702) | +15.8% | **1053.3 MB/s (975–1078)** | 969.7 MB/s (893–978) | +8.6% | 0.98 (1.02c) / 2.25 (2.34c) | 1.59 (1.51c) / 1.76 (1.68c) | 12.91 / 2.21 ms |
| `trojan-tls` | **847.7 MB/s (685–883)** | 881.6 MB/s (387–944) | -3.9% | **1066.4 MB/s (964–1111)** | 976.1 MB/s (882–996) | +9.2% | 1.12 (1.19c) / 1.90 (2.01c) | 1.59 (1.52c) / 1.83 (1.75c) | 1.88 / 2.38 ms |
| `hysteria2`¹ | **89.8 MB/s (82–91)** | 95.1 MB/s (84–104) | -5.6% | **132.8 MB/s (131–136)** | 74.6 MB/s (74–81) | +78.0% | 6.93 (0.92c) / 13.01 (1.73c) | 17.43 (1.31c) / 14.28 (1.08c) | 1.50 / 1.47 ms |
| `snell-v6` | **777.5 MB/s (767–1046)** | 658.8 MB/s (474–972) | +18.0% | **1488.6 MB/s (1346–1572)** | 1280.2 MB/s (1184–1286) | +16.3% | 0.83 (1.23c) / 1.22 (1.81c) | 1.07 (1.35c) / 1.64 (2.05c) | 1.58 / 1.64 ms |
| `vmess` | **738.5 MB/s (624–808)** | N/A | N/A | **851.6 MB/s (788–870)** | N/A | N/A | 1.85 (1.56c) / 2.27 (1.91c) | N/A | 1.42 / N/A ms |
| `anytls`¹ | **842.4 MB/s (677–865)** | N/A | N/A | **1028.9 MB/s (942–1037)** | N/A | N/A | 1.29 (1.31c) / 1.83 (1.85c) | N/A | 1.42 / N/A ms |
| `tuic`¹ | **91.3 MB/s (89–94)** | N/A | N/A | **133.4 MB/s (130–137)** | N/A | N/A | 6.79 (0.91c) / 11.77 (1.57c) | N/A | 1.26 / N/A ms |
| `http` | **1473.3 MB/s (1260–2986)** | N/A | N/A | **3181.1 MB/s (2737–3358)** | N/A | N/A | 0.32 (0.99c) / 0.68 (2.13c) | N/A | 1.27 / N/A ms |
| `socks` | **1457.0 MB/s (1065–2564)** | N/A | N/A | **3163.0 MB/s (2858–3243)** | N/A | N/A | 0.37 (1.12c) / 0.49 (1.50c) | N/A | 1.33 / N/A ms |
