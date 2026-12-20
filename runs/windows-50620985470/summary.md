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
| `ss-aes256` | **597.2 MB/s (324–642)** | 351.6 MB/s (285–374) | +69.9% | **644.9 MB/s (613–674)** | 553.5 MB/s (518–571) | +16.5% | 2.44 (1.57c) / 2.34 (1.51c) | 3.25 (1.78c) / 2.05 (1.12c) | 1.78 / 1.92 ms |
| `ss-chacha20` | **464.2 MB/s (436–542)** | 289.1 MB/s (246–378) | +60.5% | **616.7 MB/s (581–632)** | 525.2 MB/s (503–534) | +17.4% | 2.73 (1.66c) / 2.76 (1.67c) | 3.39 (1.76c) / 2.29 (1.19c) | 1.82 / 2.11 ms |
| `ss-2022` | **724.6 MB/s (535–879)** | 493.4 MB/s (335–605) | +46.9% | **1115.3 MB/s (956–1159)** | 1032.5 MB/s (1002–1106) | +8.0% | 1.15 (1.25c) / 1.12 (1.22c) | 1.44 (1.50c) / 1.17 (1.22c) | 1.89 / 1.87 ms |
| `vless-plain` | **1312.9 MB/s (1020–1441)** | 1602.4 MB/s (1042–1997) | -18.1% | **2176.8 MB/s (1941–2327)** | 2092.5 MB/s (1894–2209) | +4.0% | 0.32 (0.69c) / 0.64 (1.37c) | 0.49 (1.01c) / 0.56 (1.16c) | 1.95 / 1.86 ms |
| `vless-tls-vision` | **470.5 MB/s (390–657)** | 379.4 MB/s (276–396) | +24.0% | **721.1 MB/s (675–729)** | 608.4 MB/s (580–656) | +18.5% | 1.73 (1.23c) / 1.90 (1.35c) | 3.08 (1.89c) / 1.69 (1.04c) | 5.05 / 3.10 ms |
| `trojan-tls` | **554.6 MB/s (430–593)** | 374.0 MB/s (309–418) | +48.3% | **763.9 MB/s (742–793)** | 633.9 MB/s (586–665) | +20.5% | 1.71 (1.30c) / 2.37 (1.81c) | 2.71 (1.70c) / 1.93 (1.21c) | 5.09 / 3.06 ms |
| `hysteria2` | **100.7 MB/s (99–107)** | 89.7 MB/s (89–92) | +12.3% | **107.2 MB/s (106–108)** | 86.6 MB/s (85–88) | +23.8% | 9.18 (0.98c) / 16.26 (1.74c) | 22.46 (1.95c) / 14.89 (1.29c) | 1.76 / 1.98 ms |
| `snell-v6` | **645.0 MB/s (569–836)** | 277.2 MB/s (196–296) | +132.7% | **1043.2 MB/s (815–1114)** | 482.3 MB/s (475–512) | +116.3% | 1.34 (1.34c) / 1.61 (1.60c) | 4.44 (2.16c) / 1.51 (0.74c) | 2.20 / 2.47 ms |
| `vmess` | **523.5 MB/s (367–574)** | 288.6 MB/s (254–313) | +81.4% | **604.1 MB/s (574–630)** | 524.6 MB/s (503–540) | +15.1% | 2.69 (1.61c) / 3.05 (1.83c) | 3.49 (1.82c) / 2.25 (1.17c) | 1.82 / 2.02 ms |
| `anytls` | **642.1 MB/s (451–662)** | 513.1 MB/s (492–522) | +25.1% | **718.3 MB/s (638–767)** | 884.2 MB/s (810–906) | -18.8% | 1.93 (1.37c) / 2.66 (1.89c) | 1.64 (1.42c) / 1.93 (1.67c) | 1.54 / 1.64 ms |
| `tuic` | **105.0 MB/s (103–108)** | 92.1 MB/s (91–95) | +14.0% | **107.5 MB/s (106–109)** | 87.1 MB/s (86–88) | +23.4% | 9.11 (0.98c) / 16.99 (1.82c) | 21.51 (1.87c) / 15.19 (1.32c) | 1.65 / 1.95 ms |
| `http` | **1867.0 MB/s (1448–2174)** | 1424.2 MB/s (661–1990) | +31.1% | **2499.2 MB/s (2207–2614)** | 1777.6 MB/s (1253–2551) | +40.6% | 0.41 (1.02c) / 0.56 (1.38c) | 0.46 (0.83c) / 0.56 (1.01c) | 1.74 / 2.92 ms |
| `socks` | **1651.3 MB/s (903–2049)** | 1820.5 MB/s (572–2288) | -9.3% | **2404.1 MB/s (1924–2676)** | 2065.6 MB/s (1632–2342) | +16.4% | 0.37 (0.86c) / 0.61 (1.44c) | 0.49 (0.98c) / 0.54 (1.08c) | 1.72 / 1.84 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.69 / 0.77 ms | 1.78 / 1.92 ms | 11.96 / 13.94 ms |
| `ss-chacha20` | 0.70 / 0.87 ms | 1.82 / 2.11 ms | 11.91 / 14.99 ms |
| `ss-2022` | 0.75 / 0.86 ms | 1.89 / 1.87 ms | 12.29 / 16.23 ms |
| `vless-plain` | 0.75 / 0.78 ms | 1.95 / 1.86 ms | 12.16 / 18.58 ms |
| `vless-tls-vision` | 4.07 / 1.96 ms | 5.05 / 3.10 ms | 15.04 / 20.32 ms |
| `trojan-tls` | 4.11 / 1.97 ms | 5.09 / 3.06 ms | 16.27 / 13.62 ms |
| `hysteria2` | 0.44 / 0.52 ms | 1.76 / 1.98 ms | 11.86 / 16.03 ms |
| `snell-v6` | 0.78 / 0.88 ms | 2.20 / 2.47 ms | 12.82 / 20.37 ms |
| `vmess` | 0.70 / 0.76 ms | 1.82 / 2.02 ms | 12.16 / 15.93 ms |
| `anytls` | 0.42 / 0.50 ms | 1.54 / 1.64 ms | 1.86 / 17.97 ms |
| `tuic` | 0.46 / 0.55 ms | 1.65 / 1.95 ms | 11.90 / 22.45 ms |
| `http` | 0.81 / 1.45 ms | 1.74 / 2.92 ms | 11.98 / 22.36 ms |
| `socks` | 1.16 / 1.26 ms | 1.72 / 1.84 ms | 12.18 / 1.94 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **597.2 MB/s (324–642)** | 617.4 MB/s (425–683) | -3.3% | **644.9 MB/s (613–674)** | 620.8 MB/s (603–664) | +3.9% | 2.44 (1.57c) / 2.34 (1.51c) | 2.22 (1.39c) / 2.39 (1.50c) | 1.78 / 1.98 ms |
| `ss-chacha20` | **464.2 MB/s (436–542)** | 483.1 MB/s (357–538) | -3.9% | **616.7 MB/s (581–632)** | 579.8 MB/s (548–596) | +6.4% | 2.73 (1.66c) / 2.76 (1.67c) | 2.78 (1.61c) / 2.44 (1.41c) | 1.82 / 1.74 ms |
| `ss-2022` | **724.6 MB/s (535–879)** | 646.0 MB/s (494–767) | +12.2% | **1115.3 MB/s (956–1159)** | 1290.1 MB/s (1169–1337) | -13.5% | 1.15 (1.25c) / 1.12 (1.22c) | 1.07 (1.37c) / 1.15 (1.46c) | 1.89 / 1.74 ms |
| `vless-plain` | **1312.9 MB/s (1020–1441)** | 619.1 MB/s (472–1129) | +112.1% | **2176.8 MB/s (1941–2327)** | 1922.3 MB/s (1700–2438) | +13.2% | 0.32 (0.69c) / 0.64 (1.37c) | 0.44 (0.86c) / 0.56 (1.10c) | 1.95 / 1.67 ms |
| `vless-tls-vision` | **470.5 MB/s (390–657)** | 474.1 MB/s (256–682) | -0.8% | **721.1 MB/s (675–729)** | 721.5 MB/s (669–732) | -0.1% | 1.73 (1.23c) / 1.90 (1.35c) | 2.15 (1.51c) / 2.20 (1.55c) | 5.05 / 2.63 ms |
| `trojan-tls` | **554.6 MB/s (430–593)** | 506.0 MB/s (427–757) | +9.6% | **763.9 MB/s (742–793)** | 719.0 MB/s (665–741) | +6.2% | 1.71 (1.30c) / 2.37 (1.81c) | 2.37 (1.69c) / 2.25 (1.60c) | 5.09 / 2.56 ms |
| `hysteria2` | **100.7 MB/s (99–107)** | 64.6 MB/s (62–71) | +55.9% | **107.2 MB/s (106–108)** | 50.9 MB/s (50–51) | +110.4% | 9.18 (0.98c) / 16.26 (1.74c) | 30.74 (1.56c) / 24.88 (1.26c) | 1.76 / 1.75 ms |
| `snell-v6` | **645.0 MB/s (569–836)** | 542.0 MB/s (505–666) | +19.0% | **1043.2 MB/s (815–1114)** | 928.9 MB/s (813–990) | +12.3% | 1.34 (1.34c) / 1.61 (1.60c) | 1.56 (1.41c) / 1.76 (1.58c) | 2.20 / 2.07 ms |
| `vmess` | **523.5 MB/s (367–574)** | N/A | N/A | **604.1 MB/s (574–630)** | N/A | N/A | 2.69 (1.61c) / 3.05 (1.83c) | N/A | 1.82 / N/A ms |
| `anytls` | **642.1 MB/s (451–662)** | N/A | N/A | **718.3 MB/s (638–767)** | N/A | N/A | 1.93 (1.37c) / 2.66 (1.89c) | N/A | 1.54 / N/A ms |
| `tuic` | **105.0 MB/s (103–108)** | N/A | N/A | **107.5 MB/s (106–109)** | N/A | N/A | 9.11 (0.98c) / 16.99 (1.82c) | N/A | 1.65 / N/A ms |
| `http` | **1867.0 MB/s (1448–2174)** | N/A | N/A | **2499.2 MB/s (2207–2614)** | N/A | N/A | 0.41 (1.02c) / 0.56 (1.38c) | N/A | 1.74 / N/A ms |
| `socks` | **1651.3 MB/s (903–2049)** | N/A | N/A | **2404.1 MB/s (1924–2676)** | N/A | N/A | 0.37 (0.86c) / 0.61 (1.44c) | N/A | 1.72 / N/A ms |
