## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.14 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **806.5 MB/s (671–889)** | 466.4 MB/s (351–518) | +72.9% | **944.9 MB/s (891–966)** | 812.0 MB/s (725–833) | +16.4% | 1.69 (1.58c) / 1.51 (1.42c) | 2.22 (1.76c) / 1.39 (1.10c) | 1.26 / 1.50 ms |
| `ss-chacha20` | **675.6 MB/s (614–763)** | 337.8 MB/s (300–442) | +100.0% | **854.5 MB/s (797–886)** | 738.9 MB/s (735–754) | +15.6% | 1.81 (1.53c) / 2.08 (1.75c) | 2.44 (1.82c) / 1.78 (1.33c) | 1.27 / 6.52 ms |
| `ss-2022` | **1201.0 MB/s (666–1322)** | 485.2 MB/s (409–929) | +147.5% | **1702.1 MB/s (1347–1712)** | 1574.2 MB/s (1293–1642) | +8.1% | 0.71 (1.14c) / 1.15 (1.85c) | 0.85 (1.27c) / 1.02 (1.53c) | 1.25 / 1.45 ms |
| `vless-plain` | **1505.4 MB/s (1143–1903)** | 1130.4 MB/s (722–1596) | +33.2% | **3356.6 MB/s (3259–3521)** | 2742.8 MB/s (1481–3170) | +22.4% ⚠️ | 0.34 (1.16c) / 0.49 (1.65c) | 0.44 (1.06c) / 0.39 (0.94c) | 1.30 / 1.41 ms |
| `vless-tls-vision` | **545.0 MB/s (472–679)** | 523.7 MB/s (395–533) | +4.1% | **914.6 MB/s (876–964)** | 866.5 MB/s (805–935) | +5.6% | 1.37 (1.25c) / 1.54 (1.41c) | 1.93 (1.68c) / 1.32 (1.15c) | 4.60 / 2.41 ms |
| `trojan-tls` | **680.5 MB/s (645–891)** | 533.8 MB/s (463–552) | +27.5% | **1059.6 MB/s (984–1096)** | 874.9 MB/s (859–917) | +21.1% | 1.42 (1.48c) / 1.59 (1.65c) | 1.73 (1.52c) / 1.49 (1.31c) | 3.62 / 2.32 ms |
| `hysteria2` | **110.0 MB/s (106–112)** | 66.7 MB/s (62–81) | +65.1% | **154.1 MB/s (149–156)** | 133.7 MB/s (131–135) | +15.2% | 6.15 (0.94c) / 10.47 (1.61c) | 14.06 (1.87c) / 9.72 (1.29c) | 1.23 / 1.47 ms |
| `snell-v6` | **814.8 MB/s (651–982)** | 344.4 MB/s (288–475) | +136.6% | **1501.5 MB/s (1355–1549)** | 716.6 MB/s (694–745) | +109.5% | 0.83 (1.23c) / 1.25 (1.84c) | 3.00 (2.15c) / 1.37 (0.98c) | 1.51 / 1.68 ms |
| `vmess` | **560.5 MB/s (466–671)** | 306.1 MB/s (141–376) | +83.1% | **812.9 MB/s (774–888)** | 786.8 MB/s (761–827) | +3.3% | 1.85 (1.53c) / 1.71 (1.41c) | 2.27 (1.79c) / 1.69 (1.32c) | 1.42 / 1.50 ms |
| `anytls` | **666.5 MB/s (491–826)** | 719.2 MB/s (574–727) | -7.3% | **1065.9 MB/s (967–1083)** | 1164.8 MB/s (1117–1226) | -8.5% | 1.27 (1.32c) / 1.90 (1.98c) | 0.93 (1.09c) / 1.44 (1.69c) | 1.11 / 1.19 ms |
| `tuic` | **114.0 MB/s (107–116)** | 67.6 MB/s (59–72) | +68.8% | **158.0 MB/s (156–159)** | 132.7 MB/s (131–135) | +19.1% | 5.96 (0.94c) / 11.89 (1.88c) | 14.28 (1.90c) / 9.60 (1.27c) | 1.21 / 1.36 ms |
| `http` | **2062.8 MB/s (1111–3100)** | 2986.3 MB/s (785–3223) | -30.9% | **3456.4 MB/s (3327–3648)** | 3091.4 MB/s (1779–3269) | +11.8% | 0.34 (1.18c) / 0.29 (1.01c) | 0.37 (0.94c) / 0.51 (1.32c) | 1.21 / 1.36 ms |
| `socks` | **1496.0 MB/s (970–3295)** | 1399.0 MB/s (720–2147) | +6.9% | **3436.3 MB/s (2924–3553)** | 2661.7 MB/s (2323–3324) | +29.1% ⚠️ | 0.29 (0.98c) / 0.49 (1.63c) | 0.32 (0.87c) / 0.39 (1.07c) | 1.24 / 1.34 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.49 / 0.61 ms | 1.26 / 1.50 ms | 1.33 / 25.81 ms |
| `ss-chacha20` | 0.48 / 5.65 ms | 1.27 / 6.52 ms | 1.33 / 16.02 ms |
| `ss-2022` | 0.50 / 0.67 ms | 1.25 / 1.45 ms | 11.75 / 25.64 ms |
| `vless-plain` | 0.51 / 0.61 ms | 1.30 / 1.41 ms | 1.60 / 16.33 ms |
| `vless-tls-vision` | 3.80 / 1.58 ms | 4.60 / 2.41 ms | 15.47 / 24.91 ms |
| `trojan-tls` | 2.93 / 1.51 ms | 3.62 / 2.32 ms | 3.73 / 2.86 ms |
| `hysteria2` | 0.30 / 0.41 ms | 1.23 / 1.47 ms | 1.31 / 26.54 ms |
| `snell-v6` | 0.55 / 0.57 ms | 1.51 / 1.68 ms | 12.14 / 1.79 ms |
| `vmess` | 0.55 / 0.58 ms | 1.42 / 1.50 ms | 11.53 / 15.89 ms |
| `anytls` | 0.29 / 0.35 ms | 1.11 / 1.19 ms | 11.73 / 21.20 ms |
| `tuic` | 0.31 / 0.36 ms | 1.21 / 1.36 ms | 11.53 / 16.26 ms |
| `http` | 0.57 / 0.69 ms | 1.21 / 1.36 ms | 1.35 / 13.64 ms |
| `socks` | 0.81 / 0.92 ms | 1.24 / 1.34 ms | 1.30 / 16.11 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **806.5 MB/s (671–889)** | 569.7 MB/s (532–829) | +41.6% | **944.9 MB/s (891–966)** | 977.2 MB/s (877–986) | -3.3% | 1.69 (1.58c) / 1.51 (1.42c) | 1.54 (1.46c) / 1.73 (1.64c) | 1.26 / 1.27 ms |
| `ss-chacha20` | **675.6 MB/s (614–763)** | 776.8 MB/s (552–791) | -13.0% | **854.5 MB/s (797–886)** | 846.0 MB/s (799–861) | +1.0% | 1.81 (1.53c) / 2.08 (1.75c) | 1.56 (1.30c) / 2.17 (1.81c) | 1.27 / 1.26 ms |
| `ss-2022` | **1201.0 MB/s (666–1322)** | 900.2 MB/s (401–1447) | +33.4% | **1702.1 MB/s (1347–1712)** | 1619.6 MB/s (1508–1703) | +5.1% | 0.71 (1.14c) / 1.15 (1.85c) | 1.07 (1.73c) / 0.98 (1.57c) | 1.25 / 1.27 ms |
| `vless-plain` | **1505.4 MB/s (1143–1903)** | 779.0 MB/s (660–1513) | +93.2% | **3356.6 MB/s (3259–3521)** | 2216.6 MB/s (1906–3206) | +51.4% | 0.34 (1.16c) / 0.49 (1.65c) | 0.51 (1.16c) / 0.49 (1.10c) | 1.30 / 1.43 ms |
| `vless-tls-vision` | **545.0 MB/s (472–679)** | 630.5 MB/s (262–900) | -13.6% | **914.6 MB/s (876–964)** | 945.0 MB/s (869–1021) | -3.2% | 1.37 (1.25c) / 1.54 (1.41c) | 1.90 (1.81c) / 1.25 (1.18c) | 4.60 / 2.24 ms |
| `trojan-tls` | **680.5 MB/s (645–891)** | 704.4 MB/s (362–843) | -3.4% | **1059.6 MB/s (984–1096)** | 966.9 MB/s (936–1039) | +9.6% | 1.42 (1.48c) / 1.59 (1.65c) | 1.44 (1.40c) / 1.39 (1.35c) | 3.62 / 1.96 ms |
| `hysteria2` | **110.0 MB/s (106–112)** | 88.8 MB/s (83–96) | +23.9% | **154.1 MB/s (149–156)** | 76.0 MB/s (74–78) | +102.8% | 6.15 (0.94c) / 10.47 (1.61c) | 17.85 (1.35c) / 16.70 (1.27c) | 1.23 / 1.25 ms |
| `snell-v6` | **814.8 MB/s (651–982)** | 653.8 MB/s (472–689) | +24.6% | **1501.5 MB/s (1355–1549)** | 1318.3 MB/s (1244–1339) | +13.9% | 0.83 (1.23c) / 1.25 (1.84c) | 1.17 (1.53c) / 1.32 (1.72c) | 1.51 / 1.48 ms |
| `vmess` | **560.5 MB/s (466–671)** | N/A | N/A | **812.9 MB/s (774–888)** | N/A | N/A | 1.85 (1.53c) / 1.71 (1.41c) | N/A | 1.42 / N/A ms |
| `anytls` | **666.5 MB/s (491–826)** | N/A | N/A | **1065.9 MB/s (967–1083)** | N/A | N/A | 1.27 (1.32c) / 1.90 (1.98c) | N/A | 1.11 / N/A ms |
| `tuic` | **114.0 MB/s (107–116)** | N/A | N/A | **158.0 MB/s (156–159)** | N/A | N/A | 5.96 (0.94c) / 11.89 (1.88c) | N/A | 1.21 / N/A ms |
| `http` | **2062.8 MB/s (1111–3100)** | N/A | N/A | **3456.4 MB/s (3327–3648)** | N/A | N/A | 0.34 (1.18c) / 0.29 (1.01c) | N/A | 1.21 / N/A ms |
| `socks` | **1496.0 MB/s (970–3295)** | N/A | N/A | **3436.3 MB/s (2924–3553)** | N/A | N/A | 0.29 (0.98c) / 0.49 (1.63c) | N/A | 1.24 / N/A ms |
