## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.95 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **643.7 MB/s (206–849)** | 304.3 MB/s (268–379) | +111.6% | **619.4 MB/s (537–666)** | 542.4 MB/s (510–557) | +14.2% | 1.85 (1.13c) / 1.98 (1.21c) | 2.42 (1.29c) / 1.59 (0.85c) | 1.68 / 1.67 ms |
| `ss-chacha20` | **632.0 MB/s (590–716)** | 301.9 MB/s (265–356) | +109.3% | **782.4 MB/s (659–853)** | 489.2 MB/s (457–509) | +59.9% ⚠️ | 2.15 (1.66c) / 1.98 (1.53c) | 2.52 (1.22c) / 1.78 (0.86c) | 1.32 / 1.61 ms |
| `ss-2022` | **1150.7 MB/s (826–1441)** | 405.7 MB/s (387–607) | +183.7% | **1628.6 MB/s (1485–1705)** | 986.7 MB/s (873–1135) | +65.0% ⚠️ | 0.90 (1.46c) / 0.95 (1.54c) | 1.27 (1.28c) / 0.85 (0.86c) | 1.33 / 7.24 ms |
| `vless-plain` | **1491.9 MB/s (1076–2505)** | 817.4 MB/s (415–2113) | +82.5% | **2200.4 MB/s (1829–2890)** | 1731.5 MB/s (1537–3087) | +27.1% | 0.32 (0.71c) / 0.56 (1.25c) | 0.41 (0.83c) / 0.51 (1.03c) | 1.38 / 1.59 ms |
| `vless-tls-vision` | **706.4 MB/s (207–843)** | 498.2 MB/s (352–543) | +41.8% | **901.6 MB/s (768–978)** | 680.4 MB/s (643–898) | +32.5% | 1.29 (1.15c) / 1.78 (1.58c) | 1.78 (1.26c) / 1.37 (0.97c) | 9.90 / 2.64 ms |
| `trojan-tls` | **544.4 MB/s (378–556)** | 544.9 MB/s (480–568) | -0.1% | **911.4 MB/s (767–953)** | 696.2 MB/s (609–833) | +30.9% | 1.22 (1.07c) / 1.64 (1.43c) | 1.98 (1.39c) / 1.42 (0.99c) | 5.33 / 2.82 ms |
| `hysteria2` | **108.7 MB/s (105–152)** | 100.7 MB/s (71–129) | +7.9% | **136.1 MB/s (128–143)** | 133.9 MB/s (133–136) | +1.7% | 6.84 (0.93c) / 11.77 (1.60c) | 10.60 (1.42c) / 8.32 (1.12c) | 1.61 / 1.66 ms |
| `snell-v6` | **800.9 MB/s (506–1051)** | 327.5 MB/s (256–359) | +144.5% | **1034.2 MB/s (978–1110)** | 493.6 MB/s (473–537) | +109.5% | 0.83 (0.86c) / 1.47 (1.52c) | 2.86 (1.43c) / 1.51 (0.76c) | 1.74 / 2.17 ms |
| `vmess` | **558.8 MB/s (375–600)** | 359.1 MB/s (306–385) | +55.6% | **525.9 MB/s (496–565)** | 555.2 MB/s (545–575) | -5.3% | 1.95 (1.03c) / 1.90 (1.01c) | 2.05 (1.14c) / 1.78 (0.99c) | 6.81 / 1.63 ms |
| `anytls` | **534.0 MB/s (499–597)** | 659.3 MB/s (483–746) | -19.0% | **673.1 MB/s (583–730)** | 886.1 MB/s (794–920) | -24.0% | 1.76 (1.16c) / 1.83 (1.21c) | 1.15 (1.00c) / 1.44 (1.26c) | 1.57 / 1.36 ms |
| `tuic` | **126.8 MB/s (104–130)** | 131.9 MB/s (73–141) | -3.8% | **122.8 MB/s (121–130)** | 132.9 MB/s (129–135) | -7.7% ⚠️ | 7.42 (0.93c) / 10.67 (1.33c) | 14.28 (1.89c) / 9.52 (1.26c) | 1.59 / 1.68 ms |
| `http` | **1185.6 MB/s (839–2159)** | 1281.8 MB/s (690–1399) | -7.5% | **2351.5 MB/s (2181–2492)** | 2791.5 MB/s (1381–2992) | -15.8% | 0.32 (0.74c) / 0.56 (1.31c) | 0.49 (1.11c) / 0.41 (0.95c) | 12.28 / 1.41 ms |
| `socks` | **1116.0 MB/s (889–1882)** | 1790.9 MB/s (550–2931) | -37.7% | **2167.6 MB/s (1956–2530)** | 3007.5 MB/s (2567–3115) | -27.9% ⚠️ | 0.34 (0.76c) / 0.49 (1.08c) | 0.49 (1.39c) / 0.44 (1.25c) | 1.55 / 1.40 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.61 / 0.67 ms | 1.68 / 1.67 ms | 12.55 / 19.66 ms |
| `ss-chacha20` | 0.50 / 0.64 ms | 1.32 / 1.61 ms | 12.23 / 2.18 ms |
| `ss-2022` | 0.50 / 6.20 ms | 1.33 / 7.24 ms | 1.50 / 16.05 ms |
| `vless-plain` | 0.54 / 0.68 ms | 1.38 / 1.59 ms | 12.60 / 14.49 ms |
| `vless-tls-vision` | 8.81 / 1.69 ms | 9.90 / 2.64 ms | 15.69 / 26.31 ms |
| `trojan-tls` | 4.34 / 1.80 ms | 5.33 / 2.82 ms | 16.06 / 26.20 ms |
| `hysteria2` | 0.44 / 0.45 ms | 1.61 / 1.66 ms | 12.14 / 15.96 ms |
| `snell-v6` | 0.61 / 0.75 ms | 1.74 / 2.17 ms | 12.78 / 22.91 ms |
| `vmess` | 5.62 / 0.65 ms | 6.81 / 1.63 ms | 12.82 / 20.65 ms |
| `anytls` | 0.46 / 0.44 ms | 1.57 / 1.36 ms | 12.20 / 14.96 ms |
| `tuic` | 0.45 / 0.48 ms | 1.59 / 1.68 ms | 12.30 / 26.79 ms |
| `http` | 11.10 / 0.70 ms | 12.28 / 1.41 ms | 12.61 / 15.95 ms |
| `socks` | 0.99 / 0.97 ms | 1.55 / 1.40 ms | 12.00 / 24.24 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **643.7 MB/s (206–849)** | 722.2 MB/s (443–854) | -10.9% | **619.4 MB/s (537–666)** | 930.7 MB/s (896–955) | -33.4% ⚠️ | 1.85 (1.13c) / 1.98 (1.21c) | 1.85 (1.72c) / 1.69 (1.56c) | 1.68 / 1.30 ms |
| `ss-chacha20` | **632.0 MB/s (590–716)** | 716.1 MB/s (510–745) | -11.8% | **782.4 MB/s (659–853)** | 814.4 MB/s (792–827) | -3.9% | 2.15 (1.66c) / 1.98 (1.53c) | 1.88 (1.52c) / 2.17 (1.76c) | 1.32 / 1.61 ms |
| `ss-2022` | **1150.7 MB/s (826–1441)** | 841.5 MB/s (738–1098) | +36.7% | **1628.6 MB/s (1485–1705)** | 1481.6 MB/s (1165–1576) | +9.9% | 0.90 (1.46c) / 0.95 (1.54c) | 0.93 (1.31c) / 1.02 (1.45c) | 1.33 / 1.60 ms |
| `vless-plain` | **1491.9 MB/s (1076–2505)** | 1069.9 MB/s (640–1220) | +39.4% | **2200.4 MB/s (1829–2890)** | 2598.9 MB/s (2111–2971) | -15.3% | 0.32 (0.71c) / 0.56 (1.25c) | 0.32 (0.82c) / 0.44 (1.14c) | 1.38 / 1.28 ms |
| `vless-tls-vision` | **706.4 MB/s (207–843)** | 659.0 MB/s (413–778) | +7.2% | **901.6 MB/s (768–978)** | 974.0 MB/s (934–984) | -7.4% | 1.29 (1.15c) / 1.78 (1.58c) | 1.51 (1.46c) / 1.66 (1.60c) | 9.90 / 2.21 ms |
| `trojan-tls` | **544.4 MB/s (378–556)** | 854.7 MB/s (780–882) | -36.3% | **911.4 MB/s (767–953)** | 986.6 MB/s (878–992) | -7.6% | 1.22 (1.07c) / 1.64 (1.43c) | 1.56 (1.50c) / 1.88 (1.81c) | 5.33 / 2.07 ms |
| `hysteria2` | **108.7 MB/s (105–152)** | 97.8 MB/s (82–101) | +11.1% | **136.1 MB/s (128–143)** | 75.4 MB/s (70–78) | +80.5% | 6.84 (0.93c) / 11.77 (1.60c) | 17.43 (1.30c) / 15.55 (1.16c) | 1.61 / 1.54 ms |
| `snell-v6` | **800.9 MB/s (506–1051)** | 739.3 MB/s (390–968) | +8.3% | **1034.2 MB/s (978–1110)** | 1280.5 MB/s (1150–1312) | -19.2% ⚠️ | 0.83 (0.86c) / 1.47 (1.52c) | 1.22 (1.54c) / 1.47 (1.84c) | 1.74 / 1.69 ms |
| `vmess` | **558.8 MB/s (375–600)** | N/A | N/A | **525.9 MB/s (496–565)** | N/A | N/A | 1.95 (1.03c) / 1.90 (1.01c) | N/A | 6.81 / N/A ms |
| `anytls` | **534.0 MB/s (499–597)** | N/A | N/A | **673.1 MB/s (583–730)** | N/A | N/A | 1.76 (1.16c) / 1.83 (1.21c) | N/A | 1.57 / N/A ms |
| `tuic` | **126.8 MB/s (104–130)** | N/A | N/A | **122.8 MB/s (121–130)** | N/A | N/A | 7.42 (0.93c) / 10.67 (1.33c) | N/A | 1.59 / N/A ms |
| `http` | **1185.6 MB/s (839–2159)** | N/A | N/A | **2351.5 MB/s (2181–2492)** | N/A | N/A | 0.32 (0.74c) / 0.56 (1.31c) | N/A | 12.28 / N/A ms |
| `socks` | **1116.0 MB/s (889–1882)** | N/A | N/A | **2167.6 MB/s (1956–2530)** | N/A | N/A | 0.34 (0.76c) / 0.49 (1.08c) | N/A | 1.55 / N/A ms |
