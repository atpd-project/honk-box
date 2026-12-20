## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.95 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **929.2 MB/s (512–1349)** | 635.2 MB/s (480–835) | +46.3% | **1391.1 MB/s (1275–1457)** | 1139.1 MB/s (1076–1287) | +22.1% | 0.98 (1.36c) / 1.17 (1.63c) | 1.56 (1.81c) / 1.05 (1.22c) | 0.98 / 1.04 ms |
| `ss-chacha20` | **1094.2 MB/s (687–1108)** | 503.4 MB/s (443–533) | +117.4% | **1285.4 MB/s (1186–1303)** | 1089.2 MB/s (959–1111) | +18.0% | 1.37 (1.72c) / 1.42 (1.79c) | 1.66 (1.77c) / 1.05 (1.12c) | 0.94 / 1.06 ms |
| `ss-2022` | **1245.4 MB/s (1123–1974)** | 878.1 MB/s (520–1057) | +41.8% | **2341.5 MB/s (1955–2424)** | 1768.9 MB/s (1587–2087) | +32.4% | 0.49 (1.11c) / 0.59 (1.33c) | 0.68 (1.22c) / 0.64 (1.13c) | 0.95 / 1.21 ms |
| `vless-plain` | **4620.5 MB/s (1417–5181)** | 4065.7 MB/s (695–4165) | +13.6% | **4845.0 MB/s (4439–5321)** | 4360.8 MB/s (4129–4525) | +11.1% | 0.27 (1.30c) / 0.27 (1.30c) | 0.24 (1.06c) / 0.32 (1.38c) | 0.91 / 0.97 ms |
| `vless-tls-vision` | **911.4 MB/s (751–1287)** | 798.5 MB/s (521–827) | +14.1% | **1595.5 MB/s (1443–1610)** | 1274.7 MB/s (1243–1310) | +25.2% | 0.81 (1.24c) / 0.95 (1.46c) | 1.32 (1.67c) / 0.93 (1.18c) | 2.69 / 1.66 ms |
| `trojan-tls` | **976.5 MB/s (576–1363)** | 807.9 MB/s (508–836) | +20.9% | **1682.8 MB/s (1472–1684)** | 1286.5 MB/s (1232–1447) | +30.8% | 0.83 (1.35c) / 0.95 (1.55c) | 1.49 (1.96c) / 0.78 (1.03c) | 2.48 / 1.64 ms |
| `hysteria2` | **37.5 MB/s (25–69)** | 27.6 MB/s (23–44) | +35.8% | **151.1 MB/s (132–188)** | 127.1 MB/s (112–136) | +18.8% | 4.52 (0.68c) / 7.25 (1.09c) | 9.33 (1.15c) / 6.42 (0.79c) | 1.00 / 1.02 ms |
| `snell-v6` | **870.7 MB/s (604–1483)** | 579.6 MB/s (264–670) | +50.2% | **2271.3 MB/s (2028–2348)** | 994.0 MB/s (910–1045) | +128.5% | 0.61 (1.37c) / 0.81 (1.81c) | 1.85 (1.82c) / 1.12 (1.10c) | 1.10 / 1.38 ms |
| `vmess` | **970.8 MB/s (360–1235)** | 417.5 MB/s (269–704) | +132.5% | **1346.6 MB/s (1128–1352)** | 1127.8 MB/s (928–1202) | +19.4% | 1.10 (1.43c) / 1.39 (1.81c) | 1.81 (1.98c) / 1.05 (1.15c) | 0.96 / 1.13 ms |
| `anytls` | **803.0 MB/s (651–1040)** | 1042.6 MB/s (680–1078) | -23.0% | **1583.9 MB/s (1464–1638)** | 1671.0 MB/s (1458–1844) | -5.2% | 0.90 (1.42c) / 0.98 (1.54c) | 0.95 (1.56c) / 0.95 (1.56c) | 0.85 / 0.92 ms |
| `tuic` | **41.2 MB/s (31–47)** | 29.2 MB/s (26–42) | +41.0% | **151.0 MB/s (146–152)** | 140.3 MB/s (133–149) | +7.6% | 4.27 (0.64c) / 7.03 (1.05c) | 9.08 (1.28c) / 5.91 (0.83c) | 0.91 / 7.44 ms |
| `http` | **1939.3 MB/s (1187–4985)** | 1519.5 MB/s (515–3707) | +27.6% | **4331.0 MB/s (3709–5257)** | 4264.4 MB/s (2843–4425) | +1.6% | 0.07 (0.32c) / 0.27 (1.16c) | 0.27 (1.02c) / 0.24 (0.93c) | 0.93 / 1.00 ms |
| `socks` | **2169.5 MB/s (1276–3676)** | 1684.5 MB/s (583–3968) | +28.8% | **5058.4 MB/s (4420–5423)** | 4439.5 MB/s (2660–4525) | +13.9% ⚠️ | 0.17 (0.86c) / 0.37 (1.83c) | 0.20 (0.71c) / 0.34 (1.25c) | 0.91 / 1.01 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.35 / 0.42 ms | 0.98 / 1.04 ms | 11.31 / 22.24 ms |
| `ss-chacha20` | 0.34 / 0.44 ms | 0.94 / 1.06 ms | 11.40 / 16.10 ms |
| `ss-2022` | 0.36 / 0.48 ms | 0.95 / 1.21 ms | 11.39 / 16.26 ms |
| `vless-plain` | 0.34 / 0.42 ms | 0.91 / 0.97 ms | 11.19 / 19.11 ms |
| `vless-tls-vision` | 2.07 / 1.06 ms | 2.69 / 1.66 ms | 13.01 / 23.90 ms |
| `trojan-tls` | 1.93 / 1.06 ms | 2.48 / 1.64 ms | 12.25 / 1.93 ms |
| `hysteria2` | 0.26 / 0.28 ms | 1.00 / 1.02 ms | 11.53 / 18.97 ms |
| `snell-v6` | 0.37 / 0.45 ms | 1.10 / 1.38 ms | 1.17 / 1.62 ms |
| `vmess` | 0.35 / 0.46 ms | 0.96 / 1.13 ms | 10.92 / 12.56 ms |
| `anytls` | 0.23 / 0.29 ms | 0.85 / 0.92 ms | 11.14 / 13.96 ms |
| `tuic` | 0.24 / 6.64 ms | 0.91 / 7.44 ms | 11.06 / 17.36 ms |
| `http` | 0.43 / 0.50 ms | 0.93 / 1.00 ms | 11.14 / 13.65 ms |
| `socks` | 0.60 / 0.67 ms | 0.91 / 1.01 ms | 11.04 / 15.53 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **929.2 MB/s (512–1349)** | 764.7 MB/s (350–1265) | +21.5% | **1391.1 MB/s (1275–1457)** | 1409.2 MB/s (1403–1431) | -1.3% | 0.98 (1.36c) / 1.17 (1.63c) | 1.20 (1.69c) / 1.20 (1.69c) | 0.98 / 1.03 ms |
| `ss-chacha20` | **1094.2 MB/s (687–1108)** | 615.4 MB/s (520–1091) | +77.8% | **1285.4 MB/s (1186–1303)** | 1247.0 MB/s (1232–1286) | +3.1% | 1.37 (1.72c) / 1.42 (1.79c) | 1.10 (1.38c) / 1.37 (1.71c) | 0.94 / 0.97 ms |
| `ss-2022` | **1245.4 MB/s (1123–1974)** | 1926.3 MB/s (1153–2155) | -35.3% | **2341.5 MB/s (1955–2424)** | 2467.2 MB/s (1728–2486) | -5.1% | 0.49 (1.11c) / 0.59 (1.33c) | 0.46 (1.05c) / 0.59 (1.32c) | 0.95 / 0.97 ms |
| `vless-plain` | **4620.5 MB/s (1417–5181)** | 1814.5 MB/s (690–2946) | +154.6% | **4845.0 MB/s (4439–5321)** | 3313.6 MB/s (2494–4281) | +46.2% ⚠️ | 0.27 (1.30c) / 0.27 (1.30c) | 0.29 (0.95c) / 0.17 (0.55c) | 0.91 / 0.96 ms |
| `vless-tls-vision` | **911.4 MB/s (751–1287)** | 739.7 MB/s (261–1236) | +23.2% | **1595.5 MB/s (1443–1610)** | 1436.5 MB/s (1338–1467) | +11.1% | 0.81 (1.24c) / 0.95 (1.46c) | 1.00 (1.42c) / 1.20 (1.69c) | 2.69 / 1.51 ms |
| `trojan-tls` | **976.5 MB/s (576–1363)** | 579.9 MB/s (455–879) | +68.4% | **1682.8 MB/s (1472–1684)** | 1398.1 MB/s (1368–1479) | +20.4% | 0.83 (1.35c) / 0.95 (1.55c) | 0.90 (1.28c) / 1.37 (1.93c) | 2.48 / 1.50 ms |
| `hysteria2` | **37.5 MB/s (25–69)** | 43.5 MB/s (39–48) | -13.6% | **151.1 MB/s (132–188)** | 55.3 MB/s (48–66) | +172.9% | 4.52 (0.68c) / 7.25 (1.09c) | 11.28 (0.63c) / 9.60 (0.54c) | 1.00 / 0.99 ms |
| `snell-v6` | **870.7 MB/s (604–1483)** | 700.2 MB/s (539–1457) | +24.4% | **2271.3 MB/s (2028–2348)** | 1876.4 MB/s (1650–1960) | +21.0% | 0.61 (1.37c) / 0.81 (1.81c) | 0.73 (1.33c) / 0.98 (1.78c) | 1.10 / 1.13 ms |
| `vmess` | **970.8 MB/s (360–1235)** | N/A | N/A | **1346.6 MB/s (1128–1352)** | N/A | N/A | 1.10 (1.43c) / 1.39 (1.81c) | N/A | 0.96 / N/A ms |
| `anytls` | **803.0 MB/s (651–1040)** | N/A | N/A | **1583.9 MB/s (1464–1638)** | N/A | N/A | 0.90 (1.42c) / 0.98 (1.54c) | N/A | 0.85 / N/A ms |
| `tuic` | **41.2 MB/s (31–47)** | N/A | N/A | **151.0 MB/s (146–152)** | N/A | N/A | 4.27 (0.64c) / 7.03 (1.05c) | N/A | 0.91 / N/A ms |
| `http` | **1939.3 MB/s (1187–4985)** | N/A | N/A | **4331.0 MB/s (3709–5257)** | N/A | N/A | 0.07 (0.32c) / 0.27 (1.16c) | N/A | 0.93 / N/A ms |
| `socks` | **2169.5 MB/s (1276–3676)** | N/A | N/A | **5058.4 MB/s (4420–5423)** | N/A | N/A | 0.17 (0.86c) / 0.37 (1.83c) | N/A | 0.91 / N/A ms |
