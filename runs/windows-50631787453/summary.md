## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.83 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **587.8 MB/s (473–654)** | 347.3 MB/s (299–383) | +69.2% | **662.6 MB/s (573–683)** | 544.2 MB/s (501–577) | +21.7% | 2.34 (1.51c) / 2.29 (1.48c) | 3.47 (1.89c) / 1.85 (1.01c) | 1.77 / 1.90 ms |
| `ss-chacha20` | **548.8 MB/s (511–628)** | 222.1 MB/s (192–322) | +147.1% | **613.0 MB/s (600–637)** | 377.4 MB/s (373–476) | +62.4% | 2.47 (1.52c) / 2.95 (1.82c) | 3.76 (1.54c) / 2.42 (0.99c) | 1.73 / 1.93 ms |
| `ss-2022` | **1022.1 MB/s (899–1039)** | 407.2 MB/s (352–535) | +151.0% | **1289.3 MB/s (1128–1301)** | 1153.7 MB/s (1066–1196) | +11.8% | 0.85 (1.06c) / 1.61 (2.00c) | 1.39 (1.58c) / 1.17 (1.33c) | 1.73 / 2.00 ms |
| `vless-plain` | **1842.4 MB/s (1165–2158)** | 519.9 MB/s (418–1259) | +254.4% | **2632.1 MB/s (2142–2795)** | 2299.9 MB/s (1764–2444) | +14.4% | 0.39 (0.98c) / 0.76 (1.89c) | 0.61 (1.30c) / 0.54 (1.15c) | 1.94 / 1.93 ms |
| `vless-tls-vision` | **423.3 MB/s (288–639)** | 326.9 MB/s (293–412) | +29.5% | **554.9 MB/s (465–601)** | 516.1 MB/s (425–581) | +7.5% | 2.12 (1.13c) / 2.25 (1.19c) | 2.59 (1.30c) / 2.32 (1.17c) | 6.27 / 3.10 ms |
| `trojan-tls` | **319.8 MB/s (279–489)** | 310.1 MB/s (287–343) | +3.1% | **559.0 MB/s (548–708)** | 402.7 MB/s (383–408) | +38.8% | 1.54 (0.90c) / 2.29 (1.35c) | 2.83 (1.13c) / 1.90 (0.76c) | 6.07 / 3.60 ms |
| `hysteria2` | **101.2 MB/s (96–107)** | 94.2 MB/s (92–99) | +7.5% | **98.2 MB/s (95–101)** | 90.2 MB/s (87–93) | +8.8% | 9.38 (0.92c) / 14.50 (1.42c) | 14.04 (1.26c) / 11.45 (1.03c) | 1.99 / 2.16 ms |
| `snell-v6` | **579.0 MB/s (507–670)** | 235.7 MB/s (207–244) | +145.6% | **771.9 MB/s (745–845)** | 335.9 MB/s (318–345) | +129.8% | 1.47 (1.15c) / 1.47 (1.15c) | 4.37 (1.46c) / 2.03 (0.68c) | 2.25 / 2.73 ms |
| `vmess` | **335.5 MB/s (317–645)** | 267.6 MB/s (206–276) | +25.4% | **573.8 MB/s (204–623)** | 373.1 MB/s (357–389) | +53.8% | 3.00 (1.29c) / 2.76 (1.18c) | 3.81 (1.43c) / 2.29 (0.86c) | 2.94 / 2.49 ms |
| `anytls` | **441.9 MB/s (383–472)** | 501.7 MB/s (348–525) | -11.9% | **518.4 MB/s (501–548)** | 662.8 MB/s (613–682) | -21.8% | 1.93 (1.00c) / 2.69 (1.39c) | 1.66 (1.08c) / 1.83 (1.19c) | 11.90 / 1.95 ms |
| `tuic` | **111.1 MB/s (104–123)** | 99.9 MB/s (91–102) | +11.2% | **106.0 MB/s (99–109)** | 89.4 MB/s (88–90) | +18.5% | 9.13 (0.96c) / 15.40 (1.62c) | 13.48 (1.20c) / 11.77 (1.05c) | 1.68 / 2.17 ms |
| `http` | **1682.2 MB/s (1175–1983)** | 460.1 MB/s (294–538) | +265.7% | **2509.2 MB/s (2355–2739)** | 1589.6 MB/s (1080–1656) | +57.8% ⚠️ | 0.34 (0.86c) / 0.66 (1.67c) | 0.54 (0.77c) / 0.49 (0.70c) | 1.74 / 2.11 ms |
| `socks` | **2143.8 MB/s (1624–2306)** | 501.9 MB/s (335–992) | +327.2% | **2602.6 MB/s (1865–2674)** | 1475.5 MB/s (1371–1730) | +76.4% ⚠️ | 0.54 (1.27c) / 0.54 (1.27c) | 0.37 (0.55c) / 0.76 (1.14c) | 1.73 / 2.14 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.67 / 0.77 ms | 1.77 / 1.90 ms | 11.75 / 15.38 ms |
| `ss-chacha20` | 0.68 / 0.77 ms | 1.73 / 1.93 ms | 1.83 / 17.55 ms |
| `ss-2022` | 0.67 / 0.91 ms | 1.73 / 2.00 ms | 11.94 / 26.47 ms |
| `vless-plain` | 0.73 / 0.82 ms | 1.94 / 1.93 ms | 12.56 / 24.22 ms |
| `vless-tls-vision` | 5.15 / 1.96 ms | 6.27 / 3.10 ms | 17.10 / 27.50 ms |
| `trojan-tls` | 5.06 / 2.35 ms | 6.07 / 3.60 ms | 17.01 / 27.99 ms |
| `hysteria2` | 0.52 / 0.61 ms | 1.99 / 2.16 ms | 11.75 / 20.60 ms |
| `snell-v6` | 0.81 / 0.97 ms | 2.25 / 2.73 ms | 12.81 / 25.98 ms |
| `vmess` | 0.98 / 1.01 ms | 2.94 / 2.49 ms | 12.35 / 17.27 ms |
| `anytls` | 10.66 / 0.61 ms | 11.90 / 1.95 ms | 12.25 / 17.40 ms |
| `tuic` | 0.46 / 0.60 ms | 1.68 / 2.17 ms | 11.86 / 26.30 ms |
| `http` | 0.84 / 1.06 ms | 1.74 / 2.11 ms | 11.89 / 19.60 ms |
| `socks` | 1.14 / 1.49 ms | 1.73 / 2.14 ms | 1.90 / 12.85 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **587.8 MB/s (473–654)** | 376.7 MB/s (338–444) | +56.0% | **662.6 MB/s (573–683)** | 405.2 MB/s (381–480) | +63.5% ⚠️ | 2.34 (1.51c) / 2.29 (1.48c) | 2.71 (1.13c) / 2.64 (1.10c) | 1.77 / 2.03 ms |
| `ss-chacha20` | **548.8 MB/s (511–628)** | 372.4 MB/s (231–401) | +47.4% | **613.0 MB/s (600–637)** | 367.7 MB/s (359–395) | +66.7% ⚠️ | 2.47 (1.52c) / 2.95 (1.82c) | 2.81 (1.04c) / 3.30 (1.22c) | 1.73 / 2.15 ms |
| `ss-2022` | **1022.1 MB/s (899–1039)** | 593.6 MB/s (448–803) | +72.2% | **1289.3 MB/s (1128–1301)** | 926.8 MB/s (889–1014) | +39.1% | 0.85 (1.06c) / 1.61 (2.00c) | 1.29 (1.23c) / 1.25 (1.18c) | 1.73 / 2.12 ms |
| `vless-plain` | **1842.4 MB/s (1165–2158)** | 1260.4 MB/s (1016–1338) | +46.2% | **2632.1 MB/s (2142–2795)** | 1597.8 MB/s (1358–1820) | +64.7% ⚠️ | 0.39 (0.98c) / 0.76 (1.89c) | 0.46 (0.73c) / 0.76 (1.20c) | 1.94 / 2.03 ms |
| `vless-tls-vision` | **423.3 MB/s (288–639)** | 414.5 MB/s (244–462) | +2.1% | **554.9 MB/s (465–601)** | 464.4 MB/s (400–512) | +19.5% | 2.12 (1.13c) / 2.25 (1.19c) | 2.00 (0.92c) / 2.47 (1.13c) | 6.27 / 3.51 ms |
| `trojan-tls` | **319.8 MB/s (279–489)** | 348.6 MB/s (338–417) | -8.3% | **559.0 MB/s (548–708)** | 444.1 MB/s (410–466) | +25.9% | 1.54 (0.90c) / 2.29 (1.35c) | 2.39 (1.05c) / 2.22 (0.98c) | 6.07 / 3.13 ms |
| `hysteria2` | **101.2 MB/s (96–107)** | 66.9 MB/s (56–73) | +51.3% | **98.2 MB/s (95–101)** | 52.3 MB/s (51–53) | +87.7% | 9.38 (0.92c) / 14.50 (1.42c) | 29.76 (1.55c) / 24.41 (1.27c) | 1.99 / 1.70 ms |
| `snell-v6` | **579.0 MB/s (507–670)** | 516.6 MB/s (393–681) | +12.1% | **771.9 MB/s (745–845)** | 985.4 MB/s (930–1000) | -21.7% ⚠️ | 1.47 (1.15c) / 1.47 (1.15c) | 1.47 (1.42c) / 1.73 (1.68c) | 2.25 / 2.02 ms |
| `vmess` | **335.5 MB/s (317–645)** | N/A | N/A | **573.8 MB/s (204–623)** | N/A | N/A | 3.00 (1.29c) / 2.76 (1.18c) | N/A | 2.94 / N/A ms |
| `anytls` | **441.9 MB/s (383–472)** | N/A | N/A | **518.4 MB/s (501–548)** | N/A | N/A | 1.93 (1.00c) / 2.69 (1.39c) | N/A | 11.90 / N/A ms |
| `tuic` | **111.1 MB/s (104–123)** | N/A | N/A | **106.0 MB/s (99–109)** | N/A | N/A | 9.13 (0.96c) / 15.40 (1.62c) | N/A | 1.68 / N/A ms |
| `http` | **1682.2 MB/s (1175–1983)** | N/A | N/A | **2509.2 MB/s (2355–2739)** | N/A | N/A | 0.34 (0.86c) / 0.66 (1.67c) | N/A | 1.74 / N/A ms |
| `socks` | **2143.8 MB/s (1624–2306)** | N/A | N/A | **2602.6 MB/s (1865–2674)** | N/A | N/A | 0.54 (1.27c) / 0.54 (1.27c) | N/A | 1.73 / N/A ms |
