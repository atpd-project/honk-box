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
| `ss-aes256` | **552.1 MB/s (446–644)** | 300.8 MB/s (280–345) | +83.6% | **625.2 MB/s (614–671)** | 551.5 MB/s (535–566) | +13.4% | 2.12 (1.35c) / 2.56 (1.64c) | 3.27 (1.80c) / 2.47 (1.35c) | 2.07 / 1.96 ms |
| `ss-chacha20` | **489.8 MB/s (393–576)** | 269.5 MB/s (218–341) | +81.7% | **547.2 MB/s (528–566)** | 506.3 MB/s (488–535) | +8.1% | 2.52 (1.37c) / 2.83 (1.55c) | 3.54 (1.79c) / 2.56 (1.30c) | 2.13 / 1.94 ms |
| `ss-2022` | **665.3 MB/s (504–916)** | 482.1 MB/s (308–657) | +38.0% | **1230.2 MB/s (1130–1245)** | 1163.6 MB/s (1032–1174) | +5.7% | 0.85 (1.04c) / 1.66 (2.01c) | 1.34 (1.50c) / 1.12 (1.26c) | 1.77 / 1.96 ms |
| `vless-plain` | **1531.7 MB/s (958–1808)** | 602.3 MB/s (363–2193) | +154.3% | **2492.4 MB/s (2343–2677)** | 2329.6 MB/s (1798–2429) | +7.0% | 0.41 (1.04c) / 0.64 (1.60c) | 0.51 (1.14c) / 0.56 (1.25c) | 1.70 / 1.88 ms |
| `vless-tls-vision` | **492.3 MB/s (371–662)** | 360.1 MB/s (284–366) | +36.7% | **676.7 MB/s (664–686)** | 609.9 MB/s (597–641) | +11.0% | 1.88 (1.27c) / 1.93 (1.30c) | 2.98 (1.83c) / 1.98 (1.21c) | 4.99 / 3.14 ms |
| `trojan-tls` | **608.1 MB/s (563–698)** | 355.9 MB/s (307–394) | +70.9% | **747.2 MB/s (717–778)** | 636.3 MB/s (569–653) | +17.4% | 1.83 (1.37c) / 2.29 (1.72c) | 2.73 (1.69c) / 1.83 (1.13c) | 5.00 / 3.18 ms |
| `hysteria2` | **99.4 MB/s (96–100)** | 90.8 MB/s (85–96) | +9.6% | **107.2 MB/s (107–121)** | 87.0 MB/s (87–87) | +23.3% | 8.74 (0.96c) / 15.87 (1.74c) | 21.61 (1.88c) / 14.79 (1.29c) | 1.79 / 2.02 ms |
| `snell-v6` | **674.1 MB/s (564–776)** | 273.6 MB/s (230–294) | +146.4% | **1035.0 MB/s (973–1069)** | 482.2 MB/s (474–494) | +114.6% | 1.32 (1.36c) / 1.81 (1.86c) | 4.69 (2.27c) / 1.66 (0.80c) | 2.02 / 2.41 ms |
| `vmess` | **516.6 MB/s (425–590)** | 320.9 MB/s (251–367) | +61.0% | **591.7 MB/s (565–608)** | 535.3 MB/s (527–547) | +10.5% | 2.44 (1.44c) / 2.90 (1.71c) | 3.64 (1.95c) / 2.17 (1.16c) | 1.86 / 2.13 ms |
| `anytls` | **521.0 MB/s (201–620)** | 487.4 MB/s (390–498) | +6.9% | **729.2 MB/s (690–752)** | 853.6 MB/s (811–906) | -14.6% | 1.98 (1.43c) / 2.52 (1.82c) | 1.44 (1.24c) / 2.17 (1.87c) | 1.57 / 1.81 ms |
| `tuic` | **103.9 MB/s (102–107)** | 92.2 MB/s (88–97) | +12.7% | **108.3 MB/s (107–110)** | 86.7 MB/s (85–87) | +25.0% | 8.86 (0.96c) / 16.19 (1.76c) | 22.48 (1.94c) / 14.60 (1.26c) | 1.75 / 1.87 ms |
| `http` | **1268.9 MB/s (932–1710)** | 1202.4 MB/s (515–1982) | +5.5% | **2435.5 MB/s (2341–2531)** | 2123.4 MB/s (1942–2383) | +14.7% | 0.29 (0.71c) / 0.68 (1.67c) | 0.46 (1.00c) / 0.59 (1.26c) | 1.84 / 2.00 ms |
| `socks` | **1667.3 MB/s (1260–2086)** | 1614.0 MB/s (1156–2063) | +3.3% | **2654.5 MB/s (2266–2714)** | 2354.8 MB/s (1715–2433) | +12.7% | 0.39 (1.00c) / 0.44 (1.13c) | 0.54 (1.18c) / 0.54 (1.18c) | 1.84 / 1.96 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.80 / 0.79 ms | 2.07 / 1.96 ms | 12.24 / 23.99 ms |
| `ss-chacha20` | 0.79 / 0.79 ms | 2.13 / 1.94 ms | 12.14 / 20.76 ms |
| `ss-2022` | 0.69 / 0.94 ms | 1.77 / 1.96 ms | 11.77 / 17.03 ms |
| `vless-plain` | 0.69 / 0.77 ms | 1.70 / 1.88 ms | 11.50 / 2.04 ms |
| `vless-tls-vision` | 4.00 / 1.95 ms | 4.99 / 3.14 ms | 15.23 / 21.74 ms |
| `trojan-tls` | 4.01 / 2.07 ms | 5.00 / 3.18 ms | 15.41 / 27.86 ms |
| `hysteria2` | 0.46 / 0.53 ms | 1.79 / 2.02 ms | 11.89 / 25.08 ms |
| `snell-v6` | 0.75 / 0.85 ms | 2.02 / 2.41 ms | 12.19 / 16.98 ms |
| `vmess` | 0.72 / 0.83 ms | 1.86 / 2.13 ms | 12.38 / 16.22 ms |
| `anytls` | 0.43 / 0.56 ms | 1.57 / 1.81 ms | 1.91 / 24.98 ms |
| `tuic` | 0.49 / 0.49 ms | 1.75 / 1.87 ms | 11.87 / 18.33 ms |
| `http` | 0.88 / 1.01 ms | 1.84 / 2.00 ms | 11.96 / 24.05 ms |
| `socks` | 1.25 / 1.36 ms | 1.84 / 1.96 ms | 2.00 / 23.18 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **552.1 MB/s (446–644)** | 377.5 MB/s (261–416) | +46.2% | **625.2 MB/s (614–671)** | 296.6 MB/s (282–491) | +110.8% | 2.12 (1.35c) / 2.56 (1.64c) | 3.08 (1.02c) / 2.73 (0.91c) | 2.07 / 2.23 ms |
| `ss-chacha20` | **489.8 MB/s (393–576)** | 396.1 MB/s (351–520) | +23.6% | **547.2 MB/s (528–566)** | 400.4 MB/s (397–418) | +36.7% | 2.52 (1.37c) / 2.83 (1.55c) | 3.05 (1.23c) / 3.10 (1.25c) | 2.13 / 1.93 ms |
| `ss-2022` | **665.3 MB/s (504–916)** | 877.7 MB/s (480–1166) | -24.2% | **1230.2 MB/s (1130–1245)** | 1268.7 MB/s (1161–1288) | -3.0% | 0.85 (1.04c) / 1.66 (2.01c) | 1.17 (1.46c) / 1.37 (1.71c) | 1.77 / 1.82 ms |
| `vless-plain` | **1531.7 MB/s (958–1808)** | 1151.4 MB/s (405–1438) | +33.0% | **2492.4 MB/s (2343–2677)** | 1866.0 MB/s (1507–2389) | +33.6% | 0.41 (1.04c) / 0.64 (1.60c) | 0.34 (0.63c) / 0.90 (1.67c) | 1.70 / 1.72 ms |
| `vless-tls-vision` | **492.3 MB/s (371–662)** | 526.4 MB/s (348–640) | -6.5% | **676.7 MB/s (664–686)** | 709.7 MB/s (673–716) | -4.6% | 1.88 (1.27c) / 1.93 (1.30c) | 2.15 (1.50c) / 2.32 (1.62c) | 4.99 / 2.63 ms |
| `trojan-tls` | **608.1 MB/s (563–698)** | 663.2 MB/s (422–732) | -8.3% | **747.2 MB/s (717–778)** | 677.0 MB/s (649–708) | +10.4% | 1.83 (1.37c) / 2.29 (1.72c) | 2.22 (1.50c) / 2.29 (1.55c) | 5.00 / 2.60 ms |
| `hysteria2` | **99.4 MB/s (96–100)** | 72.3 MB/s (60–75) | +37.6% | **107.2 MB/s (107–121)** | 51.1 MB/s (47–52) | +109.6% | 8.74 (0.96c) / 15.87 (1.74c) | 30.32 (1.53c) / 25.90 (1.31c) | 1.79 / 1.75 ms |
| `snell-v6` | **674.1 MB/s (564–776)** | 625.3 MB/s (483–675) | +7.8% | **1035.0 MB/s (973–1069)** | 949.8 MB/s (862–977) | +9.0% | 1.32 (1.36c) / 1.81 (1.86c) | 1.69 (1.58c) / 1.69 (1.58c) | 2.02 / 2.16 ms |
| `vmess` | **516.6 MB/s (425–590)** | N/A | N/A | **591.7 MB/s (565–608)** | N/A | N/A | 2.44 (1.44c) / 2.90 (1.71c) | N/A | 1.86 / N/A ms |
| `anytls` | **521.0 MB/s (201–620)** | N/A | N/A | **729.2 MB/s (690–752)** | N/A | N/A | 1.98 (1.43c) / 2.52 (1.82c) | N/A | 1.57 / N/A ms |
| `tuic` | **103.9 MB/s (102–107)** | N/A | N/A | **108.3 MB/s (107–110)** | N/A | N/A | 8.86 (0.96c) / 16.19 (1.76c) | N/A | 1.75 / N/A ms |
| `http` | **1268.9 MB/s (932–1710)** | N/A | N/A | **2435.5 MB/s (2341–2531)** | N/A | N/A | 0.29 (0.71c) / 0.68 (1.67c) | N/A | 1.84 / N/A ms |
| `socks` | **1667.3 MB/s (1260–2086)** | N/A | N/A | **2654.5 MB/s (2266–2714)** | N/A | N/A | 0.39 (1.00c) / 0.44 (1.13c) | N/A | 1.84 / N/A ms |
