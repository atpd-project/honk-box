## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **473.6 MB/s (277–486)** | 338.4 MB/s (300–366) | +40.0% | **445.3 MB/s (384–466)** | 538.5 MB/s (526–552) | -17.3% ⚠️ | 2.44 (1.03c) / 2.83 (1.20c) | 3.73 (2.02c) / 1.78 (0.96c) | 2.10 / 2.13 ms |
| `ss-chacha20` | **424.8 MB/s (330–435)** | 296.0 MB/s (276–319) | +43.5% | **363.4 MB/s (354–390)** | 521.1 MB/s (482–533) | -30.3% | 3.05 (1.12c) / 2.95 (1.09c) | 3.44 (1.76c) / 2.17 (1.11c) | 2.24 / 2.22 ms |
| `ss-2022` | **565.1 MB/s (466–591)** | 460.7 MB/s (356–799) | +22.7% | **704.8 MB/s (673–787)** | 1016.3 MB/s (823–1211) | -30.6% ⚠️ | 1.37 (0.97c) / 1.49 (1.05c) | 1.10 (1.10c) / 1.64 (1.64c) | 2.35 / 1.96 ms |
| `vless-plain` | **1049.5 MB/s (841–1195)** | 1008.9 MB/s (718–2211) | +4.0% | **1503.8 MB/s (1244–1584)** | 1963.6 MB/s (1691–2180) | -23.4% | 0.39 (0.57c) / 0.39 (0.57c) | 0.46 (0.89c) / 0.59 (1.13c) | 2.04 / 1.87 ms |
| `vless-tls-vision` | **269.0 MB/s (230–288)** | 334.8 MB/s (274–394) | -19.7% | **382.0 MB/s (374–390)** | 626.1 MB/s (560–651) | -39.0% ⚠️ | 2.61 (1.00c) / 2.37 (0.90c) | 2.71 (1.66c) / 2.10 (1.29c) | 7.13 / 3.67 ms |
| `trojan-tls` | **356.9 MB/s (254–358)** | 357.9 MB/s (305–381) | -0.3% | **462.2 MB/s (441–529)** | 603.5 MB/s (573–658) | -23.4% ⚠️ | 2.15 (1.01c) / 2.32 (1.09c) | 2.73 (1.68c) / 1.95 (1.20c) | 6.31 / 3.21 ms |
| `hysteria2` | **82.7 MB/s (51–87)** | 94.4 MB/s (90–101) | -12.4% | **89.1 MB/s (60–96)** | 88.4 MB/s (88–90) | +0.9% ⚠️ | 11.21 (0.92c) / 13.87 (1.14c) | 21.58 (1.91c) / 14.57 (1.29c) | 2.36 / 1.96 ms |
| `snell-v6` | **588.8 MB/s (480–635)** | 294.7 MB/s (290–328) | +99.8% | **811.6 MB/s (666–848)** | 487.4 MB/s (456–503) | +66.5% | 1.22 (0.95c) / 1.88 (1.47c) | 4.25 (2.03c) / 1.73 (0.83c) | 2.47 / 2.48 ms |
| `vmess` | **407.3 MB/s (382–475)** | 328.6 MB/s (192–343) | +24.0% | **400.2 MB/s (369–443)** | 531.7 MB/s (486–558) | -24.7% | 3.20 (1.30c) / 2.47 (1.00c) | 3.22 (1.69c) / 2.29 (1.20c) | 2.56 / 2.19 ms |
| `anytls` | **408.5 MB/s (330–430)** | 508.0 MB/s (427–520) | -19.6% | **511.8 MB/s (463–521)** | 906.5 MB/s (799–929) | -43.5% | 2.08 (1.03c) / 2.73 (1.36c) | 1.56 (1.36c) / 1.88 (1.63c) | 1.81 / 1.89 ms |
| `tuic` | **107.1 MB/s (103–114)** | 91.6 MB/s (86–98) | +17.0% | **111.7 MB/s (111–114)** | 88.3 MB/s (88–88) | +26.5% | 8.72 (0.98c) / 16.31 (1.83c) | 21.73 (1.91c) / 14.65 (1.29c) | 1.81 / 1.94 ms |
| `http` | **1842.4 MB/s (1719–2051)** | 1827.0 MB/s (1089–2229) | +0.8% | **2397.7 MB/s (1983–2528)** | 2058.9 MB/s (1818–2404) | +16.5% | 0.37 (0.84c) / 0.64 (1.45c) | 0.61 (1.27c) / 0.41 (0.86c) | 1.76 / 1.88 ms |
| `socks` | **1238.1 MB/s (962–2315)** | 1408.3 MB/s (776–1822) | -12.1% | **2445.7 MB/s (2167–2673)** | 2152.4 MB/s (2067–2499) | +13.6% | 0.39 (0.95c) / 0.64 (1.54c) | 0.56 (1.26c) / 0.61 (1.37c) | 1.80 / 1.98 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.80 / 0.85 ms | 2.10 / 2.13 ms | 12.97 / 16.53 ms |
| `ss-chacha20` | 0.89 / 0.90 ms | 2.24 / 2.22 ms | 13.07 / 23.20 ms |
| `ss-2022` | 0.82 / 0.89 ms | 2.35 / 1.96 ms | 12.78 / 22.40 ms |
| `vless-plain` | 0.75 / 0.79 ms | 2.04 / 1.87 ms | 2.24 / 15.86 ms |
| `vless-tls-vision` | 5.88 / 2.30 ms | 7.13 / 3.67 ms | 17.69 / 25.30 ms |
| `trojan-tls` | 5.18 / 2.05 ms | 6.31 / 3.21 ms | 16.88 / 17.85 ms |
| `hysteria2` | 0.56 / 0.53 ms | 2.36 / 1.96 ms | 12.95 / 20.22 ms |
| `snell-v6` | 0.86 / 0.89 ms | 2.47 / 2.48 ms | 13.15 / 15.82 ms |
| `vmess` | 0.91 / 0.82 ms | 2.56 / 2.19 ms | 13.24 / 21.03 ms |
| `anytls` | 0.53 / 0.60 ms | 1.81 / 1.89 ms | 12.38 / 19.99 ms |
| `tuic` | 0.50 / 0.53 ms | 1.81 / 1.94 ms | 12.28 / 16.35 ms |
| `http` | 0.86 / 0.94 ms | 1.76 / 1.88 ms | 12.31 / 2.04 ms |
| `socks` | 1.19 / 1.36 ms | 1.80 / 1.98 ms | 12.29 / 23.12 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **473.6 MB/s (277–486)** | 638.8 MB/s (482–694) | -25.8% | **445.3 MB/s (384–466)** | 678.6 MB/s (628–690) | -34.4% ⚠️ | 2.44 (1.03c) / 2.83 (1.20c) | 2.34 (1.56c) / 2.49 (1.66c) | 2.10 / 1.86 ms |
| `ss-chacha20` | **424.8 MB/s (330–435)** | 449.9 MB/s (346–548) | -5.6% | **363.4 MB/s (354–390)** | 618.4 MB/s (584–623) | -41.2% ⚠️ | 3.05 (1.12c) / 2.95 (1.09c) | 2.59 (1.57c) / 2.95 (1.79c) | 2.24 / 1.88 ms |
| `ss-2022` | **565.1 MB/s (466–591)** | 753.4 MB/s (383–809) | -25.0% | **704.8 MB/s (673–787)** | 1296.3 MB/s (1137–1302) | -45.6% ⚠️ | 1.37 (0.97c) / 1.49 (1.05c) | 1.07 (1.35c) / 1.44 (1.81c) | 2.35 / 1.98 ms |
| `vless-plain` | **1049.5 MB/s (841–1195)** | 719.1 MB/s (550–1049) | +45.9% | **1503.8 MB/s (1244–1584)** | 2332.2 MB/s (1771–2438) | -35.5% ⚠️ | 0.39 (0.57c) / 0.39 (0.57c) | 0.61 (1.33c) / 0.56 (1.22c) | 2.04 / 1.74 ms |
| `vless-tls-vision` | **269.0 MB/s (230–288)** | 409.2 MB/s (265–637) | -34.3% | **382.0 MB/s (374–390)** | 689.1 MB/s (663–728) | -44.6% ⚠️ | 2.61 (1.00c) / 2.37 (0.90c) | 2.15 (1.50c) / 2.44 (1.70c) | 7.13 / 2.87 ms |
| `trojan-tls` | **356.9 MB/s (254–358)** | 546.3 MB/s (531–680) | -34.7% | **462.2 MB/s (441–529)** | 725.0 MB/s (665–734) | -36.2% ⚠️ | 2.15 (1.01c) / 2.32 (1.09c) | 2.17 (1.53c) / 2.25 (1.58c) | 6.31 / 8.02 ms |
| `hysteria2` | **82.7 MB/s (51–87)** | 66.6 MB/s (61–77) | +24.2% | **89.1 MB/s (60–96)** | 52.0 MB/s (49–53) | +71.5% ⚠️ | 11.21 (0.92c) / 13.87 (1.14c) | 28.81 (1.48c) / 26.25 (1.35c) | 2.36 / 1.85 ms |
| `snell-v6` | **588.8 MB/s (480–635)** | 528.0 MB/s (317–674) | +11.5% | **811.6 MB/s (666–848)** | 960.0 MB/s (862–977) | -15.5% ⚠️ | 1.22 (0.95c) / 1.88 (1.47c) | 1.61 (1.52c) / 1.95 (1.84c) | 2.47 / 2.26 ms |
| `vmess` | **407.3 MB/s (382–475)** | N/A | N/A | **400.2 MB/s (369–443)** | N/A | N/A | 3.20 (1.30c) / 2.47 (1.00c) | N/A | 2.56 / N/A ms |
| `anytls` | **408.5 MB/s (330–430)** | N/A | N/A | **511.8 MB/s (463–521)** | N/A | N/A | 2.08 (1.03c) / 2.73 (1.36c) | N/A | 1.81 / N/A ms |
| `tuic` | **107.1 MB/s (103–114)** | N/A | N/A | **111.7 MB/s (111–114)** | N/A | N/A | 8.72 (0.98c) / 16.31 (1.83c) | N/A | 1.81 / N/A ms |
| `http` | **1842.4 MB/s (1719–2051)** | N/A | N/A | **2397.7 MB/s (1983–2528)** | N/A | N/A | 0.37 (0.84c) / 0.64 (1.45c) | N/A | 1.76 / N/A ms |
| `socks` | **1238.1 MB/s (962–2315)** | N/A | N/A | **2445.7 MB/s (2167–2673)** | N/A | N/A | 0.39 (0.95c) / 0.64 (1.54c) | N/A | 1.80 / N/A ms |
