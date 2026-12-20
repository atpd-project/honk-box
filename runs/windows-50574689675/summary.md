## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.95 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **875.2 MB/s (586–919)** | 386.7 MB/s (190–410) | +126.3% | **914.1 MB/s (849–921)** | 773.5 MB/s (706–804) | +18.2% | 1.66 (1.49c) / 1.61 (1.45c) | 2.22 (1.69c) / 1.34 (1.02c) | 1.73 / 15.50 ms |
| `ss-chacha20` | **500.8 MB/s (455–736)** | 331.7 MB/s (272–398) | +51.0% | **744.4 MB/s (711–773)** | 676.5 MB/s (612–683) | +10.0% | 2.12 (1.57c) / 2.05 (1.51c) | 2.78 (1.83c) / 1.90 (1.25c) | 1.80 / 14.75 ms |
| `ss-2022` | **1096.1 MB/s (585–1287)** | 520.6 MB/s (329–614) | +110.5% | **1360.5 MB/s (1241–1452)** | 1367.9 MB/s (916–1391) | -0.5% | 0.76 (1.02c) / 1.02 (1.38c) | 1.05 (1.30c) / 0.95 (1.18c) | 1.72 / 14.28 ms |
| `vless-plain` | **998.1 MB/s (699–1275)** | 1151.6 MB/s (597–1240) | -13.3% | **1920.4 MB/s (1902–2029)** | 1839.8 MB/s (1536–2042) | +4.4% | 0.32 (0.62c) / 0.90 (1.75c) | 0.66 (1.17c) / 0.64 (1.13c) | 11.44 / 14.13 ms |
| `vless-tls-vision` | **564.8 MB/s (495–686)** | 479.4 MB/s (274–632) | +17.8% | **914.2 MB/s (823–957)** | 841.4 MB/s (806–863) | +8.7% | 1.42 (1.27c) / 1.51 (1.36c) | 1.81 (1.51c) / 1.34 (1.12c) | 13.70 / 14.35 ms |
| `trojan-tls` | **621.0 MB/s (468–884)** | 461.6 MB/s (387–668) | +34.6% | **982.2 MB/s (884–1012)** | 857.7 MB/s (723–902) | +14.5% | 1.37 (1.32c) / 1.61 (1.55c) | 1.71 (1.43c) / 1.37 (1.14c) | 14.10 / 15.06 ms |
| `hysteria2` | **104.7 MB/s (102–120)** | 96.6 MB/s (89–108) | +8.3% | **141.4 MB/s (138–150)** | 157.9 MB/s (156–160) | -10.4% | 6.40 (0.92c) / 11.33 (1.62c) | 12.26 (1.94c) / 8.18 (1.29c) | 1.90 / 14.55 ms |
| `snell-v6` | **740.3 MB/s (641–777)** | 411.8 MB/s (310–517) | +79.8% | **1200.8 MB/s (1154–1277)** | 667.7 MB/s (608–746) | +79.8% | 1.12 (1.36c) / 1.27 (1.54c) | 2.83 (1.91c) / 1.49 (1.00c) | 6.88 / 13.32 ms |
| `vmess` | **557.3 MB/s (420–848)** | 344.2 MB/s (329–453) | +61.9% | **825.5 MB/s (795–857)** | 790.0 MB/s (697–816) | +4.5% | 1.59 (1.32c) / 2.20 (1.82c) | 2.05 (1.59c) / 1.54 (1.19c) | 1.87 / 15.25 ms |
| `anytls` | **726.5 MB/s (496–989)** | 519.8 MB/s (503–836) | +39.8% | **950.4 MB/s (917–1002)** | 1171.4 MB/s (1047–1232) | -18.9% | 1.22 (1.17c) / 1.83 (1.75c) | 1.07 (1.25c) / 1.51 (1.76c) | 1.48 / 7.50 ms |
| `tuic` | **116.0 MB/s (109–119)** | 95.1 MB/s (79–98) | +22.0% | **140.0 MB/s (139–147)** | 156.6 MB/s (155–161) | -10.6% | 6.30 (0.89c) / 11.26 (1.59c) | 12.38 (1.95c) / 8.08 (1.27c) | 11.37 / 2.12 ms |
| `http` | **1088.4 MB/s (772–1215)** | 704.5 MB/s (314–1074) | +54.5% | **2242.0 MB/s (1916–2301)** | 2038.8 MB/s (1729–2180) | +10.0% | 0.39 (0.85c) / 0.81 (1.76c) | 0.56 (1.10c) / 0.64 (1.24c) | 11.73 / 15.33 ms |
| `socks` | **999.2 MB/s (733–1240)** | 1018.1 MB/s (950–1089) | -1.9% | **1986.0 MB/s (1926–2222)** | 1703.3 MB/s (1649–2043) | +16.6% | 0.46 (0.95c) / 0.76 (1.56c) | 0.49 (0.88c) / 0.83 (1.50c) | 1.76 / 14.63 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.63 / 14.12 ms | 1.73 / 15.50 ms | 12.07 / 24.82 ms |
| `ss-chacha20` | 0.68 / 13.39 ms | 1.80 / 14.75 ms | 12.09 / 16.22 ms |
| `ss-2022` | 0.63 / 13.04 ms | 1.72 / 14.28 ms | 11.97 / 27.55 ms |
| `vless-plain` | 10.37 / 12.88 ms | 11.44 / 14.13 ms | 12.61 / 18.59 ms |
| `vless-tls-vision` | 12.65 / 13.07 ms | 13.70 / 14.35 ms | 14.94 / 28.57 ms |
| `trojan-tls` | 13.14 / 13.78 ms | 14.10 / 15.06 ms | 14.32 / 25.77 ms |
| `hysteria2` | 0.49 / 12.91 ms | 1.90 / 14.55 ms | 12.13 / 27.67 ms |
| `snell-v6` | 5.59 / 11.72 ms | 6.88 / 13.32 ms | 12.94 / 18.85 ms |
| `vmess` | 0.69 / 13.81 ms | 1.87 / 15.25 ms | 12.28 / 16.33 ms |
| `anytls` | 0.43 / 6.20 ms | 1.48 / 7.50 ms | 12.05 / 24.06 ms |
| `tuic` | 10.08 / 0.59 ms | 11.37 / 2.12 ms | 12.34 / 25.44 ms |
| `http` | 10.76 / 14.22 ms | 11.73 / 15.33 ms | 12.32 / 16.55 ms |
| `socks` | 1.14 / 14.03 ms | 1.76 / 14.63 ms | 12.55 / 16.57 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **875.2 MB/s (586–919)** | 473.6 MB/s (327–873) | +84.8% | **914.1 MB/s (849–921)** | 920.5 MB/s (784–938) | -0.7% | 1.66 (1.49c) / 1.61 (1.45c) | 1.66 (1.48c) / 1.69 (1.51c) | 1.73 / 1.78 ms |
| `ss-chacha20` | **500.8 MB/s (455–736)** | 665.5 MB/s (351–710) | -24.7% | **744.4 MB/s (711–773)** | 684.8 MB/s (641–755) | +8.7% | 2.12 (1.57c) / 2.05 (1.51c) | 1.76 (1.22c) / 2.49 (1.73c) | 1.80 / 14.15 ms |
| `ss-2022` | **1096.1 MB/s (585–1287)** | 576.9 MB/s (510–725) | +90.0% | **1360.5 MB/s (1241–1452)** | 1434.4 MB/s (1145–1476) | -5.1% | 0.76 (1.02c) / 1.02 (1.38c) | 0.68 (0.94c) / 1.15 (1.57c) | 1.72 / 13.61 ms |
| `vless-plain` | **998.1 MB/s (699–1275)** | 974.5 MB/s (560–1728) | +2.4% | **1920.4 MB/s (1902–2029)** | 2019.1 MB/s (1764–2094) | -4.9% | 0.32 (0.62c) / 0.90 (1.75c) | 0.44 (0.86c) / 0.83 (1.63c) | 11.44 / 1.84 ms |
| `vless-tls-vision` | **564.8 MB/s (495–686)** | 551.2 MB/s (274–857) | +2.5% | **914.2 MB/s (823–957)** | 913.0 MB/s (785–955) | +0.1% | 1.42 (1.27c) / 1.51 (1.36c) | 1.47 (1.32c) / 1.90 (1.71c) | 13.70 / 2.61 ms |
| `trojan-tls` | **621.0 MB/s (468–884)** | 452.6 MB/s (414–645) | +37.2% | **982.2 MB/s (884–1012)** | 963.8 MB/s (925–994) | +1.9% | 1.37 (1.32c) / 1.61 (1.55c) | 1.42 (1.36c) / 1.71 (1.65c) | 14.10 / 7.77 ms |
| `hysteria2` | **104.7 MB/s (102–120)** | 87.8 MB/s (85–94) | +19.2% | **141.4 MB/s (138–150)** | 74.6 MB/s (74–81) | +89.6% | 6.40 (0.92c) / 11.33 (1.62c) | 15.62 (1.19c) / 15.33 (1.17c) | 1.90 / 13.52 ms |
| `snell-v6` | **740.3 MB/s (641–777)** | 549.8 MB/s (494–912) | +34.7% | **1200.8 MB/s (1154–1277)** | 1150.2 MB/s (1057–1205) | +4.4% | 1.12 (1.36c) / 1.27 (1.54c) | 1.22 (1.40c) / 1.49 (1.70c) | 6.88 / 15.64 ms |
| `vmess` | **557.3 MB/s (420–848)** | N/A | N/A | **825.5 MB/s (795–857)** | N/A | N/A | 1.59 (1.32c) / 2.20 (1.82c) | N/A | 1.87 / N/A ms |
| `anytls` | **726.5 MB/s (496–989)** | N/A | N/A | **950.4 MB/s (917–1002)** | N/A | N/A | 1.22 (1.17c) / 1.83 (1.75c) | N/A | 1.48 / N/A ms |
| `tuic` | **116.0 MB/s (109–119)** | N/A | N/A | **140.0 MB/s (139–147)** | N/A | N/A | 6.30 (0.89c) / 11.26 (1.59c) | N/A | 11.37 / N/A ms |
| `http` | **1088.4 MB/s (772–1215)** | N/A | N/A | **2242.0 MB/s (1916–2301)** | N/A | N/A | 0.39 (0.85c) / 0.81 (1.76c) | N/A | 11.73 / N/A ms |
| `socks` | **999.2 MB/s (733–1240)** | N/A | N/A | **1986.0 MB/s (1926–2222)** | N/A | N/A | 0.46 (0.95c) / 0.76 (1.56c) | N/A | 1.76 / N/A ms |
