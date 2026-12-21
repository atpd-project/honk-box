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
| `ss-aes256` | **701.2 MB/s (622–819)** | 453.0 MB/s (285–546) | +54.8% | **923.6 MB/s (872–937)** | 803.4 MB/s (767–818) | +15.0% | 1.83 (1.66c) / 1.83 (1.66c) | 2.27 (1.80c) / 1.69 (1.34c) | 1.27 / 1.57 ms |
| `ss-chacha20` | **677.6 MB/s (596–758)** | 406.3 MB/s (251–440) | +66.8% | **792.0 MB/s (749–850)** | 712.0 MB/s (671–741) | +11.2% | 2.10 (1.68c) / 1.81 (1.45c) | 2.54 (1.79c) / 1.64 (1.16c) | 1.30 / 1.42 ms |
| `ss-2022` | **828.7 MB/s (543–1072)** | 518.3 MB/s (349–1140) | +59.9% | **1452.9 MB/s (1385–1504)** | 1382.8 MB/s (1243–1640) | +5.1% | 0.71 (1.02c) / 1.29 (1.87c) | 0.90 (1.28c) / 1.02 (1.45c) | 1.37 / 12.83 ms |
| `vless-plain` | **1604.4 MB/s (952–2014)** | 912.8 MB/s (441–2235) | +75.8% | **2521.2 MB/s (2309–3013)** | 2539.5 MB/s (1752–3222) | -0.7% | 0.27 (0.70c) / 0.44 (1.14c) | 0.41 (1.02c) / 0.44 (1.08c) | 1.33 / 1.37 ms |
| `vless-tls-vision` | **576.4 MB/s (504–694)** | 540.7 MB/s (416–623) | +6.6% | **972.7 MB/s (952–1004)** | 898.0 MB/s (826–926) | +8.3% | 1.44 (1.41c) / 1.66 (1.62c) | 1.76 (1.56c) / 1.29 (1.15c) | 3.67 / 2.83 ms |
| `trojan-tls` | **603.4 MB/s (391–860)** | 470.8 MB/s (407–559) | +28.2% | **1061.0 MB/s (978–1086)** | 886.1 MB/s (868–908) | +19.7% | 1.25 (1.30c) / 1.78 (1.87c) | 1.73 (1.54c) / 1.47 (1.30c) | 3.72 / 2.27 ms |
| `hysteria2` | **107.1 MB/s (103–116)** | 62.4 MB/s (60–68) | +71.5% | **151.3 MB/s (151–155)** | 133.4 MB/s (131–135) | +13.4% | 6.23 (0.95c) / 10.64 (1.62c) | 14.38 (1.92c) / 9.86 (1.32c) | 1.27 / 1.39 ms |
| `snell-v6` | **1056.4 MB/s (841–1075)** | 350.4 MB/s (287–454) | +201.5% | **1479.5 MB/s (1348–1518)** | 724.1 MB/s (690–729) | +104.3% | 0.81 (1.17c) / 1.34 (1.95c) | 2.93 (2.10c) / 1.29 (0.93c) | 1.52 / 1.73 ms |
| `vmess` | **598.5 MB/s (286–808)** | 297.6 MB/s (242–442) | +101.1% | **855.6 MB/s (805–877)** | 798.0 MB/s (758–807) | +7.2% | 1.90 (1.60c) / 1.98 (1.66c) | 2.47 (1.94c) / 1.76 (1.38c) | 1.28 / 1.59 ms |
| `anytls` | **870.7 MB/s (788–890)** | 726.7 MB/s (587–735) | +19.8% | **1045.2 MB/s (963–1057)** | 1228.2 MB/s (1114–1237) | -14.9% | 1.20 (1.23c) / 1.71 (1.75c) | 1.25 (1.50c) / 1.37 (1.64c) | 1.12 / 1.23 ms |
| `tuic` | **117.3 MB/s (111–121)** | 66.9 MB/s (55–76) | +75.5% | **156.8 MB/s (152–159)** | 133.7 MB/s (133–135) | +17.3% | 6.13 (0.96c) / 10.96 (1.71c) | 13.87 (1.85c) / 9.94 (1.33c) | 1.23 / 1.41 ms |
| `http` | **1871.5 MB/s (1584–3115)** | 1877.3 MB/s (415–2919) | -0.3% | **3443.4 MB/s (3007–3617)** | 3002.6 MB/s (2044–3154) | +14.7% | 0.24 (0.82c) / 0.59 (1.97c) | 0.41 (1.15c) / 0.44 (1.22c) | 1.24 / 1.36 ms |
| `socks` | **1575.8 MB/s (928–3323)** | 919.3 MB/s (815–2708) | +71.4% | **3231.2 MB/s (2882–3565)** | 2760.8 MB/s (1989–3004) | +17.0% | 0.27 (0.85c) / 0.41 (1.31c) | 0.34 (0.86c) / 0.49 (1.23c) | 1.26 / 1.48 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.48 / 0.65 ms | 1.27 / 1.57 ms | 1.43 / 24.16 ms |
| `ss-chacha20` | 0.50 / 0.60 ms | 1.30 / 1.42 ms | 11.67 / 16.01 ms |
| `ss-2022` | 0.54 / 11.94 ms | 1.37 / 12.83 ms | 11.42 / 15.99 ms |
| `vless-plain` | 0.52 / 0.58 ms | 1.33 / 1.37 ms | 11.59 / 15.94 ms |
| `vless-tls-vision` | 2.95 / 1.79 ms | 3.67 / 2.83 ms | 14.00 / 27.83 ms |
| `trojan-tls` | 2.98 / 1.47 ms | 3.72 / 2.27 ms | 4.40 / 2.35 ms |
| `hysteria2` | 0.31 / 0.37 ms | 1.27 / 1.39 ms | 1.64 / 17.32 ms |
| `snell-v6` | 0.54 / 0.57 ms | 1.52 / 1.73 ms | 11.74 / 15.27 ms |
| `vmess` | 0.49 / 0.63 ms | 1.28 / 1.59 ms | 1.41 / 25.97 ms |
| `anytls` | 0.30 / 0.37 ms | 1.12 / 1.23 ms | 11.69 / 23.89 ms |
| `tuic` | 0.33 / 0.39 ms | 1.23 / 1.41 ms | 1.47 / 23.87 ms |
| `http` | 0.59 / 0.68 ms | 1.24 / 1.36 ms | 1.31 / 25.73 ms |
| `socks` | 0.84 / 1.04 ms | 1.26 / 1.48 ms | 11.57 / 20.49 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **701.2 MB/s (622–819)** | 702.6 MB/s (454–975) | -0.2% | **923.6 MB/s (872–937)** | 819.1 MB/s (762–940) | +12.8% | 1.83 (1.66c) / 1.83 (1.66c) | 1.69 (1.40c) / 2.00 (1.66c) | 1.27 / 1.49 ms |
| `ss-chacha20` | **677.6 MB/s (596–758)** | 711.8 MB/s (527–769) | -4.8% | **792.0 MB/s (749–850)** | 814.2 MB/s (772–828) | -2.7% | 2.10 (1.68c) / 1.81 (1.45c) | 1.81 (1.45c) / 2.15 (1.73c) | 1.30 / 1.60 ms |
| `ss-2022` | **828.7 MB/s (543–1072)** | 626.9 MB/s (510–817) | +32.2% | **1452.9 MB/s (1385–1504)** | 1526.8 MB/s (1029–1714) | -4.8% | 0.71 (1.02c) / 1.29 (1.87c) | 0.85 (1.16c) / 0.93 (1.26c) | 1.37 / 1.46 ms |
| `vless-plain` | **1604.4 MB/s (952–2014)** | 906.0 MB/s (415–1806) | +77.1% | **2521.2 MB/s (2309–3013)** | 2600.6 MB/s (2232–3036) | -3.1% | 0.27 (0.70c) / 0.44 (1.14c) | 0.39 (0.99c) / 0.59 (1.49c) | 1.33 / 1.44 ms |
| `vless-tls-vision` | **576.4 MB/s (504–694)** | 799.1 MB/s (447–822) | -27.9% | **972.7 MB/s (952–1004)** | 914.8 MB/s (841–931) | +6.3% | 1.44 (1.41c) / 1.66 (1.62c) | 1.44 (1.28c) / 1.85 (1.65c) | 3.67 / 2.23 ms |
| `trojan-tls` | **603.4 MB/s (391–860)** | 547.8 MB/s (506–745) | +10.2% | **1061.0 MB/s (978–1086)** | 769.0 MB/s (659–818) | +38.0% | 1.25 (1.30c) / 1.78 (1.87c) | 1.59 (1.16c) / 1.69 (1.24c) | 3.72 / 2.58 ms |
| `hysteria2` | **107.1 MB/s (103–116)** | 99.7 MB/s (82–102) | +7.4% | **151.3 MB/s (151–155)** | 60.9 MB/s (60–66) | +148.4% ⚠️ | 6.23 (0.95c) / 10.64 (1.62c) | 17.55 (1.09c) / 12.91 (0.80c) | 1.27 / 1.60 ms |
| `snell-v6` | **1056.4 MB/s (841–1075)** | 841.6 MB/s (407–970) | +25.5% | **1479.5 MB/s (1348–1518)** | 1055.6 MB/s (966–1114) | +40.2% | 0.81 (1.17c) / 1.34 (1.95c) | 1.17 (1.23c) / 1.44 (1.51c) | 1.52 / 1.53 ms |
| `vmess` | **598.5 MB/s (286–808)** | N/A | N/A | **855.6 MB/s (805–877)** | N/A | N/A | 1.90 (1.60c) / 1.98 (1.66c) | N/A | 1.28 / N/A ms |
| `anytls` | **870.7 MB/s (788–890)** | N/A | N/A | **1045.2 MB/s (963–1057)** | N/A | N/A | 1.20 (1.23c) / 1.71 (1.75c) | N/A | 1.12 / N/A ms |
| `tuic` | **117.3 MB/s (111–121)** | N/A | N/A | **156.8 MB/s (152–159)** | N/A | N/A | 6.13 (0.96c) / 10.96 (1.71c) | N/A | 1.23 / N/A ms |
| `http` | **1871.5 MB/s (1584–3115)** | N/A | N/A | **3443.4 MB/s (3007–3617)** | N/A | N/A | 0.24 (0.82c) / 0.59 (1.97c) | N/A | 1.24 / N/A ms |
| `socks` | **1575.8 MB/s (928–3323)** | N/A | N/A | **3231.2 MB/s (2882–3565)** | N/A | N/A | 0.27 (0.85c) / 0.41 (1.31c) | N/A | 1.26 / N/A ms |
