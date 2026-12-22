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
| `ss-aes256` | **615.0 MB/s (499–654)** | 327.3 MB/s (302–359) | +87.9% | **921.6 MB/s (855–957)** | 547.4 MB/s (533–580) | +68.4% | 1.05 (0.95c) / 1.81 (1.64c) | 3.32 (1.84c) / 2.12 (1.18c) | 1.74 / 1.93 ms |
| `ss-chacha20` | **566.8 MB/s (489–678)** | 343.5 MB/s (301–353) | +65.0% | **742.2 MB/s (713–755)** | 507.9 MB/s (495–517) | +46.1% | 1.34 (0.99c) / 1.85 (1.37c) | 3.47 (1.76c) / 2.17 (1.10c) | 1.75 / 1.99 ms |
| `ss-2022` | **840.4 MB/s (620–928)** | 515.9 MB/s (421–666) | +62.9% | **1330.3 MB/s (1117–1364)** | 1103.8 MB/s (973–1232) | +20.5% | 0.68 (0.88c) / 1.12 (1.45c) | 1.44 (1.59c) / 1.05 (1.16c) | 1.67 / 1.87 ms |
| `vless-plain` | **1951.3 MB/s (1092–2424)** | 905.3 MB/s (531–1701) | +115.5% | **2303.7 MB/s (2292–2688)** | 2003.0 MB/s (1768–2538) | +15.0% | 0.37 (0.89c) / 0.76 (1.83c) | 0.61 (1.24c) / 0.59 (1.19c) | 1.70 / 1.88 ms |
| `vless-tls-vision` | **561.3 MB/s (359–660)** | 369.6 MB/s (281–389) | +51.9% | **739.2 MB/s (701–769)** | 635.1 MB/s (576–646) | +16.4% ⚠️ | 1.37 (1.00c) / 1.44 (1.06c) | 2.81 (1.73c) / 1.98 (1.22c) | 4.96 / 3.06 ms |
| `trojan-tls` | **483.0 MB/s (354–547)** | 390.8 MB/s (357–400) | +23.6% | **858.1 MB/s (825–902)** | 651.8 MB/s (615–661) | +31.7% | 1.17 (1.01c) / 1.90 (1.63c) | 2.56 (1.65c) / 2.37 (1.52c) | 5.62 / 3.06 ms |
| `hysteria2` | **118.2 MB/s (115–125)** | 92.1 MB/s (86–96) | +28.4% | **118.3 MB/s (109–128)** | 88.3 MB/s (87–89) | +33.9% | 8.30 (0.97c) / 14.87 (1.74c) | 22.29 (1.97c) / 14.23 (1.26c) | 1.78 / 1.99 ms |
| `snell-v6` | **767.0 MB/s (641–852)** | 289.5 MB/s (195–334) | +164.9% | **949.0 MB/s (932–993)** | 497.2 MB/s (487–508) | +90.9% ⚠️ | 1.02 (0.99c) / 1.47 (1.41c) | 4.88 (2.43c) / 1.61 (0.80c) | 2.02 / 2.41 ms |
| `vmess` | **504.8 MB/s (396–560)** | 240.7 MB/s (216–341) | +109.8% | **872.1 MB/s (812–877)** | 536.5 MB/s (505–546) | +62.6% | 1.15 (0.99c) / 1.76 (1.51c) | 3.44 (1.81c) / 2.10 (1.10c) | 1.80 / 2.00 ms |
| `anytls` | **619.5 MB/s (570–702)** | 503.5 MB/s (422–519) | +23.0% | **951.0 MB/s (790–997)** | 879.0 MB/s (819–916) | +8.2% | 1.02 (0.95c) / 2.00 (1.86c) | 1.47 (1.28c) / 2.25 (1.96c) | 1.56 / 1.69 ms |
| `tuic` | **106.4 MB/s (103–108)** | 93.9 MB/s (87–95) | +13.3% | **110.5 MB/s (107–111)** | 88.7 MB/s (88–90) | +24.6% | 8.81 (0.97c) / 16.45 (1.81c) | 21.68 (1.93c) / 14.23 (1.26c) | 1.66 / 1.96 ms |
| `http` | **2187.4 MB/s (952–2347)** | 1119.2 MB/s (515–1452) | +95.4% | **2501.8 MB/s (2322–2793)** | 2068.3 MB/s (1440–2520) | +21.0% | 0.32 (0.80c) / 0.41 (1.05c) | 0.41 (0.84c) / 0.64 (1.29c) | 1.69 / 1.82 ms |
| `socks` | **2312.2 MB/s (1772–2421)** | 1973.9 MB/s (1534–2058) | +17.1% | **2581.2 MB/s (2534–2631)** | 2366.0 MB/s (1908–2528) | +9.1% | 0.34 (0.88c) / 0.76 (1.96c) | 0.51 (1.15c) / 0.54 (1.20c) | 1.75 / 1.84 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.68 / 0.78 ms | 1.74 / 1.93 ms | 11.98 / 26.90 ms |
| `ss-chacha20` | 0.69 / 0.77 ms | 1.75 / 1.99 ms | 11.66 / 17.26 ms |
| `ss-2022` | 0.65 / 0.85 ms | 1.67 / 1.87 ms | 2.29 / 18.39 ms |
| `vless-plain` | 0.67 / 0.79 ms | 1.70 / 1.88 ms | 12.03 / 13.89 ms |
| `vless-tls-vision` | 4.02 / 1.94 ms | 4.96 / 3.06 ms | 15.40 / 13.28 ms |
| `trojan-tls` | 4.59 / 1.96 ms | 5.62 / 3.06 ms | 15.53 / 3.72 ms |
| `hysteria2` | 0.44 / 0.53 ms | 1.78 / 1.99 ms | 12.26 / 24.35 ms |
| `snell-v6` | 0.73 / 0.82 ms | 2.02 / 2.41 ms | 12.38 / 17.99 ms |
| `vmess` | 0.68 / 0.77 ms | 1.80 / 2.00 ms | 11.51 / 20.37 ms |
| `anytls` | 0.41 / 0.52 ms | 1.56 / 1.69 ms | 1.85 / 26.54 ms |
| `tuic` | 0.46 / 0.52 ms | 1.66 / 1.96 ms | 11.89 / 22.07 ms |
| `http` | 0.82 / 0.92 ms | 1.69 / 1.82 ms | 1.80 / 2.04 ms |
| `socks` | 1.18 / 1.25 ms | 1.75 / 1.84 ms | 12.38 / 1.98 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **615.0 MB/s (499–654)** | 671.2 MB/s (524–736) | -8.4% | **921.6 MB/s (855–957)** | 655.4 MB/s (582–671) | +40.6% | 1.05 (0.95c) / 1.81 (1.64c) | 2.34 (1.50c) / 2.03 (1.30c) | 1.74 / 1.96 ms |
| `ss-chacha20` | **566.8 MB/s (489–678)** | 496.7 MB/s (333–545) | +14.1% | **742.2 MB/s (713–755)** | 580.5 MB/s (531–597) | +27.9% | 1.34 (0.99c) / 1.85 (1.37c) | 2.69 (1.52c) / 2.66 (1.51c) | 1.75 / 1.90 ms |
| `ss-2022` | **840.4 MB/s (620–928)** | 847.8 MB/s (580–1038) | -0.9% | **1330.3 MB/s (1117–1364)** | 1302.5 MB/s (1141–1318) | +2.1% | 0.68 (0.88c) / 1.12 (1.45c) | 1.15 (1.43c) / 1.20 (1.49c) | 1.67 / 1.86 ms |
| `vless-plain` | **1951.3 MB/s (1092–2424)** | 624.5 MB/s (529–681) | +212.4% | **2303.7 MB/s (2292–2688)** | 1987.7 MB/s (1811–2384) | +15.9% | 0.37 (0.89c) / 0.76 (1.83c) | 0.44 (0.89c) / 0.61 (1.24c) | 1.70 / 1.71 ms |
| `vless-tls-vision` | **561.3 MB/s (359–660)** | 599.2 MB/s (416–811) | -6.3% | **739.2 MB/s (701–769)** | 694.0 MB/s (675–725) | +6.5% ⚠️ | 1.37 (1.00c) / 1.44 (1.06c) | 1.98 (1.38c) / 2.78 (1.94c) | 4.96 / 2.76 ms |
| `trojan-tls` | **483.0 MB/s (354–547)** | 671.5 MB/s (331–738) | -28.1% | **858.1 MB/s (825–902)** | 728.0 MB/s (632–740) | +17.9% | 1.17 (1.01c) / 1.90 (1.63c) | 2.10 (1.47c) / 2.34 (1.64c) | 5.62 / 3.20 ms |
| `hysteria2` | **118.2 MB/s (115–125)** | 56.6 MB/s (40–67) | +108.8% | **118.3 MB/s (109–128)** | 51.0 MB/s (46–52) | +132.0% | 8.30 (0.97c) / 14.87 (1.74c) | 28.12 (1.41c) / 25.32 (1.27c) | 1.78 / 1.78 ms |
| `snell-v6` | **767.0 MB/s (641–852)** | 661.5 MB/s (527–701) | +16.0% | **949.0 MB/s (932–993)** | 936.0 MB/s (896–964) | +1.4% ⚠️ | 1.02 (0.99c) / 1.47 (1.41c) | 1.73 (1.62c) / 1.76 (1.65c) | 2.02 / 2.11 ms |
| `vmess` | **504.8 MB/s (396–560)** | N/A | N/A | **872.1 MB/s (812–877)** | N/A | N/A | 1.15 (0.99c) / 1.76 (1.51c) | N/A | 1.80 / N/A ms |
| `anytls` | **619.5 MB/s (570–702)** | N/A | N/A | **951.0 MB/s (790–997)** | N/A | N/A | 1.02 (0.95c) / 2.00 (1.86c) | N/A | 1.56 / N/A ms |
| `tuic` | **106.4 MB/s (103–108)** | N/A | N/A | **110.5 MB/s (107–111)** | N/A | N/A | 8.81 (0.97c) / 16.45 (1.81c) | N/A | 1.66 / N/A ms |
| `http` | **2187.4 MB/s (952–2347)** | N/A | N/A | **2501.8 MB/s (2322–2793)** | N/A | N/A | 0.32 (0.80c) / 0.41 (1.05c) | N/A | 1.69 / N/A ms |
| `socks` | **2312.2 MB/s (1772–2421)** | N/A | N/A | **2581.2 MB/s (2534–2631)** | N/A | N/A | 0.34 (0.88c) / 0.76 (1.96c) | N/A | 1.75 / N/A ms |
