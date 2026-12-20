## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.83 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **724.0 MB/s (455–790)** | 368.4 MB/s (337–493) | +96.6% | **864.3 MB/s (843–926)** | 610.7 MB/s (590–671) | +41.5% | 1.51 (1.32c) / 1.85 (1.62c) | 2.39 (1.48c) / 1.44 (0.89c) | 1.44 / 1.49 ms |
| `ss-chacha20` | **597.2 MB/s (460–733)** | 298.4 MB/s (238–517) | +100.2% | **734.6 MB/s (717–764)** | 677.4 MB/s (556–730) | +8.4% | 2.29 (1.69c) / 1.71 (1.26c) | 2.34 (1.52c) / 1.71 (1.11c) | 1.30 / 7.65 ms |
| `ss-2022` | **929.4 MB/s (644–988)** | 531.8 MB/s (425–596) | +74.8% | **1369.6 MB/s (1287–1643)** | 1251.8 MB/s (1108–1619) | +9.4% | 0.66 (0.93c) / 1.20 (1.69c) | 0.95 (1.24c) / 0.83 (1.08c) | 1.75 / 6.46 ms |
| `vless-plain` | **1891.8 MB/s (1142–2642)** | 845.2 MB/s (501–1176) | +123.8% | **3191.4 MB/s (2348–3343)** | 3091.6 MB/s (2136–3256) | +3.2% | 0.29 (0.87c) / 0.49 (1.46c) | 0.34 (0.91c) / 0.49 (1.30c) | 1.30 / 1.54 ms |
| `vless-tls-vision` | **533.4 MB/s (488–580)** | 391.7 MB/s (366–454) | +36.2% | **936.8 MB/s (875–947)** | 882.1 MB/s (810–920) | +6.2% | 1.29 (1.18c) / 1.51 (1.39c) | 1.76 (1.54c) / 1.51 (1.33c) | 4.75 / 2.68 ms |
| `trojan-tls` | **655.3 MB/s (430–850)** | 579.1 MB/s (504–593) | +13.1% | **1045.5 MB/s (973–1078)** | 901.6 MB/s (839–948) | +16.0% | 1.49 (1.55c) / 1.51 (1.57c) | 2.00 (1.79c) / 1.44 (1.29c) | 3.65 / 2.49 ms |
| `hysteria2` | **118.0 MB/s (107–146)** | 74.7 MB/s (64–77) | +58.0% | **139.0 MB/s (129–143)** | 132.4 MB/s (132–133) | +5.0% ⚠️ | 6.74 (0.93c) / 10.30 (1.42c) | 13.84 (1.83c) / 10.01 (1.32c) | 1.25 / 1.62 ms |
| `snell-v6` | **629.2 MB/s (559–809)** | 373.8 MB/s (333–387) | +68.3% | **1486.0 MB/s (1020–1571)** | 659.0 MB/s (571–703) | +125.5% | 0.73 (0.95c) / 1.22 (1.59c) | 3.00 (1.89c) / 1.59 (1.00c) | 1.62 / 1.87 ms |
| `vmess` | **551.5 MB/s (495–707)** | 456.7 MB/s (279–557) | +20.7% | **616.4 MB/s (502–729)** | 776.2 MB/s (760–810) | -20.6% ⚠️ | 1.90 (1.14c) / 1.73 (1.04c) | 2.37 (1.85c) / 1.47 (1.15c) | 1.52 / 7.38 ms |
| `anytls` | **570.2 MB/s (480–705)** | 727.2 MB/s (709–734) | -21.6% | **779.5 MB/s (693–975)** | 1237.6 MB/s (1155–1284) | -37.0% | 1.37 (1.08c) / 1.85 (1.47c) | 1.25 (1.52c) / 1.34 (1.64c) | 1.11 / 1.19 ms |
| `tuic` | **129.5 MB/s (114–134)** | 81.4 MB/s (78–99) | +59.2% | **138.0 MB/s (126–144)** | 133.9 MB/s (130–137) | +3.1% | 6.93 (0.95c) / 10.35 (1.41c) | 10.52 (1.41c) / 8.30 (1.11c) | 1.36 / 1.50 ms |
| `http` | **1276.9 MB/s (1220–2172)** | 406.0 MB/s (333–1176) | +214.5% | **2731.5 MB/s (1713–2759)** | 2321.8 MB/s (1603–2367) | +17.6% | 0.29 (0.72c) / 0.46 (1.13c) | 0.37 (0.75c) / 0.44 (0.89c) | 1.46 / 1.44 ms |
| `socks` | **1258.8 MB/s (1224–2134)** | 810.2 MB/s (475–1892) | +55.4% | **2716.1 MB/s (2326–2802)** | 2285.0 MB/s (1518–2600) | +18.9% | 0.37 (0.96c) / 0.46 (1.22c) | 0.34 (0.67c) / 0.44 (0.86c) | 1.54 / 1.57 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.54 / 0.63 ms | 1.44 / 1.49 ms | 1.56 / 1.94 ms |
| `ss-chacha20` | 0.51 / 6.76 ms | 1.30 / 7.65 ms | 12.17 / 23.59 ms |
| `ss-2022` | 0.67 / 5.67 ms | 1.75 / 6.46 ms | 12.88 / 15.70 ms |
| `vless-plain` | 0.51 / 0.65 ms | 1.30 / 1.54 ms | 12.04 / 16.32 ms |
| `vless-tls-vision` | 3.89 / 1.78 ms | 4.75 / 2.68 ms | 14.48 / 25.25 ms |
| `trojan-tls` | 2.96 / 1.62 ms | 3.65 / 2.49 ms | 3.82 / 2.75 ms |
| `hysteria2` | 0.31 / 0.43 ms | 1.25 / 1.62 ms | 11.08 / 2.55 ms |
| `snell-v6` | 0.60 / 0.61 ms | 1.62 / 1.87 ms | 11.90 / 23.54 ms |
| `vmess` | 0.56 / 6.38 ms | 1.52 / 7.38 ms | 12.49 / 26.93 ms |
| `anytls` | 0.29 / 0.36 ms | 1.11 / 1.19 ms | 1.21 / 16.56 ms |
| `tuic` | 0.36 / 0.43 ms | 1.36 / 1.50 ms | 11.67 / 16.22 ms |
| `http` | 0.69 / 0.71 ms | 1.46 / 1.44 ms | 11.56 / 25.03 ms |
| `socks` | 1.00 / 1.09 ms | 1.54 / 1.57 ms | 12.12 / 16.33 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **724.0 MB/s (455–790)** | 560.8 MB/s (532–670) | +29.1% | **864.3 MB/s (843–926)** | 646.2 MB/s (588–685) | +33.7% | 1.51 (1.32c) / 1.85 (1.62c) | 2.00 (1.27c) / 1.73 (1.10c) | 1.44 / 1.35 ms |
| `ss-chacha20` | **597.2 MB/s (460–733)** | 566.3 MB/s (368–647) | +5.5% | **734.6 MB/s (717–764)** | 554.0 MB/s (533–601) | +32.6% ⚠️ | 2.29 (1.69c) / 1.71 (1.26c) | 2.05 (1.14c) / 1.88 (1.05c) | 1.30 / 1.56 ms |
| `ss-2022` | **929.4 MB/s (644–988)** | 685.0 MB/s (584–925) | +35.7% | **1369.6 MB/s (1287–1643)** | 1361.4 MB/s (1119–1585) | +0.6% | 0.66 (0.93c) / 1.20 (1.69c) | 0.76 (1.04c) / 1.02 (1.41c) | 1.75 / 2.20 ms |
| `vless-plain` | **1891.8 MB/s (1142–2642)** | 1193.2 MB/s (676–1875) | +58.5% | **3191.4 MB/s (2348–3343)** | 2243.3 MB/s (2112–2395) | +42.3% | 0.29 (0.87c) / 0.49 (1.46c) | 0.39 (0.88c) / 0.51 (1.16c) | 1.30 / 1.46 ms |
| `vless-tls-vision` | **533.4 MB/s (488–580)** | 537.1 MB/s (459–687) | -0.7% | **936.8 MB/s (875–947)** | 643.5 MB/s (585–714) | +45.6% | 1.29 (1.18c) / 1.51 (1.39c) | 1.39 (0.90c) / 2.22 (1.43c) | 4.75 / 2.01 ms |
| `trojan-tls` | **655.3 MB/s (430–850)** | 496.9 MB/s (441–728) | +31.9% | **1045.5 MB/s (973–1078)** | 713.4 MB/s (671–870) | +46.6% | 1.49 (1.55c) / 1.51 (1.57c) | 1.56 (1.18c) / 1.71 (1.29c) | 3.65 / 2.25 ms |
| `hysteria2` | **118.0 MB/s (107–146)** | 94.5 MB/s (81–115) | +24.8% | **139.0 MB/s (129–143)** | 61.4 MB/s (60–67) | +126.5% | 6.74 (0.93c) / 10.30 (1.42c) | 16.94 (1.05c) / 15.21 (0.94c) | 1.25 / 1.28 ms |
| `snell-v6` | **629.2 MB/s (559–809)** | 713.3 MB/s (462–812) | -11.8% | **1486.0 MB/s (1020–1571)** | 1150.7 MB/s (1001–1302) | +29.1% | 0.73 (0.95c) / 1.22 (1.59c) | 1.42 (1.60c) / 1.02 (1.16c) | 1.62 / 1.49 ms |
| `vmess` | **551.5 MB/s (495–707)** | N/A | N/A | **616.4 MB/s (502–729)** | N/A | N/A | 1.90 (1.14c) / 1.73 (1.04c) | N/A | 1.52 / N/A ms |
| `anytls` | **570.2 MB/s (480–705)** | N/A | N/A | **779.5 MB/s (693–975)** | N/A | N/A | 1.37 (1.08c) / 1.85 (1.47c) | N/A | 1.11 / N/A ms |
| `tuic` | **129.5 MB/s (114–134)** | N/A | N/A | **138.0 MB/s (126–144)** | N/A | N/A | 6.93 (0.95c) / 10.35 (1.41c) | N/A | 1.36 / N/A ms |
| `http` | **1276.9 MB/s (1220–2172)** | N/A | N/A | **2731.5 MB/s (1713–2759)** | N/A | N/A | 0.29 (0.72c) / 0.46 (1.13c) | N/A | 1.46 / N/A ms |
| `socks` | **1258.8 MB/s (1224–2134)** | N/A | N/A | **2716.1 MB/s (2326–2802)** | N/A | N/A | 0.37 (0.96c) / 0.46 (1.22c) | N/A | 1.54 / N/A ms |
