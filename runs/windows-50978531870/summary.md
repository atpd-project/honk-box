## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.22 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **630.2 MB/s (505–674)** | 349.3 MB/s (278–481) | +80.4% | **735.2 MB/s (512–761)** | 712.4 MB/s (612–736) | +3.2% | 1.66 (1.09c) / 2.27 (1.49c) | 2.49 (1.72c) / 1.47 (1.01c) | 1.95 / 13.65 ms |
| `ss-chacha20` | **476.0 MB/s (396–573)** | 232.3 MB/s (203–328) | +104.9% | **554.9 MB/s (527–583)** | 560.5 MB/s (531–575) | -1.0% | 2.49 (1.38c) / 2.71 (1.50c) | 2.71 (1.51c) / 2.49 (1.39c) | 1.94 / 15.52 ms |
| `ss-2022` | **766.4 MB/s (577–798)** | 404.5 MB/s (224–529) | +89.5% | **1102.8 MB/s (1005–1222)** | 1171.1 MB/s (1062–1278) | -5.8% | 0.61 (0.68c) / 1.49 (1.66c) | 1.15 (1.32c) / 1.10 (1.26c) | 1.96 / 12.01 ms |
| `vless-plain` | **1172.2 MB/s (715–1483)** | 588.0 MB/s (462–1418) | +99.3% | **1848.6 MB/s (1450–1966)** | 1959.8 MB/s (1645–1987) | -5.7% | 0.68 (1.17c) / 0.49 (0.83c) | 0.68 (1.27c) / 0.68 (1.27c) | 11.68 / 14.80 ms |
| `vless-tls-vision` | **406.1 MB/s (347–449)** | 416.1 MB/s (396–486) | -2.4% | **769.5 MB/s (569–789)** | 656.5 MB/s (574–758) | +17.2% | 1.59 (1.08c) / 1.98 (1.35c) | 2.17 (1.42c) / 1.61 (1.05c) | 6.06 / 12.90 ms |
| `trojan-tls` | **504.0 MB/s (412–644)** | 437.2 MB/s (400–541) | +15.3% | **654.9 MB/s (567–681)** | 710.6 MB/s (564–778) | -7.8% | 1.42 (0.89c) / 2.08 (1.31c) | 2.25 (1.54c) / 1.54 (1.05c) | 5.51 / 15.31 ms |
| `hysteria2` | **102.2 MB/s (95–112)** | 117.8 MB/s (117–140) | -13.2% | **116.6 MB/s (100–127)** | 129.1 MB/s (127–130) | -9.7% | 7.93 (0.91c) / 11.67 (1.34c) | 9.79 (1.26c) / 7.91 (1.02c) | 1.96 / 2.34 ms |
| `snell-v6` | **678.6 MB/s (435–732)** | 324.9 MB/s (280–396) | +108.9% | **869.5 MB/s (753–940)** | 433.8 MB/s (409–441) | +100.4% | 1.20 (1.00c) / 1.54 (1.28c) | 3.20 (1.37c) / 1.81 (0.77c) | 2.28 / 2.80 ms |
| `vmess` | **517.5 MB/s (468–659)** | 369.2 MB/s (202–457) | +40.2% | **568.4 MB/s (507–746)** | 462.7 MB/s (414–534) | +22.8% | 2.08 (1.24c) / 2.25 (1.34c) | 2.37 (1.10c) / 1.85 (0.86c) | 1.96 / 2.36 ms |
| `anytls` | **534.2 MB/s (482–629)** | 525.5 MB/s (425–630) | +1.7% | **687.5 MB/s (634–859)** | 805.8 MB/s (754–813) | -14.7% | 1.69 (1.22c) / 2.22 (1.61c) | 1.29 (1.03c) / 1.49 (1.18c) | 1.78 / 1.86 ms |
| `tuic` | **126.3 MB/s (116–129)** | 134.9 MB/s (133–137) | -6.4% | **131.3 MB/s (130–139)** | 130.4 MB/s (129–133) | +0.7% | 6.84 (0.91c) / 11.91 (1.59c) | 10.03 (1.31c) / 8.62 (1.13c) | 11.79 / 13.14 ms |
| `http` | **1131.5 MB/s (795–1414)** | 719.6 MB/s (589–1139) | +57.2% | **2126.5 MB/s (1965–2149)** | 1391.0 MB/s (1048–1628) | +52.9% | 0.41 (0.86c) / 0.66 (1.37c) | 0.54 (0.73c) / 0.71 (0.96c) | 2.07 / 13.62 ms |
| `socks` | **1181.1 MB/s (886–1770)** | 646.4 MB/s (500–1108) | +82.7% | **2043.1 MB/s (1709–2108)** | 1514.0 MB/s (1124–1658) | +34.9% | 0.46 (0.92c) / 0.73 (1.45c) | 0.51 (0.73c) / 0.83 (1.19c) | 1.84 / 2.04 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.72 / 12.46 ms | 1.95 / 13.65 ms | 12.27 / 16.04 ms |
| `ss-chacha20` | 0.72 / 14.35 ms | 1.94 / 15.52 ms | 12.20 / 16.39 ms |
| `ss-2022` | 0.74 / 10.93 ms | 1.96 / 12.01 ms | 12.22 / 25.70 ms |
| `vless-plain` | 10.23 / 13.61 ms | 11.68 / 14.80 ms | 13.51 / 16.32 ms |
| `vless-tls-vision` | 4.78 / 11.64 ms | 6.06 / 12.90 ms | 16.27 / 25.49 ms |
| `trojan-tls` | 4.30 / 14.05 ms | 5.51 / 15.31 ms | 15.68 / 25.42 ms |
| `hysteria2` | 0.48 / 0.69 ms | 1.96 / 2.34 ms | 11.80 / 25.01 ms |
| `snell-v6` | 0.84 / 1.00 ms | 2.28 / 2.80 ms | 12.82 / 26.47 ms |
| `vmess` | 0.71 / 0.89 ms | 1.96 / 2.36 ms | 12.32 / 15.96 ms |
| `anytls` | 0.50 / 0.57 ms | 1.78 / 1.86 ms | 12.24 / 16.39 ms |
| `tuic` | 10.44 / 11.64 ms | 11.79 / 13.14 ms | 12.28 / 26.97 ms |
| `http` | 0.97 / 12.63 ms | 2.07 / 13.62 ms | 12.50 / 16.27 ms |
| `socks` | 1.19 / 1.41 ms | 1.84 / 2.04 ms | 12.30 / 19.56 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **630.2 MB/s (505–674)** | 545.6 MB/s (344–622) | +15.5% | **735.2 MB/s (512–761)** | 611.0 MB/s (511–638) | +20.3% | 1.66 (1.09c) / 2.27 (1.49c) | 1.83 (1.06c) / 1.93 (1.11c) | 1.95 / 2.10 ms |
| `ss-chacha20` | **476.0 MB/s (396–573)** | 432.9 MB/s (362–464) | +9.9% | **554.9 MB/s (527–583)** | 448.0 MB/s (403–488) | +23.9% | 2.49 (1.38c) / 2.71 (1.50c) | 2.39 (1.07c) / 2.73 (1.23c) | 1.94 / 2.06 ms |
| `ss-2022` | **766.4 MB/s (577–798)** | 545.2 MB/s (498–920) | +40.6% | **1102.8 MB/s (1005–1222)** | 986.1 MB/s (796–1017) | +11.8% | 0.61 (0.68c) / 1.49 (1.66c) | 0.83 (0.79c) / 1.22 (1.16c) | 1.96 / 2.14 ms |
| `vless-plain` | **1172.2 MB/s (715–1483)** | 1146.2 MB/s (481–1195) | +2.3% | **1848.6 MB/s (1450–1966)** | 1443.4 MB/s (1421–1510) | +28.1% | 0.68 (1.17c) / 0.49 (0.83c) | 0.41 (0.61c) / 0.85 (1.25c) | 11.68 / 2.00 ms |
| `vless-tls-vision` | **406.1 MB/s (347–449)** | 513.7 MB/s (369–603) | -20.9% | **769.5 MB/s (569–789)** | 559.3 MB/s (491–598) | +37.6% | 1.59 (1.08c) / 1.98 (1.35c) | 1.85 (1.02c) / 1.95 (1.08c) | 6.06 / 3.40 ms |
| `trojan-tls` | **504.0 MB/s (412–644)** | 424.2 MB/s (287–458) | +18.8% | **654.9 MB/s (567–681)** | 525.6 MB/s (476–589) | +24.6% | 1.42 (0.89c) / 2.08 (1.31c) | 1.66 (0.87c) / 1.90 (1.00c) | 5.51 / 3.23 ms |
| `hysteria2` | **102.2 MB/s (95–112)** | 87.4 MB/s (76–108) | +17.0% | **116.6 MB/s (100–127)** | 54.0 MB/s (47–59) | +116.2% | 7.93 (0.91c) / 11.67 (1.34c) | 18.21 (0.98c) / 17.24 (0.93c) | 1.96 / 2.00 ms |
| `snell-v6` | **678.6 MB/s (435–732)** | 503.6 MB/s (467–629) | +34.8% | **869.5 MB/s (753–940)** | 772.2 MB/s (728–872) | +12.6% | 1.20 (1.00c) / 1.54 (1.28c) | 1.27 (1.01c) / 1.49 (1.18c) | 2.28 / 2.33 ms |
| `vmess` | **517.5 MB/s (468–659)** | N/A | N/A | **568.4 MB/s (507–746)** | N/A | N/A | 2.08 (1.24c) / 2.25 (1.34c) | N/A | 1.96 / N/A ms |
| `anytls` | **534.2 MB/s (482–629)** | N/A | N/A | **687.5 MB/s (634–859)** | N/A | N/A | 1.69 (1.22c) / 2.22 (1.61c) | N/A | 1.78 / N/A ms |
| `tuic` | **126.3 MB/s (116–129)** | N/A | N/A | **131.3 MB/s (130–139)** | N/A | N/A | 6.84 (0.91c) / 11.91 (1.59c) | N/A | 11.79 / N/A ms |
| `http` | **1131.5 MB/s (795–1414)** | N/A | N/A | **2126.5 MB/s (1965–2149)** | N/A | N/A | 0.41 (0.86c) / 0.66 (1.37c) | N/A | 2.07 / N/A ms |
| `socks` | **1181.1 MB/s (886–1770)** | N/A | N/A | **2043.1 MB/s (1709–2108)** | N/A | N/A | 0.46 (0.92c) / 0.73 (1.45c) | N/A | 1.84 / N/A ms |
