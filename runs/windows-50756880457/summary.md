## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `slow`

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
| `ss-aes256` | **847.3 MB/s (506–895)** | 404.2 MB/s (268–483) | +109.6% | **895.7 MB/s (786–918)** | 722.1 MB/s (633–763) | +24.1% | 1.44 (1.26c) / 1.88 (1.64c) | 2.29 (1.63c) / 1.37 (0.97c) | 2.00 / 13.55 ms |
| `ss-chacha20` | **578.1 MB/s (542–693)** | 366.7 MB/s (199–396) | +57.7% | **725.5 MB/s (701–766)** | 524.4 MB/s (475–604) | +38.3% | 2.32 (1.68c) / 2.08 (1.50c) | 2.56 (1.36c) / 2.08 (1.10c) | 6.78 / 12.00 ms |
| `ss-2022` | **768.8 MB/s (600–1113)** | 414.9 MB/s (389–525) | +85.3% | **1385.7 MB/s (1266–1410)** | 729.1 MB/s (437–861) | +90.0% ⚠️ | 0.90 (1.23c) / 1.20 (1.62c) | 0.88 (0.58c) / 0.95 (0.63c) | 1.75 / 12.96 ms |
| `vless-plain` | **1101.8 MB/s (873–1370)** | 523.0 MB/s (412–665) | +110.6% | **1862.0 MB/s (1698–2112)** | 1362.5 MB/s (1136–1479) | +36.7% | 0.54 (1.02c) / 0.76 (1.44c) | 0.46 (0.60c) / 0.73 (0.96c) | 11.43 / 13.88 ms |
| `vless-tls-vision` | **685.0 MB/s (618–731)** | 418.1 MB/s (365–434) | +63.9% | **923.5 MB/s (886–951)** | 614.7 MB/s (582–634) | +50.2% ⚠️ | 1.54 (1.41c) / 1.90 (1.75c) | 2.05 (1.25c) / 1.51 (0.93c) | 9.27 / 3.66 ms |
| `trojan-tls` | **686.1 MB/s (559–909)** | 451.9 MB/s (402–550) | +51.8% | **972.4 MB/s (887–1021)** | 583.7 MB/s (571–623) | +66.6% ⚠️ | 1.17 (1.13c) / 2.03 (1.96c) | 2.10 (1.24c) / 1.54 (0.91c) | 14.04 / 3.31 ms |
| `hysteria2` | **114.8 MB/s (107–120)** | 149.2 MB/s (141–160) | -23.0% | **133.8 MB/s (125–148)** | 154.3 MB/s (152–159) | -13.2% | 6.81 (0.92c) / 10.47 (1.42c) | 8.32 (1.29c) / 7.08 (1.10c) | 6.65 / 1.97 ms |
| `snell-v6` | **747.3 MB/s (723–1008)** | 324.4 MB/s (274–467) | +130.4% | **1232.1 MB/s (1053–1265)** | 504.6 MB/s (475–531) | +144.2% ⚠️ | 0.93 (1.11c) / 1.61 (1.92c) | 3.03 (1.51c) / 1.32 (0.66c) | 6.86 / 8.10 ms |
| `vmess` | **559.6 MB/s (261–717)** | 513.6 MB/s (430–537) | +9.0% | **825.7 MB/s (794–847)** | 547.5 MB/s (528–582) | +50.8% ⚠️ | 1.73 (1.43c) / 2.00 (1.65c) | 2.10 (1.15c) / 1.61 (0.89c) | 1.70 / 12.63 ms |
| `anytls` | **607.9 MB/s (394–683)** | 593.4 MB/s (503–777) | +2.4% | **913.1 MB/s (845–948)** | 811.0 MB/s (750–892) | +12.6% ⚠️ | 1.42 (1.28c) / 1.90 (1.71c) | 1.22 (1.00c) / 1.49 (1.22c) | 1.56 / 1.75 ms |
| `tuic` | **112.8 MB/s (110–124)** | 153.7 MB/s (143–164) | -26.6% | **144.1 MB/s (133–148)** | 153.4 MB/s (151–157) | -6.0% | 6.47 (0.92c) / 10.52 (1.49c) | 7.96 (1.22c) / 6.59 (1.01c) | 11.54 / 2.21 ms |
| `http` | **813.5 MB/s (692–1081)** | 461.5 MB/s (307–914) | +76.3% | **1560.0 MB/s (1477–1743)** | 1317.6 MB/s (1012–1405) | +18.4% | 0.46 (0.74c) / 0.68 (1.09c) | 0.71 (0.88c) / 0.49 (0.61c) | 1.81 / 7.69 ms |
| `socks` | **1271.0 MB/s (829–1662)** | 607.6 MB/s (406–1340) | +109.2% | **1814.4 MB/s (1434–1931)** | 1511.9 MB/s (1297–1596) | +20.0% | 0.49 (0.86c) / 0.68 (1.20c) | 0.59 (0.85c) / 0.64 (0.93c) | 6.73 / 1.88 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.81 / 12.31 ms | 2.00 / 13.55 ms | 12.41 / 16.68 ms |
| `ss-chacha20` | 5.68 / 10.83 ms | 6.78 / 12.00 ms | 12.35 / 26.75 ms |
| `ss-2022` | 0.66 / 11.81 ms | 1.75 / 12.96 ms | 12.14 / 27.85 ms |
| `vless-plain` | 10.33 / 12.72 ms | 11.43 / 13.88 ms | 12.18 / 16.54 ms |
| `vless-tls-vision` | 8.12 / 2.29 ms | 9.27 / 3.66 ms | 14.84 / 27.72 ms |
| `trojan-tls` | 13.09 / 2.08 ms | 14.04 / 3.31 ms | 14.36 / 29.40 ms |
| `hysteria2` | 5.28 / 0.57 ms | 6.65 / 1.97 ms | 12.14 / 25.98 ms |
| `snell-v6` | 5.62 / 6.33 ms | 6.86 / 8.10 ms | 12.31 / 27.14 ms |
| `vmess` | 0.64 / 11.39 ms | 1.70 / 12.63 ms | 12.13 / 16.19 ms |
| `anytls` | 0.44 / 0.52 ms | 1.56 / 1.75 ms | 12.04 / 21.72 ms |
| `tuic` | 10.23 / 0.57 ms | 11.54 / 2.21 ms | 12.51 / 26.26 ms |
| `http` | 0.85 / 6.26 ms | 1.81 / 7.69 ms | 12.17 / 26.41 ms |
| `socks` | 6.15 / 1.27 ms | 6.73 / 1.88 ms | 12.36 / 23.13 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **847.3 MB/s (506–895)** | 500.1 MB/s (426–670) | +69.4% | **895.7 MB/s (786–918)** | 591.3 MB/s (561–627) | +51.5% ⚠️ | 1.44 (1.26c) / 1.88 (1.64c) | 1.42 (0.84c) / 2.17 (1.28c) | 2.00 / 12.74 ms |
| `ss-chacha20` | **578.1 MB/s (542–693)** | 419.4 MB/s (335–427) | +37.9% | **725.5 MB/s (701–766)** | 529.8 MB/s (489–553) | +36.9% ⚠️ | 2.32 (1.68c) / 2.08 (1.50c) | 2.20 (1.15c) / 2.25 (1.18c) | 6.78 / 2.57 ms |
| `ss-2022` | **768.8 MB/s (600–1113)** | 760.7 MB/s (416–800) | +1.1% | **1385.7 MB/s (1266–1410)** | 1031.7 MB/s (919–1100) | +34.3% ⚠️ | 0.90 (1.23c) / 1.20 (1.62c) | 0.90 (0.91c) / 1.00 (1.01c) | 1.75 / 13.96 ms |
| `vless-plain` | **1101.8 MB/s (873–1370)** | 770.5 MB/s (688–1133) | +43.0% | **1862.0 MB/s (1698–2112)** | 1564.6 MB/s (1379–1590) | +19.0% | 0.54 (1.02c) / 0.76 (1.44c) | 0.34 (0.52c) / 0.73 (1.11c) | 11.43 / 12.20 ms |
| `vless-tls-vision` | **685.0 MB/s (618–731)** | 605.3 MB/s (455–752) | +13.2% | **923.5 MB/s (886–951)** | 653.0 MB/s (583–724) | +41.4% ⚠️ | 1.54 (1.41c) / 1.90 (1.75c) | 1.49 (0.98c) / 1.61 (1.06c) | 9.27 / 2.88 ms |
| `trojan-tls` | **686.1 MB/s (559–909)** | 657.5 MB/s (515–778) | +4.3% | **972.4 MB/s (887–1021)** | 966.2 MB/s (790–984) | +0.6% | 1.17 (1.13c) / 2.03 (1.96c) | 1.32 (1.23c) / 1.78 (1.66c) | 14.04 / 2.61 ms |
| `hysteria2` | **114.8 MB/s (107–120)** | 88.6 MB/s (82–99) | +29.6% | **133.8 MB/s (125–148)** | 75.3 MB/s (73–79) | +77.7% | 6.81 (0.92c) / 10.47 (1.42c) | 15.99 (1.21c) / 15.43 (1.17c) | 6.65 / 1.85 ms |
| `snell-v6` | **747.3 MB/s (723–1008)** | 514.5 MB/s (381–1006) | +45.3% | **1232.1 MB/s (1053–1265)** | 1138.5 MB/s (1043–1199) | +8.2% | 0.93 (1.11c) / 1.61 (1.92c) | 1.17 (1.31c) / 1.37 (1.53c) | 6.86 / 7.06 ms |
| `vmess` | **559.6 MB/s (261–717)** | N/A | N/A | **825.7 MB/s (794–847)** | N/A | N/A | 1.73 (1.43c) / 2.00 (1.65c) | N/A | 1.70 / N/A ms |
| `anytls` | **607.9 MB/s (394–683)** | N/A | N/A | **913.1 MB/s (845–948)** | N/A | N/A | 1.42 (1.28c) / 1.90 (1.71c) | N/A | 1.56 / N/A ms |
| `tuic` | **112.8 MB/s (110–124)** | N/A | N/A | **144.1 MB/s (133–148)** | N/A | N/A | 6.47 (0.92c) / 10.52 (1.49c) | N/A | 11.54 / N/A ms |
| `http` | **813.5 MB/s (692–1081)** | N/A | N/A | **1560.0 MB/s (1477–1743)** | N/A | N/A | 0.46 (0.74c) / 0.68 (1.09c) | N/A | 1.81 / N/A ms |
| `socks` | **1271.0 MB/s (829–1662)** | N/A | N/A | **1814.4 MB/s (1434–1931)** | N/A | N/A | 0.49 (0.86c) / 0.68 (1.20c) | N/A | 6.73 / N/A ms |
