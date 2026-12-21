## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **524.5 MB/s (229–675)** | 287.5 MB/s (260–395) | +82.4% | **898.0 MB/s (733–920)** | 755.5 MB/s (723–818) | +18.9% | 1.64 (1.40c) / 1.95 (1.68c) | 2.47 (1.89c) / 1.39 (1.06c) | 7.45 / 11.62 ms |
| `ss-chacha20` | **565.3 MB/s (563–727)** | 322.0 MB/s (238–471) | +75.5% | **738.0 MB/s (661–769)** | 618.0 MB/s (578–673) | +19.4% | 2.08 (1.50c) / 2.29 (1.66c) | 2.93 (1.81c) / 2.00 (1.23c) | 1.65 / 13.88 ms |
| `ss-2022` | **857.8 MB/s (728–1230)** | 596.0 MB/s (338–658) | +43.9% | **1423.2 MB/s (1320–1437)** | 1361.1 MB/s (1147–1440) | +4.6% | 0.73 (1.03c) / 1.37 (1.92c) | 1.02 (1.34c) / 1.00 (1.31c) | 11.89 / 15.43 ms |
| `vless-plain` | **965.2 MB/s (650–1648)** | 747.7 MB/s (543–1112) | +29.1% | **2145.4 MB/s (1938–2269)** | 2049.3 MB/s (1856–2165) | +4.7% | 0.39 (0.83c) / 0.71 (1.50c) | 0.49 (0.98c) / 0.64 (1.27c) | 1.74 / 1.88 ms |
| `vless-tls-vision` | **520.1 MB/s (494–690)** | 530.7 MB/s (445–679) | -2.0% | **950.4 MB/s (831–972)** | 818.8 MB/s (804–904) | +16.1% | 1.64 (1.50c) / 1.64 (1.50c) | 1.95 (1.63c) / 1.32 (1.10c) | 4.57 / 15.37 ms |
| `trojan-tls` | **639.1 MB/s (269–897)** | 619.5 MB/s (368–673) | +3.2% | **940.8 MB/s (867–1032)** | 819.0 MB/s (784–920) | +14.9% | 1.15 (1.09c) / 1.64 (1.55c) | 1.95 (1.63c) / 1.37 (1.14c) | 13.72 / 15.57 ms |
| `hysteria2` | **120.0 MB/s (117–126)** | 82.0 MB/s (78–96) | +46.3% | **137.8 MB/s (136–139)** | 155.0 MB/s (153–157) | -11.1% ⚠️ | 6.45 (0.89c) / 11.21 (1.54c) | 13.35 (2.07c) / 7.84 (1.21c) | 6.87 / 1.97 ms |
| `snell-v6` | **746.0 MB/s (562–995)** | 375.6 MB/s (274–475) | +98.6% | **1265.8 MB/s (1167–1285)** | 690.4 MB/s (606–719) | +83.3% | 0.81 (1.00c) / 1.59 (1.98c) | 2.98 (2.01c) / 1.29 (0.87c) | 7.17 / 7.97 ms |
| `vmess` | **693.7 MB/s (544–912)** | 322.3 MB/s (234–408) | +115.3% | **806.9 MB/s (745–874)** | 771.6 MB/s (700–816) | +4.6% | 1.61 (1.29c) / 2.03 (1.62c) | 2.03 (1.54c) / 1.69 (1.28c) | 1.81 / 14.10 ms |
| `anytls` | **708.5 MB/s (580–891)** | 523.0 MB/s (505–662) | +35.5% | **872.4 MB/s (848–998)** | 1213.9 MB/s (1125–1259) | -28.1% | 1.22 (1.11c) / 2.10 (1.91c) | 1.15 (1.37c) / 1.20 (1.43c) | 1.71 / 1.76 ms |
| `tuic` | **114.8 MB/s (112–119)** | 87.3 MB/s (80–92) | +31.5% | **140.6 MB/s (138–142)** | 153.7 MB/s (151–155) | -8.6% | 6.62 (0.93c) / 11.47 (1.61c) | 12.52 (1.92c) / 8.45 (1.30c) | 11.99 / 14.40 ms |
| `http` | **1109.5 MB/s (736–1718)** | 857.3 MB/s (500–2034) | +29.4% | **2249.5 MB/s (1938–2313)** | 1732.2 MB/s (1344–1969) | +29.9% | 0.37 (0.78c) / 0.76 (1.62c) | 0.44 (0.75c) / 0.66 (1.12c) | 11.72 / 15.81 ms |
| `socks` | **884.4 MB/s (826–1022)** | 793.5 MB/s (662–1015) | +11.5% | **2048.6 MB/s (1717–2187)** | 2079.2 MB/s (1811–2214) | -1.5% | 0.49 (0.95c) / 0.59 (1.14c) | 0.54 (1.08c) / 0.68 (1.38c) | 11.51 / 13.98 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 5.87 / 10.46 ms | 7.45 / 11.62 ms | 12.32 / 16.12 ms |
| `ss-chacha20` | 0.61 / 12.80 ms | 1.65 / 13.88 ms | 12.30 / 16.35 ms |
| `ss-2022` | 10.73 / 14.27 ms | 11.89 / 15.43 ms | 12.26 / 26.59 ms |
| `vless-plain` | 0.66 / 0.80 ms | 1.74 / 1.88 ms | 12.04 / 16.03 ms |
| `vless-tls-vision` | 3.44 / 14.14 ms | 4.57 / 15.37 ms | 14.40 / 24.27 ms |
| `trojan-tls` | 12.71 / 14.31 ms | 13.72 / 15.57 ms | 14.66 / 28.29 ms |
| `hysteria2` | 5.49 / 0.61 ms | 6.87 / 1.97 ms | 12.73 / 18.12 ms |
| `snell-v6` | 5.74 / 6.43 ms | 7.17 / 7.97 ms | 12.43 / 23.83 ms |
| `vmess` | 0.68 / 12.76 ms | 1.81 / 14.10 ms | 12.24 / 23.62 ms |
| `anytls` | 0.50 / 0.56 ms | 1.71 / 1.76 ms | 11.94 / 15.91 ms |
| `tuic` | 10.58 / 12.87 ms | 11.99 / 14.40 ms | 12.73 / 25.10 ms |
| `http` | 10.76 / 14.85 ms | 11.72 / 15.81 ms | 12.13 / 16.27 ms |
| `socks` | 10.84 / 13.39 ms | 11.51 / 13.98 ms | 12.44 / 16.03 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **524.5 MB/s (229–675)** | 555.5 MB/s (275–951) | -5.6% | **898.0 MB/s (733–920)** | 866.4 MB/s (839–937) | +3.6% | 1.64 (1.40c) / 1.95 (1.68c) | 1.64 (1.45c) / 1.71 (1.51c) | 7.45 / 7.00 ms |
| `ss-chacha20` | **565.3 MB/s (563–727)** | 470.9 MB/s (367–600) | +20.0% | **738.0 MB/s (661–769)** | 702.9 MB/s (660–761) | +5.0% | 2.08 (1.50c) / 2.29 (1.66c) | 2.00 (1.41c) / 2.39 (1.68c) | 1.65 / 1.95 ms |
| `ss-2022` | **857.8 MB/s (728–1230)** | 625.2 MB/s (399–726) | +37.2% | **1423.2 MB/s (1320–1437)** | 1315.2 MB/s (1124–1448) | +8.2% | 0.73 (1.03c) / 1.37 (1.92c) | 0.88 (1.14c) / 0.98 (1.27c) | 11.89 / 1.79 ms |
| `vless-plain` | **965.2 MB/s (650–1648)** | 1272.1 MB/s (472–1389) | -24.1% | **2145.4 MB/s (1938–2269)** | 1889.1 MB/s (1674–1993) | +13.6% | 0.39 (0.83c) / 0.71 (1.50c) | 0.49 (0.91c) / 0.81 (1.49c) | 1.74 / 13.99 ms |
| `vless-tls-vision` | **520.1 MB/s (494–690)** | 559.7 MB/s (297–930) | -7.1% | **950.4 MB/s (831–972)** | 973.5 MB/s (844–980) | -2.4% | 1.64 (1.50c) / 1.64 (1.50c) | 1.20 (1.12c) / 1.90 (1.78c) | 4.57 / 2.83 ms |
| `trojan-tls` | **639.1 MB/s (269–897)** | 398.6 MB/s (291–630) | +60.3% | **940.8 MB/s (867–1032)** | 984.8 MB/s (907–997) | -4.5% | 1.15 (1.09c) / 1.64 (1.55c) | 1.47 (1.40c) / 1.78 (1.70c) | 13.72 / 2.71 ms |
| `hysteria2` | **120.0 MB/s (117–126)** | 97.3 MB/s (82–100) | +23.2% | **137.8 MB/s (136–139)** | 75.3 MB/s (69–77) | +83.0% | 6.45 (0.89c) / 11.21 (1.54c) | 16.85 (1.25c) / 14.70 (1.09c) | 6.87 / 1.84 ms |
| `snell-v6` | **746.0 MB/s (562–995)** | 520.4 MB/s (314–854) | +43.3% | **1265.8 MB/s (1167–1285)** | 1148.6 MB/s (955–1164) | +10.2% | 0.81 (1.00c) / 1.59 (1.98c) | 1.17 (1.28c) / 1.54 (1.68c) | 7.17 / 2.06 ms |
| `vmess` | **693.7 MB/s (544–912)** | N/A | N/A | **806.9 MB/s (745–874)** | N/A | N/A | 1.61 (1.29c) / 2.03 (1.62c) | N/A | 1.81 / N/A ms |
| `anytls` | **708.5 MB/s (580–891)** | N/A | N/A | **872.4 MB/s (848–998)** | N/A | N/A | 1.22 (1.11c) / 2.10 (1.91c) | N/A | 1.71 / N/A ms |
| `tuic` | **114.8 MB/s (112–119)** | N/A | N/A | **140.6 MB/s (138–142)** | N/A | N/A | 6.62 (0.93c) / 11.47 (1.61c) | N/A | 11.99 / N/A ms |
| `http` | **1109.5 MB/s (736–1718)** | N/A | N/A | **2249.5 MB/s (1938–2313)** | N/A | N/A | 0.37 (0.78c) / 0.76 (1.62c) | N/A | 11.72 / N/A ms |
| `socks` | **884.4 MB/s (826–1022)** | N/A | N/A | **2048.6 MB/s (1717–2187)** | N/A | N/A | 0.49 (0.95c) / 0.59 (1.14c) | N/A | 11.51 / N/A ms |
