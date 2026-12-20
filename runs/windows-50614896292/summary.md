## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.97 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `AMD EPYC 9V45 96-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **1067.7 MB/s (713–1132)** | 506.6 MB/s (417–574) | +110.8% | **1272.6 MB/s (1240–1296)** | 1065.5 MB/s (983–1104) | +19.4% | 1.07 (1.37c) / 1.42 (1.80c) | 1.64 (1.71c) / 1.10 (1.15c) | 1.01 / 15.22 ms |
| `ss-chacha20` | **935.2 MB/s (721–985)** | 531.3 MB/s (365–656) | +76.0% | **1150.6 MB/s (1086–1176)** | 986.9 MB/s (926–1012) | +16.6% | 1.44 (1.65c) / 1.56 (1.79c) | 1.76 (1.72c) / 1.34 (1.31c) | 11.38 / 1.16 ms |
| `ss-2022` | **980.3 MB/s (909–2012)** | 495.6 MB/s (416–1111) | +97.8% | **1934.2 MB/s (1679–2275)** | 1769.1 MB/s (1583–2085) | +9.3% | 0.54 (1.06c) / 1.00 (1.98c) | 0.83 (1.50c) / 0.66 (1.19c) | 1.00 / 14.71 ms |
| `vless-plain` | **1496.9 MB/s (1111–4158)** | 952.1 MB/s (604–1786) | +57.2% | **3454.1 MB/s (3005–4035)** | 2973.9 MB/s (2817–4022) | +16.1% | 0.20 (0.69c) / 0.39 (1.37c) | 0.22 (0.68c) / 0.27 (0.84c) | 1.16 / 1.12 ms |
| `vless-tls-vision` | **689.1 MB/s (549–965)** | 483.6 MB/s (420–746) | +42.5% | **1321.1 MB/s (1246–1339)** | 1100.0 MB/s (1017–1288) | +20.1% | 0.76 (0.99c) / 1.20 (1.56c) | 1.44 (1.62c) / 1.12 (1.27c) | 2.97 / 2.07 ms |
| `trojan-tls` | **836.5 MB/s (730–1219)** | 733.0 MB/s (547–743) | +14.1% | **1426.1 MB/s (1278–1440)** | 1227.5 MB/s (1186–1271) | +16.2% | 1.07 (1.49c) / 1.27 (1.76c) | 1.39 (1.71c) / 1.00 (1.23c) | 2.76 / 1.90 ms |
| `hysteria2` | **60.8 MB/s (48–74)** | 34.2 MB/s (29–37) | +77.6% | **147.5 MB/s (147–153)** | 142.0 MB/s (133–151) | +3.9% | 4.91 (0.73c) / 7.74 (1.15c) | 9.08 (1.29c) / 6.20 (0.88c) | 1.05 / 6.93 ms |
| `snell-v6` | **1014.6 MB/s (641–1465)** | 565.5 MB/s (412–638) | +79.4% | **2032.8 MB/s (1806–2137)** | 968.7 MB/s (924–998) | +109.9% | 0.51 (1.03c) / 1.07 (2.16c) | 2.05 (1.98c) / 1.02 (0.99c) | 1.51 / 6.81 ms |
| `vmess` | **695.5 MB/s (491–725)** | 406.5 MB/s (297–417) | +71.1% | **1182.9 MB/s (1145–1201)** | 1044.2 MB/s (979–1070) | +13.3% | 0.93 (1.09c) / 1.71 (2.01c) | 1.37 (1.42c) / 1.25 (1.29c) | 1.07 / 1.22 ms |
| `anytls` | **1246.9 MB/s (695–1280)** | 1007.5 MB/s (674–1013) | +23.8% | **1467.2 MB/s (1330–1512)** | 1619.3 MB/s (1521–1668) | -9.4% | 0.90 (1.31c) / 1.47 (2.12c) | 0.83 (1.34c) / 0.98 (1.57c) | 0.94 / 15.52 ms |
| `tuic` | **40.2 MB/s (34–49)** | 31.0 MB/s (27–34) | +29.9% | **152.5 MB/s (150–158)** | 142.6 MB/s (111–147) | +7.0% | 4.30 (0.66c) / 7.37 (1.13c) | 9.08 (1.23c) / 6.84 (0.92c) | 1.07 / 14.36 ms |
| `http` | **1740.1 MB/s (753–4307)** | 1486.0 MB/s (520–3426) | +17.1% | **4154.9 MB/s (3805–4595)** | 3963.7 MB/s (3207–4250) | +4.8% | 0.24 (1.02c) / 0.32 (1.32c) | 0.24 (0.93c) / 0.32 (1.21c) | 11.02 / 1.14 ms |
| `socks` | **1753.3 MB/s (1102–3878)** | 934.5 MB/s (782–3185) | +87.6% | **4368.7 MB/s (3594–4419)** | 3951.2 MB/s (3798–4123) | +10.6% ⚠️ | 0.29 (1.22c) / 0.17 (0.71c) | 0.27 (1.06c) / 0.39 (1.54c) | 1.00 / 1.46 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.36 / 14.29 ms | 1.01 / 15.22 ms | 11.07 / 15.88 ms |
| `ss-chacha20` | 10.63 / 0.48 ms | 11.38 / 1.16 ms | 11.71 / 16.04 ms |
| `ss-2022` | 0.37 / 13.80 ms | 1.00 / 14.71 ms | 1.12 / 16.25 ms |
| `vless-plain` | 0.45 / 0.48 ms | 1.16 / 1.12 ms | 11.84 / 15.57 ms |
| `vless-tls-vision` | 2.25 / 1.30 ms | 2.97 / 2.07 ms | 12.89 / 25.60 ms |
| `trojan-tls` | 2.13 / 1.22 ms | 2.76 / 1.90 ms | 13.26 / 15.72 ms |
| `hysteria2` | 0.28 / 5.80 ms | 1.05 / 6.93 ms | 11.84 / 16.09 ms |
| `snell-v6` | 0.51 / 5.59 ms | 1.51 / 6.81 ms | 12.06 / 25.26 ms |
| `vmess` | 0.40 / 0.48 ms | 1.07 / 1.22 ms | 11.56 / 14.67 ms |
| `anytls` | 0.25 / 14.27 ms | 0.94 / 15.52 ms | 1.11 / 16.14 ms |
| `tuic` | 0.31 / 13.14 ms | 1.07 / 14.36 ms | 11.90 / 20.32 ms |
| `http` | 10.30 / 0.57 ms | 11.02 / 1.14 ms | 11.73 / 15.91 ms |
| `socks` | 0.65 / 0.95 ms | 1.00 / 1.46 ms | 11.23 / 25.31 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1067.7 MB/s (713–1132)** | 641.5 MB/s (419–1178) | +66.4% | **1272.6 MB/s (1240–1296)** | 1307.5 MB/s (1039–1352) | -2.7% | 1.07 (1.37c) / 1.42 (1.80c) | 1.17 (1.47c) / 1.29 (1.62c) | 1.01 / 6.40 ms |
| `ss-chacha20` | **935.2 MB/s (721–985)** | 722.6 MB/s (670–949) | +29.4% | **1150.6 MB/s (1086–1176)** | 1169.1 MB/s (1105–1186) | -1.6% | 1.44 (1.65c) / 1.56 (1.79c) | 1.44 (1.67c) / 1.47 (1.70c) | 11.38 / 1.16 ms |
| `ss-2022` | **980.3 MB/s (909–2012)** | 884.2 MB/s (632–1898) | +10.9% | **1934.2 MB/s (1679–2275)** | 2096.0 MB/s (1525–2235) | -7.7% | 0.54 (1.06c) / 1.00 (1.98c) | 0.73 (1.44c) / 0.59 (1.16c) | 1.00 / 1.07 ms |
| `vless-plain` | **1496.9 MB/s (1111–4158)** | 1068.2 MB/s (789–2039) | +40.1% | **3454.1 MB/s (3005–4035)** | 2249.6 MB/s (1286–3222) | +53.5% | 0.20 (0.69c) / 0.39 (1.37c) | 0.32 (0.62c) / 0.39 (0.76c) | 1.16 / 1.26 ms |
| `vless-tls-vision` | **689.1 MB/s (549–965)** | 772.1 MB/s (597–1172) | -10.8% | **1321.1 MB/s (1246–1339)** | 1347.8 MB/s (1103–1395) | -2.0% | 0.76 (0.99c) / 1.20 (1.56c) | 1.12 (1.43c) / 1.32 (1.67c) | 2.97 / 15.70 ms |
| `trojan-tls` | **836.5 MB/s (730–1219)** | 794.3 MB/s (718–908) | +5.3% | **1426.1 MB/s (1278–1440)** | 1329.2 MB/s (1221–1394) | +7.3% | 1.07 (1.49c) / 1.27 (1.76c) | 1.15 (1.51c) / 1.15 (1.51c) | 2.76 / 11.94 ms |
| `hysteria2` | **60.8 MB/s (48–74)** | 63.5 MB/s (49–75) | -4.2% | **147.5 MB/s (147–153)** | 77.0 MB/s (72–78) | +91.4% | 4.91 (0.73c) / 7.74 (1.15c) | 11.96 (0.91c) / 10.47 (0.80c) | 1.05 / 1.41 ms |
| `snell-v6` | **1014.6 MB/s (641–1465)** | 510.8 MB/s (436–697) | +98.6% | **2032.8 MB/s (1806–2137)** | 1391.8 MB/s (1146–1591) | +46.1% | 0.51 (1.03c) / 1.07 (2.16c) | 0.81 (1.10c) / 1.17 (1.60c) | 1.51 / 14.70 ms |
| `vmess` | **695.5 MB/s (491–725)** | N/A | N/A | **1182.9 MB/s (1145–1201)** | N/A | N/A | 0.93 (1.09c) / 1.71 (2.01c) | N/A | 1.07 / N/A ms |
| `anytls` | **1246.9 MB/s (695–1280)** | N/A | N/A | **1467.2 MB/s (1330–1512)** | N/A | N/A | 0.90 (1.31c) / 1.47 (2.12c) | N/A | 0.94 / N/A ms |
| `tuic` | **40.2 MB/s (34–49)** | N/A | N/A | **152.5 MB/s (150–158)** | N/A | N/A | 4.30 (0.66c) / 7.37 (1.13c) | N/A | 1.07 / N/A ms |
| `http` | **1740.1 MB/s (753–4307)** | N/A | N/A | **4154.9 MB/s (3805–4595)** | N/A | N/A | 0.24 (1.02c) / 0.32 (1.32c) | N/A | 11.02 / N/A ms |
| `socks` | **1753.3 MB/s (1102–3878)** | N/A | N/A | **4368.7 MB/s (3594–4419)** | N/A | N/A | 0.29 (1.22c) / 0.17 (0.71c) | N/A | 1.00 / N/A ms |
