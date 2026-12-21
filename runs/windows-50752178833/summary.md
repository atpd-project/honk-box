## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.14 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **645.7 MB/s (316–818)** | 358.8 MB/s (274–455) | +79.9% | **856.3 MB/s (682–915)** | 746.5 MB/s (723–791) | +14.7% | 1.93 (1.57c) / 1.69 (1.37c) | 2.22 (1.67c) / 1.25 (0.93c) | 1.83 / 12.91 ms |
| `ss-chacha20` | **362.6 MB/s (317–520)** | 296.7 MB/s (233–360) | +22.2% | **682.3 MB/s (536–723)** | 620.0 MB/s (575–634) | +10.0% | 2.15 (1.41c) / 2.17 (1.43c) | 2.88 (1.76c) / 2.03 (1.24c) | 1.76 / 2.15 ms |
| `ss-2022` | **898.4 MB/s (724–1355)** | 441.0 MB/s (380–678) | +103.7% | **1373.8 MB/s (1292–1467)** | 1210.5 MB/s (933–1383) | +13.5% | 0.73 (1.02c) / 1.22 (1.70c) | 1.07 (1.26c) / 1.07 (1.26c) | 1.75 / 2.13 ms |
| `vless-plain` | **1748.5 MB/s (677–2065)** | 632.2 MB/s (595–858) | +176.6% | **2257.4 MB/s (1962–2292)** | 1626.1 MB/s (1347–2099) | +38.8% | 0.39 (0.86c) / 0.54 (1.18c) | 0.51 (0.84c) / 0.95 (1.57c) | 1.76 / 14.04 ms |
| `vless-tls-vision` | **646.2 MB/s (565–748)** | 423.8 MB/s (314–532) | +52.5% | **919.1 MB/s (896–944)** | 820.6 MB/s (769–898) | +12.0% | 1.32 (1.21c) / 2.08 (1.91c) | 2.08 (1.70c) / 1.29 (1.06c) | 4.95 / 15.75 ms |
| `trojan-tls` | **661.9 MB/s (611–752)** | 468.3 MB/s (334–645) | +41.3% | **986.9 MB/s (897–1004)** | 876.2 MB/s (774–899) | +12.6% | 1.34 (1.31c) / 1.56 (1.52c) | 1.69 (1.43c) / 1.59 (1.34c) | 4.49 / 15.52 ms |
| `hysteria2` | **125.0 MB/s (123–131)** | 95.4 MB/s (84–110) | +31.0% | **154.4 MB/s (150–157)** | 150.5 MB/s (149–154) | +2.6% | 6.01 (0.93c) / 11.11 (1.72c) | 12.45 (1.88c) / 8.89 (1.34c) | 1.92 / 2.13 ms |
| `snell-v6` | **688.9 MB/s (579–954)** | 333.5 MB/s (297–400) | +106.6% | **1236.1 MB/s (1050–1263)** | 697.2 MB/s (653–700) | +77.3% | 0.95 (1.14c) / 1.66 (1.99c) | 2.83 (1.95c) / 1.39 (0.96c) | 2.14 / 12.69 ms |
| `vmess` | **624.0 MB/s (315–725)** | 268.0 MB/s (191–378) | +132.8% | **837.2 MB/s (793–856)** | 730.5 MB/s (670–783) | +14.6% | 1.83 (1.52c) / 2.00 (1.66c) | 2.00 (1.45c) / 1.64 (1.19c) | 1.87 / 12.99 ms |
| `anytls` | **703.3 MB/s (376–870)** | 629.1 MB/s (521–813) | +11.8% | **949.9 MB/s (886–967)** | 1204.5 MB/s (1043–1257) | -21.1% | 1.71 (1.60c) / 1.73 (1.63c) | 1.25 (1.47c) / 1.39 (1.65c) | 11.40 / 1.74 ms |
| `tuic` | **125.2 MB/s (125–129)** | 100.5 MB/s (93–107) | +24.6% | **155.6 MB/s (149–164)** | 150.0 MB/s (148–152) | +3.7% | 5.86 (0.91c) / 10.60 (1.65c) | 13.23 (1.99c) / 8.42 (1.26c) | 1.86 / 2.06 ms |
| `http` | **981.8 MB/s (946–1395)** | 693.3 MB/s (490–1026) | +41.6% | **2159.6 MB/s (1907–2269)** | 1788.9 MB/s (1430–2158) | +20.7% | 0.41 (0.87c) / 0.83 (1.73c) | 0.56 (1.01c) / 0.64 (1.15c) | 1.76 / 13.70 ms |
| `socks` | **1333.1 MB/s (692–2049)** | 950.4 MB/s (560–1141) | +40.3% | **2071.7 MB/s (1969–2330)** | 2031.8 MB/s (2006–2122) | +2.0% | 0.44 (0.93c) / 0.78 (1.66c) | 0.64 (1.30c) / 0.61 (1.25c) | 1.81 / 14.24 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.69 / 11.67 ms | 1.83 / 12.91 ms | 12.01 / 16.37 ms |
| `ss-chacha20` | 0.65 / 0.86 ms | 1.76 / 2.15 ms | 11.99 / 27.59 ms |
| `ss-2022` | 0.65 / 0.98 ms | 1.75 / 2.13 ms | 12.12 / 23.64 ms |
| `vless-plain` | 0.66 / 12.88 ms | 1.76 / 14.04 ms | 12.26 / 16.60 ms |
| `vless-tls-vision` | 3.84 / 14.48 ms | 4.95 / 15.75 ms | 15.15 / 28.01 ms |
| `trojan-tls` | 3.45 / 14.31 ms | 4.49 / 15.52 ms | 14.73 / 27.94 ms |
| `hysteria2` | 0.49 / 0.58 ms | 1.92 / 2.13 ms | 12.66 / 27.44 ms |
| `snell-v6` | 0.75 / 11.10 ms | 2.14 / 12.69 ms | 12.33 / 26.70 ms |
| `vmess` | 0.66 / 11.52 ms | 1.87 / 12.99 ms | 12.80 / 22.54 ms |
| `anytls` | 10.12 / 0.51 ms | 11.40 / 1.74 ms | 12.29 / 26.64 ms |
| `tuic` | 0.49 / 0.54 ms | 1.86 / 2.06 ms | 12.27 / 18.34 ms |
| `http` | 0.83 / 12.66 ms | 1.76 / 13.70 ms | 12.53 / 26.22 ms |
| `socks` | 1.16 / 13.60 ms | 1.81 / 14.24 ms | 12.29 / 16.02 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **645.7 MB/s (316–818)** | 795.7 MB/s (645–1010) | -18.8% | **856.3 MB/s (682–915)** | 934.1 MB/s (854–948) | -8.3% | 1.93 (1.57c) / 1.69 (1.37c) | 1.51 (1.39c) / 1.59 (1.46c) | 1.83 / 1.71 ms |
| `ss-chacha20` | **362.6 MB/s (317–520)** | 411.1 MB/s (336–533) | -11.8% | **682.3 MB/s (536–723)** | 737.8 MB/s (665–743) | -7.5% | 2.15 (1.41c) / 2.17 (1.43c) | 2.17 (1.55c) / 2.37 (1.69c) | 1.76 / 1.84 ms |
| `ss-2022` | **898.4 MB/s (724–1355)** | 912.8 MB/s (384–1303) | -1.6% | **1373.8 MB/s (1292–1467)** | 1409.0 MB/s (1153–1462) | -2.5% | 0.73 (1.02c) / 1.22 (1.70c) | 0.95 (1.26c) / 1.20 (1.59c) | 1.75 / 1.89 ms |
| `vless-plain` | **1748.5 MB/s (677–2065)** | 942.2 MB/s (502–1192) | +85.6% | **2257.4 MB/s (1962–2292)** | 2046.4 MB/s (1770–2119) | +10.3% | 0.39 (0.86c) / 0.54 (1.18c) | 0.59 (1.14c) / 0.71 (1.38c) | 1.76 / 1.77 ms |
| `vless-tls-vision` | **646.2 MB/s (565–748)** | 504.6 MB/s (460–809) | +28.1% | **919.1 MB/s (896–944)** | 951.2 MB/s (831–968) | -3.4% | 1.32 (1.21c) / 2.08 (1.91c) | 1.47 (1.34c) / 1.88 (1.72c) | 4.95 / 2.83 ms |
| `trojan-tls` | **661.9 MB/s (611–752)** | 523.7 MB/s (218–949) | +26.4% | **986.9 MB/s (897–1004)** | 997.5 MB/s (787–1004) | -1.1% | 1.34 (1.31c) / 1.56 (1.52c) | 1.51 (1.43c) / 1.56 (1.48c) | 4.49 / 2.74 ms |
| `hysteria2` | **125.0 MB/s (123–131)** | 105.2 MB/s (90–113) | +18.9% | **154.4 MB/s (150–157)** | 77.7 MB/s (75–84) | +98.7% | 6.01 (0.93c) / 11.11 (1.72c) | 16.11 (1.26c) / 15.31 (1.20c) | 1.92 / 1.99 ms |
| `snell-v6` | **688.9 MB/s (579–954)** | 796.5 MB/s (426–855) | -13.5% | **1236.1 MB/s (1050–1263)** | 1127.7 MB/s (947–1161) | +9.6% | 0.95 (1.14c) / 1.66 (1.99c) | 1.20 (1.30c) / 1.66 (1.80c) | 2.14 / 2.10 ms |
| `vmess` | **624.0 MB/s (315–725)** | N/A | N/A | **837.2 MB/s (793–856)** | N/A | N/A | 1.83 (1.52c) / 2.00 (1.66c) | N/A | 1.87 / N/A ms |
| `anytls` | **703.3 MB/s (376–870)** | N/A | N/A | **949.9 MB/s (886–967)** | N/A | N/A | 1.71 (1.60c) / 1.73 (1.63c) | N/A | 11.40 / N/A ms |
| `tuic` | **125.2 MB/s (125–129)** | N/A | N/A | **155.6 MB/s (149–164)** | N/A | N/A | 5.86 (0.91c) / 10.60 (1.65c) | N/A | 1.86 / N/A ms |
| `http` | **981.8 MB/s (946–1395)** | N/A | N/A | **2159.6 MB/s (1907–2269)** | N/A | N/A | 0.41 (0.87c) / 0.83 (1.73c) | N/A | 1.76 / N/A ms |
| `socks` | **1333.1 MB/s (692–2049)** | N/A | N/A | **2071.7 MB/s (1969–2330)** | N/A | N/A | 0.44 (0.93c) / 0.78 (1.66c) | N/A | 1.81 / N/A ms |
