## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.94 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **407.7 MB/s (333–478)** | 314.2 MB/s (245–355) | +29.8% | **424.9 MB/s (359–473)** | 565.4 MB/s (503–579) | -24.9% | 2.27 (0.95c) / 3.12 (1.30c) | 3.35 (1.84c) / 2.29 (1.26c) | 2.18 / 1.86 ms |
| `ss-chacha20` | **399.4 MB/s (292–442)** | 313.6 MB/s (270–331) | +27.4% | **373.4 MB/s (340–427)** | 509.0 MB/s (502–524) | -26.6% | 2.90 (1.09c) / 3.35 (1.25c) | 3.69 (1.88c) / 2.47 (1.26c) | 2.12 / 1.89 ms |
| `ss-2022` | **579.1 MB/s (482–710)** | 516.1 MB/s (286–686) | +12.2% | **711.5 MB/s (464–819)** | 1076.3 MB/s (884–1240) | -33.9% | 1.17 (0.74c) / 1.69 (1.07c) | 1.32 (1.41c) / 1.15 (1.23c) | 2.40 / 1.93 ms |
| `vless-plain` | **1088.3 MB/s (851–1127)** | 1237.7 MB/s (566–2097) | -12.1% | **1472.7 MB/s (1171–1655)** | 1975.1 MB/s (1458–2489) | -25.4% | 0.44 (0.63c) / 0.66 (0.94c) | 0.49 (0.97c) / 0.59 (1.16c) | 2.36 / 1.85 ms |
| `vless-tls-vision` | **273.0 MB/s (214–281)** | 346.7 MB/s (275–372) | -21.3% | **392.6 MB/s (383–441)** | 606.4 MB/s (563–623) | -35.3% | 2.44 (0.98c) / 2.39 (0.96c) | 2.54 (1.52c) / 2.10 (1.26c) | 7.71 / 2.98 ms |
| `trojan-tls` | **357.7 MB/s (283–409)** | 363.8 MB/s (334–371) | -1.7% | **486.2 MB/s (411–516)** | 626.6 MB/s (598–633) | -22.4% | 1.90 (0.90c) / 2.42 (1.14c) | 2.71 (1.68c) / 2.00 (1.24c) | 6.38 / 3.02 ms |
| `hysteria2` | **85.2 MB/s (31–99)** | 96.4 MB/s (89–98) | -11.6% | **90.1 MB/s (49–101)** | 88.4 MB/s (85–89) | +1.9% | 12.33 (0.90c) / 14.14 (1.04c) | 21.58 (1.90c) / 14.38 (1.26c) | 1.88 / 2.02 ms |
| `snell-v6` | **515.0 MB/s (485–557)** | 307.9 MB/s (269–335) | +67.3% | **720.5 MB/s (707–842)** | 491.0 MB/s (471–504) | +46.7% | 1.20 (0.91c) / 1.76 (1.33c) | 4.47 (2.18c) / 1.98 (0.97c) | 2.26 / 2.45 ms |
| `vmess` | **401.7 MB/s (377–464)** | 282.3 MB/s (236–352) | +42.3% | **409.9 MB/s (364–445)** | 515.3 MB/s (492–554) | -20.5% | 3.03 (1.23c) / 2.76 (1.12c) | 3.39 (1.77c) / 2.37 (1.24c) | 2.24 / 2.00 ms |
| `anytls` | **480.1 MB/s (406–501)** | 500.4 MB/s (493–507) | -4.0% | **530.4 MB/s (468–659)** | 883.0 MB/s (858–930) | -39.9% | 1.93 (1.03c) / 2.64 (1.41c) | 1.49 (1.32c) / 2.15 (1.91c) | 1.59 / 1.59 ms |
| `tuic` | **108.2 MB/s (100–111)** | 95.8 MB/s (92–97) | +12.9% | **110.5 MB/s (109–112)** | 88.7 MB/s (88–90) | +24.5% | 8.79 (0.97c) / 16.04 (1.77c) | 22.12 (1.96c) / 14.65 (1.30c) | 1.68 / 1.85 ms |
| `http` | **1353.4 MB/s (853–1677)** | 1478.6 MB/s (1005–1917) | -8.5% | **2624.4 MB/s (2261–2649)** | 2398.9 MB/s (1915–2525) | +9.4% | 0.34 (0.87c) / 0.88 (2.23c) | 0.61 (1.38c) / 0.51 (1.16c) | 1.69 / 1.83 ms |
| `socks` | **1560.7 MB/s (1228–2119)** | 1322.5 MB/s (663–2152) | +18.0% | **2529.4 MB/s (2301–2704)** | 2454.5 MB/s (2068–2622) | +3.1% | 0.37 (0.92c) / 0.66 (1.65c) | 0.59 (1.39c) / 0.49 (1.16c) | 1.72 / 1.84 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.83 / 0.74 ms | 2.18 / 1.86 ms | 12.47 / 20.83 ms |
| `ss-chacha20` | 0.82 / 0.74 ms | 2.12 / 1.89 ms | 12.25 / 2.29 ms |
| `ss-2022` | 0.82 / 0.86 ms | 2.40 / 1.93 ms | 12.63 / 18.64 ms |
| `vless-plain` | 0.86 / 0.79 ms | 2.36 / 1.85 ms | 13.14 / 1.99 ms |
| `vless-tls-vision` | 6.34 / 1.88 ms | 7.71 / 2.98 ms | 17.85 / 3.16 ms |
| `trojan-tls` | 5.26 / 1.93 ms | 6.38 / 3.02 ms | 16.71 / 3.10 ms |
| `hysteria2` | 0.48 / 0.55 ms | 1.88 / 2.02 ms | 12.06 / 24.01 ms |
| `snell-v6` | 0.82 / 0.86 ms | 2.26 / 2.45 ms | 13.04 / 22.60 ms |
| `vmess` | 0.81 / 0.78 ms | 2.24 / 2.00 ms | 12.74 / 2.23 ms |
| `anytls` | 0.46 / 0.48 ms | 1.59 / 1.59 ms | 11.68 / 14.86 ms |
| `tuic` | 0.47 / 0.49 ms | 1.68 / 1.85 ms | 12.16 / 25.47 ms |
| `http` | 0.82 / 0.92 ms | 1.69 / 1.83 ms | 1.76 / 2.43 ms |
| `socks` | 1.13 / 1.28 ms | 1.72 / 1.84 ms | 1.80 / 1.90 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **407.7 MB/s (333–478)** | 693.9 MB/s (557–740) | -41.2% | **424.9 MB/s (359–473)** | 688.7 MB/s (639–695) | -38.3% | 2.27 (0.95c) / 3.12 (1.30c) | 2.20 (1.49c) / 2.59 (1.76c) | 2.18 / 1.74 ms |
| `ss-chacha20` | **399.4 MB/s (292–442)** | 550.6 MB/s (422–613) | -27.5% | **373.4 MB/s (340–427)** | 622.2 MB/s (584–638) | -40.0% | 2.90 (1.09c) / 3.35 (1.25c) | 2.81 (1.71c) / 2.49 (1.52c) | 2.12 / 1.74 ms |
| `ss-2022` | **579.1 MB/s (482–710)** | 782.6 MB/s (468–1020) | -26.0% | **711.5 MB/s (464–819)** | 1304.5 MB/s (865–1322) | -45.5% | 1.17 (0.74c) / 1.69 (1.07c) | 0.98 (1.13c) / 1.29 (1.49c) | 2.40 / 1.73 ms |
| `vless-plain` | **1088.3 MB/s (851–1127)** | 888.4 MB/s (397–1227) | +22.5% | **1472.7 MB/s (1171–1655)** | 2344.5 MB/s (1423–2546) | -37.2% | 0.44 (0.63c) / 0.66 (0.94c) | 0.51 (1.05c) / 0.61 (1.25c) | 2.36 / 1.67 ms |
| `vless-tls-vision` | **273.0 MB/s (214–281)** | 537.9 MB/s (456–624) | -49.2% | **392.6 MB/s (383–441)** | 725.9 MB/s (664–743) | -45.9% | 2.44 (0.98c) / 2.39 (0.96c) | 2.32 (1.63c) / 2.15 (1.51c) | 7.71 / 2.57 ms |
| `trojan-tls` | **357.7 MB/s (283–409)** | 689.6 MB/s (641–747) | -48.1% | **486.2 MB/s (411–516)** | 733.4 MB/s (680–747) | -33.7% | 1.90 (0.90c) / 2.42 (1.14c) | 2.44 (1.75c) / 1.90 (1.37c) | 6.38 / 2.84 ms |
| `hysteria2` | **85.2 MB/s (31–99)** | 69.7 MB/s (61–82) | +22.2% | **90.1 MB/s (49–101)** | 52.7 MB/s (52–53) | +70.9% | 12.33 (0.90c) / 14.14 (1.04c) | 28.47 (1.50c) / 24.49 (1.29c) | 1.88 / 1.75 ms |
| `snell-v6` | **515.0 MB/s (485–557)** | 655.5 MB/s (537–707) | -21.4% | **720.5 MB/s (707–842)** | 971.5 MB/s (877–977) | -25.8% | 1.20 (0.91c) / 1.76 (1.33c) | 1.47 (1.39c) / 2.12 (2.01c) | 2.26 / 1.97 ms |
| `vmess` | **401.7 MB/s (377–464)** | N/A | N/A | **409.9 MB/s (364–445)** | N/A | N/A | 3.03 (1.23c) / 2.76 (1.12c) | N/A | 2.24 / N/A ms |
| `anytls` | **480.1 MB/s (406–501)** | N/A | N/A | **530.4 MB/s (468–659)** | N/A | N/A | 1.93 (1.03c) / 2.64 (1.41c) | N/A | 1.59 / N/A ms |
| `tuic` | **108.2 MB/s (100–111)** | N/A | N/A | **110.5 MB/s (109–112)** | N/A | N/A | 8.79 (0.97c) / 16.04 (1.77c) | N/A | 1.68 / N/A ms |
| `http` | **1353.4 MB/s (853–1677)** | N/A | N/A | **2624.4 MB/s (2261–2649)** | N/A | N/A | 0.34 (0.87c) / 0.88 (2.23c) | N/A | 1.69 / N/A ms |
| `socks` | **1560.7 MB/s (1228–2119)** | N/A | N/A | **2529.4 MB/s (2301–2704)** | N/A | N/A | 0.37 (0.92c) / 0.66 (1.65c) | N/A | 1.72 / N/A ms |
