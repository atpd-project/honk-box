## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **878.0 MB/s (715–1230)** | 386.8 MB/s (266–628) | +127.0% | **1309.3 MB/s (1206–1318)** | 1094.3 MB/s (1057–1139) | +19.6% | 1.05 (1.35c) / 1.59 (2.05c) | 1.56 (1.71c) / 1.05 (1.15c) | 1.00 / 13.29 ms |
| `ss-chacha20` | **823.2 MB/s (754–1133)** | 401.4 MB/s (350–433) | +105.1% | **1244.0 MB/s (1150–1280)** | 976.0 MB/s (939–1018) | +27.5% | 1.27 (1.56c) / 1.51 (1.86c) | 1.83 (1.79c) / 1.15 (1.12c) | 1.02 / 1.15 ms |
| `ss-2022` | **1180.3 MB/s (877–1437)** | 771.5 MB/s (496–1264) | +53.0% | **2262.2 MB/s (2157–2308)** | 2048.6 MB/s (1642–2138) | +10.4% | 0.54 (1.21c) / 0.81 (1.82c) | 0.81 (1.57c) / 0.59 (1.14c) | 1.02 / 1.15 ms |
| `vless-plain` | **1825.7 MB/s (1143–1888)** | 706.4 MB/s (499–4115) | +158.5% | **4144.7 MB/s (3695–4533)** | 3878.1 MB/s (2855–4154) | +6.9% | 0.37 (1.50c) / 0.22 (0.90c) | 0.29 (1.03c) / 0.27 (0.95c) | 0.99 / 1.06 ms |
| `vless-tls-vision` | **852.3 MB/s (525–1247)** | 747.7 MB/s (394–750) | +14.0% | **1437.3 MB/s (1413–1453)** | 1141.1 MB/s (1079–1305) | +26.0% | 0.95 (1.37c) / 1.17 (1.68c) | 1.42 (1.65c) / 1.17 (1.37c) | 2.69 / 1.86 ms |
| `trojan-tls` | **930.4 MB/s (591–1352)** | 764.3 MB/s (501–850) | +21.7% | **1561.8 MB/s (1406–1593)** | 1251.1 MB/s (1070–1334) | +24.8% | 0.68 (1.04c) / 1.27 (1.93c) | 1.20 (1.46c) / 1.07 (1.31c) | 2.56 / 1.80 ms |
| `hysteria2` | **42.0 MB/s (31–75)** | 33.6 MB/s (32–43) | +25.1% | **156.8 MB/s (156–170)** | 136.9 MB/s (123–143) | +14.5% | 4.32 (0.69c) / 6.81 (1.08c) | 8.91 (1.21c) / 6.98 (0.95c) | 1.10 / 1.55 ms |
| `snell-v6` | **861.0 MB/s (673–1148)** | 394.7 MB/s (316–659) | +118.1% | **1756.8 MB/s (1611–1879)** | 1027.9 MB/s (957–1051) | +70.9% | 0.51 (0.89c) / 1.02 (1.77c) | 2.05 (2.08c) / 1.02 (1.04c) | 1.32 / 1.39 ms |
| `vmess` | **612.0 MB/s (528–1063)** | 427.4 MB/s (380–752) | +43.2% | **1198.6 MB/s (1108–1240)** | 1053.6 MB/s (967–1122) | +13.8% | 1.10 (1.30c) / 1.49 (1.76c) | 1.69 (1.77c) / 1.15 (1.20c) | 1.45 / 1.18 ms |
| `anytls` | **942.9 MB/s (762–1356)** | 678.0 MB/s (580–699) | +39.1% | **1504.5 MB/s (1389–1532)** | 1621.0 MB/s (1405–1679) | -7.2% | 0.90 (1.33c) / 1.27 (1.87c) | 0.93 (1.46c) / 0.98 (1.54c) | 0.92 / 1.15 ms |
| `tuic` | **56.9 MB/s (47–66)** | 30.7 MB/s (28–36) | +85.2% | **158.1 MB/s (155–164)** | 141.4 MB/s (136–148) | +11.8% | 4.42 (0.70c) / 7.45 (1.18c) | 9.62 (1.36c) / 6.91 (0.97c) | 10.98 / 7.08 ms |
| `http` | **1864.6 MB/s (1260–4640)** | 876.7 MB/s (443–1400) | +112.7% | **4425.8 MB/s (3892–4447)** | 3265.4 MB/s (2869–3841) | +35.5% | 0.15 (0.62c) / 0.41 (1.76c) | 0.39 (1.31c) / 0.29 (0.98c) | 10.86 / 1.18 ms |
| `socks` | **1803.9 MB/s (894–3574)** | 1110.5 MB/s (528–1578) | +62.4% | **4408.3 MB/s (3841–4690)** | 3793.1 MB/s (2738–4038) | +16.2% | 0.24 (1.06c) / 0.22 (0.95c) | 0.17 (0.58c) / 0.32 (1.08c) | 1.02 / 1.09 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.38 / 12.60 ms | 1.00 / 13.29 ms | 11.53 / 15.92 ms |
| `ss-chacha20` | 0.38 / 0.47 ms | 1.02 / 1.15 ms | 11.70 / 15.23 ms |
| `ss-2022` | 0.39 / 0.52 ms | 1.02 / 1.15 ms | 11.52 / 16.26 ms |
| `vless-plain` | 0.39 / 0.43 ms | 0.99 / 1.06 ms | 12.48 / 1.28 ms |
| `vless-tls-vision` | 2.07 / 1.17 ms | 2.69 / 1.86 ms | 13.73 / 19.07 ms |
| `trojan-tls` | 1.99 / 1.13 ms | 2.56 / 1.80 ms | 13.00 / 25.20 ms |
| `hysteria2` | 0.29 / 0.42 ms | 1.10 / 1.55 ms | 11.34 / 24.40 ms |
| `snell-v6` | 0.44 / 0.45 ms | 1.32 / 1.39 ms | 10.97 / 19.86 ms |
| `vmess` | 0.51 / 0.46 ms | 1.45 / 1.18 ms | 12.13 / 11.55 ms |
| `anytls` | 0.26 / 0.38 ms | 0.92 / 1.15 ms | 11.25 / 15.88 ms |
| `tuic` | 10.23 / 5.94 ms | 10.98 / 7.08 ms | 11.54 / 15.93 ms |
| `http` | 10.31 / 0.56 ms | 10.86 / 1.18 ms | 11.78 / 16.09 ms |
| `socks` | 0.64 / 0.72 ms | 1.02 / 1.09 ms | 11.41 / 23.41 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **878.0 MB/s (715–1230)** | 514.9 MB/s (469–736) | +70.5% | **1309.3 MB/s (1206–1318)** | 1304.8 MB/s (1296–1337) | +0.3% | 1.05 (1.35c) / 1.59 (2.05c) | 1.12 (1.48c) / 1.32 (1.73c) | 1.00 / 6.23 ms |
| `ss-chacha20` | **823.2 MB/s (754–1133)** | 660.4 MB/s (531–707) | +24.6% | **1244.0 MB/s (1150–1280)** | 1159.6 MB/s (1076–1182) | +7.3% | 1.27 (1.56c) / 1.51 (1.86c) | 1.42 (1.61c) / 1.47 (1.67c) | 1.02 / 14.64 ms |
| `ss-2022` | **1180.3 MB/s (877–1437)** | 1250.3 MB/s (493–1680) | -5.6% | **2262.2 MB/s (2157–2308)** | 2254.2 MB/s (1876–2288) | +0.4% | 0.54 (1.21c) / 0.81 (1.82c) | 0.54 (1.14c) / 0.73 (1.56c) | 1.02 / 6.49 ms |
| `vless-plain` | **1825.7 MB/s (1143–1888)** | 1002.1 MB/s (529–2736) | +82.2% | **4144.7 MB/s (3695–4533)** | 2905.3 MB/s (1744–4089) | +42.7% | 0.37 (1.50c) / 0.22 (0.90c) | 0.29 (0.80c) / 0.44 (1.20c) | 0.99 / 1.16 ms |
| `vless-tls-vision` | **852.3 MB/s (525–1247)** | 483.9 MB/s (405–649) | +76.1% | **1437.3 MB/s (1413–1453)** | 1342.5 MB/s (1249–1380) | +7.1% | 0.95 (1.37c) / 1.17 (1.68c) | 1.07 (1.43c) / 1.22 (1.63c) | 2.69 / 1.79 ms |
| `trojan-tls` | **930.4 MB/s (591–1352)** | 854.0 MB/s (381–1215) | +8.9% | **1561.8 MB/s (1406–1593)** | 1411.9 MB/s (1319–1443) | +10.6% | 0.68 (1.04c) / 1.27 (1.93c) | 1.02 (1.43c) / 1.25 (1.74c) | 2.56 / 1.69 ms |
| `hysteria2` | **42.0 MB/s (31–75)** | 41.9 MB/s (35–47) | +0.4% | **156.8 MB/s (156–170)** | 64.5 MB/s (60–70) | +143.3% | 4.32 (0.69c) / 6.81 (1.08c) | 11.77 (0.76c) / 9.91 (0.64c) | 1.10 / 1.11 ms |
| `snell-v6` | **861.0 MB/s (673–1148)** | 668.9 MB/s (334–1038) | +28.7% | **1756.8 MB/s (1611–1879)** | 1724.5 MB/s (1543–1768) | +1.9% | 0.51 (0.89c) / 1.02 (1.77c) | 1.05 (1.77c) / 0.81 (1.36c) | 1.32 / 1.31 ms |
| `vmess` | **612.0 MB/s (528–1063)** | N/A | N/A | **1198.6 MB/s (1108–1240)** | N/A | N/A | 1.10 (1.30c) / 1.49 (1.76c) | N/A | 1.45 / N/A ms |
| `anytls` | **942.9 MB/s (762–1356)** | N/A | N/A | **1504.5 MB/s (1389–1532)** | N/A | N/A | 0.90 (1.33c) / 1.27 (1.87c) | N/A | 0.92 / N/A ms |
| `tuic` | **56.9 MB/s (47–66)** | N/A | N/A | **158.1 MB/s (155–164)** | N/A | N/A | 4.42 (0.70c) / 7.45 (1.18c) | N/A | 10.98 / N/A ms |
| `http` | **1864.6 MB/s (1260–4640)** | N/A | N/A | **4425.8 MB/s (3892–4447)** | N/A | N/A | 0.15 (0.62c) / 0.41 (1.76c) | N/A | 10.86 / N/A ms |
| `socks` | **1803.9 MB/s (894–3574)** | N/A | N/A | **4408.3 MB/s (3841–4690)** | N/A | N/A | 0.24 (1.06c) / 0.22 (0.95c) | N/A | 1.02 / N/A ms |
