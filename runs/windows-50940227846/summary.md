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
| `ss-aes256` | **830.4 MB/s (745–877)** | 463.5 MB/s (390–481) | +79.2% | **874.6 MB/s (851–945)** | 785.0 MB/s (764–825) | +11.4% | 1.59 (1.42c) / 1.76 (1.57c) | 2.37 (1.87c) / 1.22 (0.97c) | 1.25 / 1.44 ms |
| `ss-chacha20` | **610.0 MB/s (528–782)** | 395.6 MB/s (339–519) | +54.2% | **816.9 MB/s (781–858)** | 743.9 MB/s (695–764) | +9.8% | 1.85 (1.52c) / 2.25 (1.83c) | 2.69 (1.98c) / 1.64 (1.20c) | 1.30 / 1.69 ms |
| `ss-2022` | **1409.2 MB/s (1126–1499)** | 503.9 MB/s (364–751) | +179.6% | **1669.1 MB/s (1454–1741)** | 1370.4 MB/s (1187–1647) | +21.8% | 0.78 (1.28c) / 1.07 (1.76c) | 0.95 (1.32c) / 0.88 (1.22c) | 1.24 / 1.53 ms |
| `vless-plain` | **3246.4 MB/s (1622–3359)** | 1173.7 MB/s (643–3263) | +176.6% | **3144.1 MB/s (2284–3379)** | 2422.6 MB/s (2013–3269) | +29.8% | 0.37 (1.03c) / 0.44 (1.23c) | 0.34 (0.87c) / 0.37 (0.93c) | 1.28 / 1.42 ms |
| `vless-tls-vision` | **614.5 MB/s (566–695)** | 344.3 MB/s (292–548) | +78.5% | **927.3 MB/s (887–976)** | 886.0 MB/s (817–953) | +4.7% | 1.34 (1.25c) / 1.56 (1.45c) | 1.93 (1.69c) / 1.39 (1.22c) | 4.61 / 2.38 ms |
| `trojan-tls` | **698.3 MB/s (664–855)** | 547.5 MB/s (464–559) | +27.5% | **1082.8 MB/s (1016–1090)** | 896.8 MB/s (811–940) | +20.7% | 1.12 (1.20c) / 1.81 (1.93c) | 1.73 (1.54c) / 1.49 (1.32c) | 3.78 / 2.25 ms |
| `hysteria2` | **113.1 MB/s (109–118)** | 76.5 MB/s (55–86) | +47.8% | **156.0 MB/s (153–159)** | 133.0 MB/s (131–135) | +17.3% | 5.93 (0.92c) / 10.64 (1.66c) | 13.31 (1.77c) / 10.13 (1.35c) | 1.24 / 1.37 ms |
| `snell-v6` | **669.6 MB/s (631–1094)** | 378.3 MB/s (287–445) | +77.0% | **1498.6 MB/s (1383–1575)** | 736.6 MB/s (680–746) | +103.4% | 0.90 (1.33c) / 1.37 (2.02c) | 2.88 (2.07c) / 1.39 (1.00c) | 1.44 / 1.72 ms |
| `vmess` | **595.0 MB/s (534–771)** | 242.4 MB/s (215–334) | +145.4% | **860.2 MB/s (794–891)** | 800.0 MB/s (675–808) | +7.5% | 1.76 (1.48c) / 2.05 (1.73c) | 2.56 (1.95c) / 1.66 (1.26c) | 1.39 / 1.59 ms |
| `anytls` | **577.0 MB/s (453–646)** | 728.2 MB/s (726–739) | -20.8% | **971.2 MB/s (698–1061)** | 1231.7 MB/s (1140–1301) | -21.1% | 1.29 (1.16c) / 1.78 (1.60c) | 1.10 (1.35c) / 1.37 (1.68c) | 1.12 / 1.27 ms |
| `tuic` | **113.4 MB/s (112–117)** | 71.5 MB/s (60–85) | +58.7% | **156.3 MB/s (154–159)** | 134.5 MB/s (132–136) | +16.2% | 6.13 (0.96c) / 10.74 (1.68c) | 14.23 (1.91c) / 9.77 (1.31c) | 1.20 / 1.36 ms |
| `http` | **2054.1 MB/s (1335–3253)** | 1013.5 MB/s (436–1420) | +102.7% | **3177.2 MB/s (2906–3438)** | 2909.3 MB/s (2003–3042) | +9.2% | 0.22 (0.69c) / 0.49 (1.54c) | 0.39 (1.02c) / 0.37 (0.96c) | 1.22 / 1.36 ms |
| `socks` | **1570.7 MB/s (1196–2188)** | 993.2 MB/s (503–2957) | +58.1% | **3404.5 MB/s (3256–3600)** | 3147.9 MB/s (2799–3290) | +8.2% | 0.32 (1.08c) / 0.41 (1.41c) | 0.32 (0.99c) / 0.51 (1.59c) | 1.25 / 1.33 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.48 / 0.59 ms | 1.25 / 1.44 ms | 1.33 / 16.34 ms |
| `ss-chacha20` | 0.51 / 0.64 ms | 1.30 / 1.69 ms | 1.56 / 25.59 ms |
| `ss-2022` | 0.49 / 0.68 ms | 1.24 / 1.53 ms | 1.59 / 21.75 ms |
| `vless-plain` | 0.51 / 0.60 ms | 1.28 / 1.42 ms | 11.50 / 23.41 ms |
| `vless-tls-vision` | 3.79 / 1.53 ms | 4.61 / 2.38 ms | 14.83 / 26.43 ms |
| `trojan-tls` | 3.09 / 1.48 ms | 3.78 / 2.25 ms | 4.62 / 2.36 ms |
| `hysteria2` | 0.31 / 0.37 ms | 1.24 / 1.37 ms | 1.35 / 15.68 ms |
| `snell-v6` | 0.52 / 0.59 ms | 1.44 / 1.72 ms | 11.64 / 2.03 ms |
| `vmess` | 0.54 / 0.62 ms | 1.39 / 1.59 ms | 1.68 / 17.97 ms |
| `anytls` | 0.30 / 0.39 ms | 1.12 / 1.27 ms | 1.22 / 19.50 ms |
| `tuic` | 0.34 / 0.37 ms | 1.20 / 1.36 ms | 10.98 / 25.50 ms |
| `http` | 0.58 / 0.68 ms | 1.22 / 1.36 ms | 1.29 / 23.77 ms |
| `socks` | 0.83 / 0.91 ms | 1.25 / 1.33 ms | 1.34 / 20.98 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **830.4 MB/s (745–877)** | 873.2 MB/s (773–913) | -4.9% | **874.6 MB/s (851–945)** | 959.6 MB/s (888–970) | -8.9% | 1.59 (1.42c) / 1.76 (1.57c) | 1.64 (1.53c) / 1.95 (1.83c) | 1.25 / 1.27 ms |
| `ss-chacha20` | **610.0 MB/s (528–782)** | 740.5 MB/s (544–830) | -17.6% | **816.9 MB/s (781–858)** | 812.3 MB/s (791–872) | +0.6% | 1.85 (1.52c) / 2.25 (1.83c) | 1.93 (1.59c) / 2.03 (1.67c) | 1.30 / 1.28 ms |
| `ss-2022` | **1409.2 MB/s (1126–1499)** | 961.9 MB/s (721–1283) | +46.5% | **1669.1 MB/s (1454–1741)** | 1621.0 MB/s (1449–1698) | +3.0% | 0.78 (1.28c) / 1.07 (1.76c) | 0.78 (1.24c) / 1.05 (1.66c) | 1.24 / 1.31 ms |
| `vless-plain` | **3246.4 MB/s (1622–3359)** | 851.9 MB/s (752–2433) | +281.1% | **3144.1 MB/s (2284–3379)** | 2126.1 MB/s (1296–2772) | +47.9% | 0.37 (1.03c) / 0.44 (1.23c) | 0.39 (0.75c) / 0.39 (0.75c) | 1.28 / 1.21 ms |
| `vless-tls-vision` | **614.5 MB/s (566–695)** | 519.8 MB/s (407–687) | +18.2% | **927.3 MB/s (887–976)** | 992.4 MB/s (918–1010) | -6.6% | 1.34 (1.25c) / 1.56 (1.45c) | 1.64 (1.60c) / 1.76 (1.72c) | 4.61 / 1.99 ms |
| `trojan-tls` | **698.3 MB/s (664–855)** | 706.9 MB/s (553–999) | -1.2% | **1082.8 MB/s (1016–1090)** | 1016.4 MB/s (910–1023) | +6.5% | 1.12 (1.20c) / 1.81 (1.93c) | 1.56 (1.53c) / 1.76 (1.72c) | 3.78 / 2.05 ms |
| `hysteria2` | **113.1 MB/s (109–118)** | 90.3 MB/s (87–99) | +25.3% | **156.0 MB/s (153–159)** | 76.1 MB/s (72–78) | +104.9% | 5.93 (0.92c) / 10.64 (1.66c) | 16.45 (1.24c) / 15.75 (1.19c) | 1.24 / 1.35 ms |
| `snell-v6` | **669.6 MB/s (631–1094)** | 551.7 MB/s (483–990) | +21.4% | **1498.6 MB/s (1383–1575)** | 1308.5 MB/s (1232–1348) | +14.5% | 0.90 (1.33c) / 1.37 (2.02c) | 1.05 (1.36c) / 1.34 (1.74c) | 1.44 / 1.51 ms |
| `vmess` | **595.0 MB/s (534–771)** | N/A | N/A | **860.2 MB/s (794–891)** | N/A | N/A | 1.76 (1.48c) / 2.05 (1.73c) | N/A | 1.39 / N/A ms |
| `anytls` | **577.0 MB/s (453–646)** | N/A | N/A | **971.2 MB/s (698–1061)** | N/A | N/A | 1.29 (1.16c) / 1.78 (1.60c) | N/A | 1.12 / N/A ms |
| `tuic` | **113.4 MB/s (112–117)** | N/A | N/A | **156.3 MB/s (154–159)** | N/A | N/A | 6.13 (0.96c) / 10.74 (1.68c) | N/A | 1.20 / N/A ms |
| `http` | **2054.1 MB/s (1335–3253)** | N/A | N/A | **3177.2 MB/s (2906–3438)** | N/A | N/A | 0.22 (0.69c) / 0.49 (1.54c) | N/A | 1.22 / N/A ms |
| `socks` | **1570.7 MB/s (1196–2188)** | N/A | N/A | **3404.5 MB/s (3256–3600)** | N/A | N/A | 0.32 (1.08c) / 0.41 (1.41c) | N/A | 1.25 / N/A ms |
