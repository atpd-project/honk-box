## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **541.0 MB/s (464–622)** | 291.1 MB/s (240–318) | +85.9% | **631.5 MB/s (581–663)** | 560.8 MB/s (507–579) | +12.6% | 2.15 (1.33c) / 2.73 (1.70c) | 3.39 (1.85c) / 2.05 (1.12c) | 1.88 / 1.99 ms |
| `ss-chacha20` | **544.9 MB/s (456–579)** | 242.0 MB/s (229–318) | +125.2% | **578.8 MB/s (572–607)** | 503.4 MB/s (434–536) | +15.0% | 2.71 (1.59c) / 2.49 (1.46c) | 3.66 (1.81c) / 2.25 (1.11c) | 2.08 / 2.02 ms |
| `ss-2022` | **674.0 MB/s (529–781)** | 377.9 MB/s (217–621) | +78.4% | **1124.4 MB/s (1018–1142)** | 1043.2 MB/s (920–1161) | +7.8% | 0.95 (1.04c) / 1.44 (1.58c) | 1.20 (1.24c) / 1.39 (1.44c) | 1.99 / 1.90 ms |
| `vless-plain` | **1098.2 MB/s (700–1521)** | 864.4 MB/s (673–1948) | +27.0% | **2202.8 MB/s (1964–2280)** | 2073.8 MB/s (1991–2409) | +6.2% | 0.39 (0.84c) / 0.66 (1.42c) | 0.54 (1.14c) / 0.56 (1.19c) | 1.97 / 1.97 ms |
| `vless-tls-vision` | **526.1 MB/s (250–622)** | 374.2 MB/s (347–381) | +40.6% | **690.0 MB/s (668–720)** | 600.4 MB/s (579–645) | +14.9% | 2.00 (1.38c) / 1.73 (1.20c) | 2.59 (1.56c) / 2.15 (1.30c) | 5.11 / 3.17 ms |
| `trojan-tls` | **588.6 MB/s (472–666)** | 343.7 MB/s (271–409) | +71.3% | **741.6 MB/s (722–773)** | 621.4 MB/s (584–643) | +19.3% | 1.81 (1.35c) / 2.47 (1.84c) | 2.47 (1.52c) / 2.47 (1.52c) | 5.03 / 3.24 ms |
| `hysteria2` | **86.8 MB/s (78–96)** | 92.5 MB/s (91–96) | -6.1% | **104.8 MB/s (89–106)** | 86.1 MB/s (85–87) | +21.7% | 9.42 (0.96c) / 16.82 (1.71c) | 22.44 (1.93c) / 15.16 (1.31c) | 1.85 / 2.01 ms |
| `snell-v6` | **711.7 MB/s (586–837)** | 306.7 MB/s (265–328) | +132.1% | **1058.7 MB/s (990–1089)** | 480.9 MB/s (467–503) | +120.2% | 1.32 (1.38c) / 1.71 (1.78c) | 4.22 (2.04c) / 1.95 (0.95c) | 2.03 / 2.43 ms |
| `vmess` | **558.1 MB/s (499–629)** | 303.5 MB/s (246–328) | +83.9% | **570.1 MB/s (493–603)** | 536.7 MB/s (476–542) | +6.2% | 2.93 (1.63c) / 2.73 (1.52c) | 3.35 (1.74c) / 2.17 (1.13c) | 1.86 / 2.12 ms |
| `anytls` | **524.5 MB/s (472–644)** | 499.4 MB/s (435–511) | +5.0% | **735.2 MB/s (670–748)** | 804.4 MB/s (738–879) | -8.6% | 1.81 (1.29c) / 2.71 (1.94c) | 1.59 (1.28c) / 2.05 (1.65c) | 1.59 / 1.67 ms |
| `tuic` | **105.2 MB/s (104–107)** | 90.8 MB/s (87–93) | +15.9% | **106.8 MB/s (105–108)** | 86.8 MB/s (86–88) | +22.9% | 9.01 (0.96c) / 16.65 (1.77c) | 22.63 (1.96c) / 15.28 (1.33c) | 1.76 / 1.94 ms |
| `http` | **1429.5 MB/s (816–2157)** | 912.2 MB/s (640–1814) | +56.7% | **2472.7 MB/s (2391–2623)** | 2349.7 MB/s (1359–2495) | +5.2% ⚠️ | 0.32 (0.80c) / 0.81 (2.02c) | 0.41 (0.83c) / 0.61 (1.22c) | 1.76 / 1.86 ms |
| `socks` | **2029.7 MB/s (1686–2184)** | 757.4 MB/s (537–1060) | +168.0% | **2273.0 MB/s (2034–2401)** | 1946.6 MB/s (1727–2423) | +16.8% | 0.39 (0.87c) / 0.81 (1.79c) | 0.54 (1.06c) / 0.61 (1.20c) | 1.72 / 1.91 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.71 / 0.79 ms | 1.88 / 1.99 ms | 12.08 / 19.84 ms |
| `ss-chacha20` | 0.79 / 0.81 ms | 2.08 / 2.02 ms | 12.72 / 21.50 ms |
| `ss-2022` | 0.76 / 0.84 ms | 1.99 / 1.90 ms | 12.22 / 22.35 ms |
| `vless-plain` | 0.76 / 0.84 ms | 1.97 / 1.97 ms | 12.53 / 26.27 ms |
| `vless-tls-vision` | 4.07 / 1.99 ms | 5.11 / 3.17 ms | 15.52 / 25.49 ms |
| `trojan-tls` | 4.03 / 2.09 ms | 5.03 / 3.24 ms | 15.32 / 18.28 ms |
| `hysteria2` | 0.47 / 0.53 ms | 1.85 / 2.01 ms | 12.26 / 26.16 ms |
| `snell-v6` | 0.74 / 0.85 ms | 2.03 / 2.43 ms | 12.55 / 14.15 ms |
| `vmess` | 0.69 / 0.82 ms | 1.86 / 2.12 ms | 11.64 / 23.09 ms |
| `anytls` | 0.45 / 0.51 ms | 1.59 / 1.67 ms | 11.70 / 19.85 ms |
| `tuic` | 0.51 / 0.51 ms | 1.76 / 1.94 ms | 12.26 / 15.87 ms |
| `http` | 0.84 / 0.93 ms | 1.76 / 1.86 ms | 12.06 / 2.02 ms |
| `socks` | 1.18 / 1.29 ms | 1.72 / 1.91 ms | 12.08 / 14.54 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **541.0 MB/s (464–622)** | 434.9 MB/s (401–672) | +24.4% | **631.5 MB/s (581–663)** | 663.7 MB/s (609–675) | -4.8% | 2.15 (1.33c) / 2.73 (1.70c) | 2.29 (1.51c) / 2.52 (1.65c) | 1.88 / 2.01 ms |
| `ss-chacha20` | **544.9 MB/s (456–579)** | 462.5 MB/s (407–650) | +17.8% | **578.8 MB/s (572–607)** | 601.2 MB/s (573–612) | -3.7% | 2.71 (1.59c) / 2.49 (1.46c) | 2.95 (1.75c) / 2.56 (1.52c) | 2.08 / 1.83 ms |
| `ss-2022` | **674.0 MB/s (529–781)** | 543.8 MB/s (484–751) | +23.9% | **1124.4 MB/s (1018–1142)** | 1233.7 MB/s (1021–1317) | -8.9% | 0.95 (1.04c) / 1.44 (1.58c) | 1.17 (1.41c) / 1.17 (1.41c) | 1.99 / 1.91 ms |
| `vless-plain` | **1098.2 MB/s (700–1521)** | 690.2 MB/s (357–1501) | +59.1% | **2202.8 MB/s (1964–2280)** | 2378.2 MB/s (1322–2419) | -7.4% | 0.39 (0.84c) / 0.66 (1.42c) | 0.41 (0.82c) / 0.78 (1.55c) | 1.97 / 1.74 ms |
| `vless-tls-vision` | **526.1 MB/s (250–622)** | 378.0 MB/s (335–444) | +39.2% | **690.0 MB/s (668–720)** | 702.9 MB/s (672–719) | -1.8% | 2.00 (1.38c) / 1.73 (1.20c) | 2.03 (1.42c) / 2.69 (1.88c) | 5.11 / 2.81 ms |
| `trojan-tls` | **588.6 MB/s (472–666)** | 618.6 MB/s (499–741) | -4.9% | **741.6 MB/s (722–773)** | 651.0 MB/s (624–720) | +13.9% | 1.81 (1.35c) / 2.47 (1.84c) | 2.20 (1.44c) / 2.05 (1.35c) | 5.03 / 3.18 ms |
| `hysteria2` | **86.8 MB/s (78–96)** | 67.7 MB/s (57–71) | +28.2% | **104.8 MB/s (89–106)** | 51.3 MB/s (51–52) | +104.1% | 9.42 (0.96c) / 16.82 (1.71c) | 29.91 (1.53c) / 25.85 (1.32c) | 1.85 / 1.74 ms |
| `snell-v6` | **711.7 MB/s (586–837)** | 654.5 MB/s (389–679) | +8.7% | **1058.7 MB/s (990–1089)** | 926.1 MB/s (876–984) | +14.3% | 1.32 (1.38c) / 1.71 (1.78c) | 1.93 (1.79c) / 1.54 (1.42c) | 2.03 / 2.06 ms |
| `vmess` | **558.1 MB/s (499–629)** | N/A | N/A | **570.1 MB/s (493–603)** | N/A | N/A | 2.93 (1.63c) / 2.73 (1.52c) | N/A | 1.86 / N/A ms |
| `anytls` | **524.5 MB/s (472–644)** | N/A | N/A | **735.2 MB/s (670–748)** | N/A | N/A | 1.81 (1.29c) / 2.71 (1.94c) | N/A | 1.59 / N/A ms |
| `tuic` | **105.2 MB/s (104–107)** | N/A | N/A | **106.8 MB/s (105–108)** | N/A | N/A | 9.01 (0.96c) / 16.65 (1.77c) | N/A | 1.76 / N/A ms |
| `http` | **1429.5 MB/s (816–2157)** | N/A | N/A | **2472.7 MB/s (2391–2623)** | N/A | N/A | 0.32 (0.80c) / 0.81 (2.02c) | N/A | 1.76 / N/A ms |
| `socks` | **2029.7 MB/s (1686–2184)** | N/A | N/A | **2273.0 MB/s (2034–2401)** | N/A | N/A | 0.39 (0.87c) / 0.81 (1.79c) | N/A | 1.72 / N/A ms |
