## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **517.2 MB/s (303–693)** | 286.2 MB/s (244–320) | +80.7% | **670.4 MB/s (640–731)** | 628.9 MB/s (574–656) | +6.6% | 2.29 (1.57c) / 2.34 (1.60c) | 3.10 (1.93c) / 1.85 (1.16c) | 1.67 / 7.39 ms |
| `ss-chacha20` | **541.1 MB/s (414–623)** | 307.1 MB/s (234–350) | +76.2% | **572.4 MB/s (544–590)** | 532.4 MB/s (504–552) | +7.5% | 2.42 (1.37c) / 2.78 (1.58c) | 3.52 (1.86c) / 2.32 (1.22c) | 2.03 / 2.02 ms |
| `ss-2022` | **761.0 MB/s (657–816)** | 459.2 MB/s (321–685) | +65.7% | **1072.8 MB/s (1034–1121)** | 1068.5 MB/s (909–1238) | +0.4% | 1.00 (1.08c) / 1.54 (1.66c) | 1.20 (1.29c) / 1.27 (1.36c) | 2.54 / 1.83 ms |
| `vless-plain` | **1427.0 MB/s (1043–1765)** | 995.8 MB/s (514–1588) | +43.3% | **2062.6 MB/s (1935–2081)** | 1639.0 MB/s (1612–1973) | +25.8% | 0.46 (0.94c) / 0.95 (1.93c) | 0.64 (1.09c) / 0.78 (1.34c) | 1.64 / 7.54 ms |
| `vless-tls-vision` | **575.9 MB/s (473–657)** | 448.8 MB/s (317–483) | +28.3% | **759.5 MB/s (742–815)** | 702.2 MB/s (661–718) | +8.2% | 1.61 (1.24c) / 1.98 (1.52c) | 2.37 (1.65c) / 2.00 (1.40c) | 4.81 / 3.09 ms |
| `trojan-tls` | **641.4 MB/s (498–704)** | 401.1 MB/s (395–465) | +59.9% | **848.5 MB/s (774–853)** | 672.9 MB/s (627–689) | +26.1% | 1.51 (1.26c) / 2.10 (1.75c) | 2.95 (1.96c) / 1.69 (1.12c) | 4.66 / 15.56 ms |
| `hysteria2` | **67.0 MB/s (48–94)** | 89.9 MB/s (83–93) | -25.5% | **114.8 MB/s (94–118)** | 111.5 MB/s (111–112) | +2.9% | 8.62 (0.94c) / 14.16 (1.55c) | 16.87 (1.88c) / 11.91 (1.33c) | 1.69 / 1.88 ms |
| `snell-v6` | **593.0 MB/s (524–644)** | 295.6 MB/s (264–411) | +100.6% | **1074.2 MB/s (956–1083)** | 562.8 MB/s (532–571) | +90.9% | 1.20 (1.26c) / 1.69 (1.77c) | 3.88 (2.15c) / 1.81 (1.00c) | 1.87 / 2.32 ms |
| `vmess` | **588.8 MB/s (272–670)** | 304.6 MB/s (255–478) | +93.3% | **688.4 MB/s (631–697)** | 607.6 MB/s (554–620) | +13.3% | 2.25 (1.51c) / 2.52 (1.69c) | 3.25 (1.94c) / 1.64 (0.98c) | 1.77 / 2.08 ms |
| `anytls` | **538.5 MB/s (375–741)** | 412.7 MB/s (360–554) | +30.5% | **750.4 MB/s (708–790)** | 946.1 MB/s (871–959) | -20.7% | 1.66 (1.25c) / 2.47 (1.85c) | 1.49 (1.38c) / 1.71 (1.59c) | 1.42 / 1.56 ms |
| `tuic` | **103.1 MB/s (101–107)** | 89.0 MB/s (85–101) | +15.9% | **116.4 MB/s (115–121)** | 107.6 MB/s (107–109) | +8.1% | 8.15 (0.96c) / 14.87 (1.75c) | 18.77 (2.02c) / 11.67 (1.26c) | 1.57 / 1.80 ms |
| `http` | **1686.6 MB/s (1112–1717)** | 708.9 MB/s (671–1113) | +137.9% | **1952.3 MB/s (1897–2016)** | 1783.0 MB/s (1482–1870) | +9.5% | 0.54 (1.05c) / 0.78 (1.52c) | 0.54 (0.91c) / 0.71 (1.21c) | 1.60 / 12.38 ms |
| `socks` | **1597.9 MB/s (1179–1768)** | 638.3 MB/s (516–1068) | +150.3% | **1981.8 MB/s (1561–2026)** | 1917.3 MB/s (1664–1925) | +3.4% | 0.54 (1.01c) / 0.71 (1.33c) | 0.78 (1.45c) / 0.68 (1.27c) | 1.79 / 12.94 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.63 / 6.04 ms | 1.67 / 7.39 ms | 12.10 / 23.91 ms |
| `ss-chacha20` | 0.70 / 0.79 ms | 2.03 / 2.02 ms | 12.34 / 17.35 ms |
| `ss-2022` | 0.75 / 0.81 ms | 2.54 / 1.83 ms | 12.35 / 22.43 ms |
| `vless-plain` | 0.65 / 6.37 ms | 1.64 / 7.54 ms | 12.20 / 19.72 ms |
| `vless-tls-vision` | 3.79 / 1.95 ms | 4.81 / 3.09 ms | 15.14 / 25.05 ms |
| `trojan-tls` | 3.70 / 14.28 ms | 4.66 / 15.56 ms | 15.69 / 28.13 ms |
| `hysteria2` | 0.41 / 0.51 ms | 1.69 / 1.88 ms | 12.06 / 21.54 ms |
| `snell-v6` | 0.68 / 0.87 ms | 1.87 / 2.32 ms | 12.08 / 27.29 ms |
| `vmess` | 0.68 / 0.75 ms | 1.77 / 2.08 ms | 12.10 / 24.46 ms |
| `anytls` | 0.40 / 0.46 ms | 1.42 / 1.56 ms | 10.95 / 20.73 ms |
| `tuic` | 0.42 / 0.48 ms | 1.57 / 1.80 ms | 11.68 / 15.93 ms |
| `http` | 0.74 / 11.49 ms | 1.60 / 12.38 ms | 1.72 / 26.44 ms |
| `socks` | 1.25 / 12.35 ms | 1.79 / 12.94 ms | 12.83 / 16.10 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **517.2 MB/s (303–693)** | 479.3 MB/s (335–650) | +7.9% | **670.4 MB/s (640–731)** | 732.2 MB/s (665–737) | -8.4% | 2.29 (1.57c) / 2.34 (1.60c) | 2.22 (1.59c) / 2.27 (1.63c) | 1.67 / 1.70 ms |
| `ss-chacha20` | **541.1 MB/s (414–623)** | 505.9 MB/s (433–620) | +7.0% | **572.4 MB/s (544–590)** | 597.7 MB/s (569–623) | -4.2% | 2.42 (1.37c) / 2.78 (1.58c) | 2.71 (1.62c) / 2.61 (1.56c) | 2.03 / 1.94 ms |
| `ss-2022` | **761.0 MB/s (657–816)** | 500.1 MB/s (272–749) | +52.2% | **1072.8 MB/s (1034–1121)** | 797.7 MB/s (583–869) | +34.5% ⚠️ | 1.00 (1.08c) / 1.54 (1.66c) | 0.90 (0.67c) / 1.66 (1.22c) | 2.54 / 2.15 ms |
| `vless-plain` | **1427.0 MB/s (1043–1765)** | 777.3 MB/s (647–1333) | +83.6% | **2062.6 MB/s (1935–2081)** | 1762.0 MB/s (1581–1782) | +17.1% | 0.46 (0.94c) / 0.95 (1.93c) | 0.59 (1.00c) / 0.73 (1.25c) | 1.64 / 1.59 ms |
| `vless-tls-vision` | **575.9 MB/s (473–657)** | 504.8 MB/s (467–689) | +14.1% | **759.5 MB/s (742–815)** | 778.0 MB/s (692–787) | -2.4% | 1.61 (1.24c) / 1.98 (1.52c) | 1.98 (1.50c) / 2.29 (1.74c) | 4.81 / 2.81 ms |
| `trojan-tls` | **641.4 MB/s (498–704)** | 694.0 MB/s (485–718) | -7.6% | **848.5 MB/s (774–853)** | 781.4 MB/s (725–809) | +8.6% | 1.51 (1.26c) / 2.10 (1.75c) | 1.71 (1.31c) / 2.22 (1.71c) | 4.66 / 2.80 ms |
| `hysteria2` | **67.0 MB/s (48–94)** | 91.6 MB/s (73–101) | -26.8% | **114.8 MB/s (94–118)** | 61.2 MB/s (60–63) | +87.5% | 8.62 (0.94c) / 14.16 (1.55c) | 22.36 (1.37c) / 21.51 (1.32c) | 1.69 / 1.85 ms |
| `snell-v6` | **593.0 MB/s (524–644)** | 567.6 MB/s (498–734) | +4.5% | **1074.2 MB/s (956–1083)** | 966.6 MB/s (885–999) | +11.1% | 1.20 (1.26c) / 1.69 (1.77c) | 1.34 (1.28c) / 1.88 (1.79c) | 1.87 / 2.06 ms |
| `vmess` | **588.8 MB/s (272–670)** | N/A | N/A | **688.4 MB/s (631–697)** | N/A | N/A | 2.25 (1.51c) / 2.52 (1.69c) | N/A | 1.77 / N/A ms |
| `anytls` | **538.5 MB/s (375–741)** | N/A | N/A | **750.4 MB/s (708–790)** | N/A | N/A | 1.66 (1.25c) / 2.47 (1.85c) | N/A | 1.42 / N/A ms |
| `tuic` | **103.1 MB/s (101–107)** | N/A | N/A | **116.4 MB/s (115–121)** | N/A | N/A | 8.15 (0.96c) / 14.87 (1.75c) | N/A | 1.57 / N/A ms |
| `http` | **1686.6 MB/s (1112–1717)** | N/A | N/A | **1952.3 MB/s (1897–2016)** | N/A | N/A | 0.54 (1.05c) / 0.78 (1.52c) | N/A | 1.60 / N/A ms |
| `socks` | **1597.9 MB/s (1179–1768)** | N/A | N/A | **1981.8 MB/s (1561–2026)** | N/A | N/A | 0.54 (1.01c) / 0.71 (1.33c) | N/A | 1.79 / N/A ms |
