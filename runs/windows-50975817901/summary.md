## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.22 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `slow`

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
| `ss-aes256` | **486.9 MB/s (471–582)** | 259.4 MB/s (238–287) | +87.7% | **649.8 MB/s (628–685)** | 401.3 MB/s (358–425) | +61.9% ⚠️ | 2.59 (1.69c) / 2.17 (1.42c) | 3.64 (1.44c) / 2.12 (0.84c) | 1.82 / 2.27 ms |
| `ss-chacha20` | **442.4 MB/s (402–552)** | 231.8 MB/s (204–263) | +90.9% | **548.9 MB/s (502–576)** | 339.0 MB/s (327–362) | +61.9% ⚠️ | 2.78 (1.51c) / 2.69 (1.46c) | 3.66 (1.25c) / 2.71 (0.92c) | 1.96 / 2.33 ms |
| `ss-2022` | **558.1 MB/s (491–599)** | 363.8 MB/s (331–540) | +53.4% | **1169.9 MB/s (1001–1191)** | 784.4 MB/s (709–798) | +49.1% ⚠️ | 1.10 (1.25c) / 1.37 (1.55c) | 1.17 (0.90c) / 1.34 (1.03c) | 1.89 / 2.26 ms |
| `vless-plain` | **1755.8 MB/s (810–2389)** | 419.1 MB/s (326–504) | +318.9% | **2585.0 MB/s (1997–2664)** | 1610.2 MB/s (1334–1726) | +60.5% ⚠️ | 0.32 (0.77c) / 0.83 (2.00c) | 0.41 (0.63c) / 0.64 (0.96c) | 1.70 / 2.20 ms |
| `vless-tls-vision` | **494.4 MB/s (377–678)** | 273.2 MB/s (190–342) | +81.0% | **694.1 MB/s (642–705)** | 401.4 MB/s (327–414) | +72.9% | 2.08 (1.42c) / 1.64 (1.12c) | 2.81 (1.07c) / 2.64 (1.01c) | 5.02 / 3.73 ms |
| `trojan-tls` | **574.5 MB/s (394–698)** | 287.8 MB/s (269–325) | +99.6% | **759.0 MB/s (681–795)** | 408.1 MB/s (375–456) | +86.0% ⚠️ | 1.76 (1.31c) / 2.12 (1.58c) | 3.15 (1.28c) / 2.05 (0.83c) | 5.04 / 3.53 ms |
| `hysteria2` | **100.0 MB/s (95–102)** | 94.1 MB/s (93–99) | +6.3% | **100.1 MB/s (97–112)** | 89.0 MB/s (87–90) | +12.4% | 9.18 (0.94c) / 14.77 (1.52c) | 14.38 (1.27c) / 11.77 (1.04c) | 2.45 / 2.22 ms |
| `snell-v6` | **496.5 MB/s (433–693)** | 210.5 MB/s (205–221) | +135.9% | **912.3 MB/s (659–1043)** | 337.8 MB/s (331–376) | +170.1% | 1.27 (1.08c) / 1.90 (1.61c) | 4.47 (1.55c) / 2.08 (0.72c) | 2.42 / 2.81 ms |
| `vmess` | **349.6 MB/s (245–385)** | 249.7 MB/s (219–261) | +40.0% | **345.8 MB/s (299–374)** | 367.9 MB/s (365–408) | -6.0% | 3.20 (1.07c) / 3.30 (1.10c) | 3.42 (1.28c) / 2.47 (0.93c) | 2.86 / 2.36 ms |
| `anytls` | **368.5 MB/s (340–433)** | 503.2 MB/s (464–515) | -26.8% | **427.6 MB/s (406–456)** | 868.4 MB/s (839–881) | -50.8% ⚠️ | 2.49 (1.07c) / 2.34 (1.01c) | 1.51 (1.31c) / 2.12 (1.84c) | 1.73 / 1.74 ms |
| `tuic` | **90.9 MB/s (83–99)** | 94.1 MB/s (88–100) | -3.4% | **101.2 MB/s (93–109)** | 87.8 MB/s (87–88) | +15.2% ⚠️ | 8.98 (0.90c) / 13.57 (1.36c) | 22.14 (1.94c) / 14.67 (1.29c) | 1.88 / 1.96 ms |
| `http` | **1362.0 MB/s (1116–1547)** | 984.2 MB/s (672–1081) | +38.4% | **1736.7 MB/s (1506–1827)** | 2239.7 MB/s (1548–2571) | -22.5% ⚠️ | 0.27 (0.45c) / 0.76 (1.27c) | 0.64 (1.32c) / 0.61 (1.26c) | 2.11 / 1.93 ms |
| `socks` | **1174.5 MB/s (1096–1325)** | 694.0 MB/s (412–2325) | +69.2% | **1931.8 MB/s (1799–1984)** | 2023.8 MB/s (1717–2562) | -4.5% | 0.39 (0.74c) / 0.66 (1.25c) | 0.32 (0.64c) / 0.64 (1.28c) | 1.95 / 1.92 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.72 / 0.95 ms | 1.82 / 2.27 ms | 12.37 / 24.58 ms |
| `ss-chacha20` | 0.76 / 0.92 ms | 1.96 / 2.33 ms | 12.34 / 26.66 ms |
| `ss-2022` | 0.76 / 0.99 ms | 1.89 / 2.26 ms | 12.22 / 19.19 ms |
| `vless-plain` | 0.65 / 0.93 ms | 1.70 / 2.20 ms | 1.80 / 18.93 ms |
| `vless-tls-vision` | 4.00 / 2.35 ms | 5.02 / 3.73 ms | 15.24 / 15.56 ms |
| `trojan-tls` | 4.06 / 2.22 ms | 5.04 / 3.53 ms | 15.33 / 23.80 ms |
| `hysteria2` | 0.62 / 0.62 ms | 2.45 / 2.22 ms | 13.43 / 26.54 ms |
| `snell-v6` | 0.84 / 0.96 ms | 2.42 / 2.81 ms | 12.56 / 28.62 ms |
| `vmess` | 0.92 / 0.93 ms | 2.86 / 2.36 ms | 13.30 / 21.03 ms |
| `anytls` | 0.49 / 0.53 ms | 1.73 / 1.74 ms | 11.93 / 24.05 ms |
| `tuic` | 0.52 / 0.52 ms | 1.88 / 1.96 ms | 12.40 / 26.17 ms |
| `http` | 0.99 / 1.01 ms | 2.11 / 1.93 ms | 12.13 / 21.91 ms |
| `socks` | 1.33 / 1.35 ms | 1.95 / 1.92 ms | 2.11 / 22.20 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **486.9 MB/s (471–582)** | 445.7 MB/s (345–546) | +9.2% | **649.8 MB/s (628–685)** | 469.7 MB/s (348–610) | +38.4% | 2.59 (1.69c) / 2.17 (1.42c) | 2.42 (1.16c) / 2.95 (1.41c) | 1.82 / 1.94 ms |
| `ss-chacha20` | **442.4 MB/s (402–552)** | 414.8 MB/s (317–610) | +6.7% | **548.9 MB/s (502–576)** | 603.2 MB/s (576–612) | -9.0% | 2.78 (1.51c) / 2.69 (1.46c) | 2.90 (1.74c) / 2.71 (1.63c) | 1.96 / 2.05 ms |
| `ss-2022` | **558.1 MB/s (491–599)** | 582.2 MB/s (493–825) | -4.1% | **1169.9 MB/s (1001–1191)** | 1305.8 MB/s (1138–1339) | -10.4% | 1.10 (1.25c) / 1.37 (1.55c) | 1.27 (1.60c) / 1.34 (1.69c) | 1.89 / 2.00 ms |
| `vless-plain` | **1755.8 MB/s (810–2389)** | 628.3 MB/s (350–800) | +179.4% | **2585.0 MB/s (1997–2664)** | 2255.8 MB/s (1230–2421) | +14.6% | 0.32 (0.77c) / 0.83 (2.00c) | 0.44 (0.79c) / 0.88 (1.58c) | 1.70 / 1.72 ms |
| `vless-tls-vision` | **494.4 MB/s (377–678)** | 442.6 MB/s (251–680) | +11.7% | **694.1 MB/s (642–705)** | 722.2 MB/s (681–725) | -3.9% | 2.08 (1.42c) / 1.64 (1.12c) | 2.56 (1.82c) / 2.12 (1.51c) | 5.02 / 2.82 ms |
| `trojan-tls` | **574.5 MB/s (394–698)** | 581.9 MB/s (537–803) | -1.3% | **759.0 MB/s (681–795)** | 724.2 MB/s (692–737) | +4.8% | 1.76 (1.31c) / 2.12 (1.58c) | 2.15 (1.54c) / 2.08 (1.49c) | 5.04 / 2.89 ms |
| `hysteria2` | **100.0 MB/s (95–102)** | 68.9 MB/s (66–77) | +45.2% | **100.1 MB/s (97–112)** | 51.4 MB/s (48–52) | +94.8% | 9.18 (0.94c) / 14.77 (1.52c) | 31.10 (1.58c) / 26.05 (1.32c) | 2.45 / 1.98 ms |
| `snell-v6` | **496.5 MB/s (433–693)** | 466.1 MB/s (413–600) | +6.5% | **912.3 MB/s (659–1043)** | 960.6 MB/s (900–982) | -5.0% | 1.27 (1.08c) / 1.90 (1.61c) | 1.61 (1.52c) / 1.81 (1.71c) | 2.42 / 2.05 ms |
| `vmess` | **349.6 MB/s (245–385)** | N/A | N/A | **345.8 MB/s (299–374)** | N/A | N/A | 3.20 (1.07c) / 3.30 (1.10c) | N/A | 2.86 / N/A ms |
| `anytls` | **368.5 MB/s (340–433)** | N/A | N/A | **427.6 MB/s (406–456)** | N/A | N/A | 2.49 (1.07c) / 2.34 (1.01c) | N/A | 1.73 / N/A ms |
| `tuic` | **90.9 MB/s (83–99)** | N/A | N/A | **101.2 MB/s (93–109)** | N/A | N/A | 8.98 (0.90c) / 13.57 (1.36c) | N/A | 1.88 / N/A ms |
| `http` | **1362.0 MB/s (1116–1547)** | N/A | N/A | **1736.7 MB/s (1506–1827)** | N/A | N/A | 0.27 (0.45c) / 0.76 (1.27c) | N/A | 2.11 / N/A ms |
| `socks` | **1174.5 MB/s (1096–1325)** | N/A | N/A | **1931.8 MB/s (1799–1984)** | N/A | N/A | 0.39 (0.74c) / 0.66 (1.25c) | N/A | 1.95 / N/A ms |
