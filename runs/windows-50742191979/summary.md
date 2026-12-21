## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **680.0 MB/s (620–917)** | 365.3 MB/s (331–464) | +86.2% | **910.2 MB/s (877–938)** | 555.4 MB/s (521–582) | +63.9% ⚠️ | 1.93 (1.74c) / 1.44 (1.30c) | 2.44 (1.35c) / 1.37 (0.76c) | 1.28 / 1.55 ms |
| `ss-chacha20` | **654.0 MB/s (563–760)** | 326.4 MB/s (280–396) | +100.3% | **833.5 MB/s (776–858)** | 531.1 MB/s (498–541) | +56.9% ⚠️ | 1.88 (1.55c) / 2.17 (1.79c) | 2.61 (1.36c) / 1.51 (0.79c) | 1.32 / 1.57 ms |
| `ss-2022` | **899.7 MB/s (714–1173)** | 501.1 MB/s (369–910) | +79.5% | **1316.4 MB/s (1117–1392)** | 1042.5 MB/s (930–1280) | +26.3% | 0.66 (0.85c) / 0.95 (1.22c) | 0.95 (1.00c) / 0.85 (0.90c) | 1.40 / 1.55 ms |
| `vless-plain` | **872.8 MB/s (724–1854)** | 735.9 MB/s (457–1294) | +18.6% | **2925.2 MB/s (2379–3096)** | 2072.4 MB/s (1608–2423) | +41.1% | 0.20 (0.55c) / 0.59 (1.65c) | 0.41 (0.81c) / 0.39 (0.76c) | 1.31 / 1.48 ms |
| `vless-tls-vision` | **634.9 MB/s (558–791)** | 462.6 MB/s (378–499) | +37.2% | **942.9 MB/s (743–1004)** | 615.8 MB/s (454–665) | +53.1% ⚠️ | 1.44 (1.31c) / 1.73 (1.58c) | 1.76 (1.02c) / 1.64 (0.95c) | 3.87 / 2.69 ms |
| `trojan-tls` | **592.6 MB/s (468–787)** | 516.8 MB/s (382–551) | +14.7% | **942.6 MB/s (677–1003)** | 662.0 MB/s (631–703) | +42.4% | 1.59 (1.37c) / 1.39 (1.20c) | 1.90 (1.26c) / 1.42 (0.94c) | 3.83 / 2.45 ms |
| `hysteria2` | **117.5 MB/s (109–129)** | 141.2 MB/s (126–147) | -16.8% | **111.6 MB/s (107–117)** | 136.0 MB/s (135–141) | -17.9% | 8.01 (0.90c) / 10.43 (1.17c) | 11.84 (1.63c) / 8.23 (1.13c) | 1.57 / 1.38 ms |
| `snell-v6` | **743.4 MB/s (545–821)** | 400.1 MB/s (350–480) | +85.8% | **1017.7 MB/s (984–1171)** | 693.8 MB/s (649–734) | +46.7% | 0.88 (0.92c) / 1.37 (1.44c) | 2.61 (1.81c) / 1.29 (0.90c) | 1.64 / 1.73 ms |
| `vmess` | **563.5 MB/s (464–594)** | 331.7 MB/s (267–526) | +69.9% | **576.2 MB/s (565–585)** | 766.7 MB/s (686–804) | -24.8% ⚠️ | 1.90 (1.10c) / 2.12 (1.22c) | 2.29 (1.74c) / 1.85 (1.40c) | 11.47 / 1.51 ms |
| `anytls` | **516.0 MB/s (480–644)** | 732.0 MB/s (716–745) | -29.5% | **735.8 MB/s (686–786)** | 1215.4 MB/s (1119–1317) | -39.5% ⚠️ | 1.51 (1.11c) / 1.64 (1.19c) | 0.98 (1.19c) / 1.61 (1.97c) | 1.34 / 1.22 ms |
| `tuic` | **133.2 MB/s (123–154)** | 67.5 MB/s (58–75) | +97.3% | **125.2 MB/s (115–128)** | 133.7 MB/s (133–136) | -6.3% ⚠️ | 7.54 (0.92c) / 10.40 (1.27c) | 14.48 (1.94c) / 9.35 (1.25c) | 1.53 / 1.43 ms |
| `http` | **1979.7 MB/s (1468–1996)** | 1478.1 MB/s (505–3031) | +33.9% | **2462.1 MB/s (2406–2805)** | 3210.3 MB/s (2143–3291) | -23.3% | 0.27 (0.68c) / 0.59 (1.47c) | 0.39 (1.12c) / 0.46 (1.33c) | 1.64 / 1.38 ms |
| `socks` | **1751.2 MB/s (1585–2868)** | 1281.4 MB/s (716–3108) | +36.7% | **2402.8 MB/s (2035–2929)** | 2542.8 MB/s (2282–3324) | -5.5% | 0.24 (0.59c) / 0.54 (1.29c) | 0.34 (0.90c) / 0.44 (1.16c) | 1.42 / 1.40 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.49 / 0.64 ms | 1.28 / 1.55 ms | 1.37 / 23.75 ms |
| `ss-chacha20` | 0.49 / 0.65 ms | 1.32 / 1.57 ms | 11.65 / 15.79 ms |
| `ss-2022` | 0.54 / 0.69 ms | 1.40 / 1.55 ms | 11.44 / 15.71 ms |
| `vless-plain` | 0.51 / 0.66 ms | 1.31 / 1.48 ms | 11.18 / 1.61 ms |
| `vless-tls-vision` | 3.04 / 1.71 ms | 3.87 / 2.69 ms | 14.25 / 18.56 ms |
| `trojan-tls` | 3.03 / 1.59 ms | 3.83 / 2.45 ms | 14.14 / 3.02 ms |
| `hysteria2` | 0.38 / 0.39 ms | 1.57 / 1.38 ms | 11.94 / 21.11 ms |
| `snell-v6` | 0.57 / 0.58 ms | 1.64 / 1.73 ms | 1.77 / 24.47 ms |
| `vmess` | 10.46 / 0.59 ms | 11.47 / 1.51 ms | 11.95 / 27.20 ms |
| `anytls` | 0.40 / 0.38 ms | 1.34 / 1.22 ms | 11.64 / 22.13 ms |
| `tuic` | 0.42 / 0.39 ms | 1.53 / 1.43 ms | 11.73 / 16.39 ms |
| `http` | 0.75 / 0.69 ms | 1.64 / 1.38 ms | 11.92 / 15.72 ms |
| `socks` | 0.94 / 1.01 ms | 1.42 / 1.40 ms | 11.79 / 21.01 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **680.0 MB/s (620–917)** | 641.4 MB/s (370–891) | +6.0% | **910.2 MB/s (877–938)** | 959.9 MB/s (889–987) | -5.2% | 1.93 (1.74c) / 1.44 (1.30c) | 1.83 (1.74c) / 1.49 (1.41c) | 1.28 / 1.29 ms |
| `ss-chacha20` | **654.0 MB/s (563–760)** | 770.7 MB/s (486–814) | -15.1% | **833.5 MB/s (776–858)** | 849.0 MB/s (796–861) | -1.8% | 1.88 (1.55c) / 2.17 (1.79c) | 2.05 (1.71c) / 1.61 (1.34c) | 1.32 / 1.29 ms |
| `ss-2022` | **899.7 MB/s (714–1173)** | 551.3 MB/s (470–1123) | +63.2% | **1316.4 MB/s (1117–1392)** | 1698.5 MB/s (1621–1731) | -22.5% ⚠️ | 0.66 (0.85c) / 0.95 (1.22c) | 0.81 (1.35c) / 0.93 (1.56c) | 1.40 / 1.31 ms |
| `vless-plain` | **872.8 MB/s (724–1854)** | 801.9 MB/s (403–2283) | +8.8% | **2925.2 MB/s (2379–3096)** | 3115.6 MB/s (1914–3245) | -6.1% | 0.20 (0.55c) / 0.59 (1.65c) | 0.39 (1.08c) / 0.37 (1.01c) | 1.31 / 1.23 ms |
| `vless-tls-vision` | **634.9 MB/s (558–791)** | 515.6 MB/s (370–687) | +23.1% | **942.9 MB/s (743–1004)** | 987.6 MB/s (948–1021) | -4.5% | 1.44 (1.31c) / 1.73 (1.58c) | 1.34 (1.32c) / 1.95 (1.93c) | 3.87 / 2.03 ms |
| `trojan-tls` | **592.6 MB/s (468–787)** | 908.0 MB/s (609–945) | -34.7% | **942.6 MB/s (677–1003)** | 945.9 MB/s (934–1022) | -0.4% | 1.59 (1.37c) / 1.39 (1.20c) | 1.49 (1.44c) / 1.81 (1.75c) | 3.83 / 1.97 ms |
| `hysteria2` | **117.5 MB/s (109–129)** | 92.6 MB/s (79–112) | +26.8% | **111.6 MB/s (107–117)** | 75.6 MB/s (72–77) | +47.7% | 8.01 (0.90c) / 10.43 (1.17c) | 17.46 (1.31c) / 14.94 (1.12c) | 1.57 / 1.30 ms |
| `snell-v6` | **743.4 MB/s (545–821)** | 526.9 MB/s (391–1014) | +41.1% | **1017.7 MB/s (984–1171)** | 1346.9 MB/s (1148–1353) | -24.4% ⚠️ | 0.88 (0.92c) / 1.37 (1.44c) | 1.05 (1.36c) / 1.51 (1.95c) | 1.64 / 1.50 ms |
| `vmess` | **563.5 MB/s (464–594)** | N/A | N/A | **576.2 MB/s (565–585)** | N/A | N/A | 1.90 (1.10c) / 2.12 (1.22c) | N/A | 11.47 / N/A ms |
| `anytls` | **516.0 MB/s (480–644)** | N/A | N/A | **735.8 MB/s (686–786)** | N/A | N/A | 1.51 (1.11c) / 1.64 (1.19c) | N/A | 1.34 / N/A ms |
| `tuic` | **133.2 MB/s (123–154)** | N/A | N/A | **125.2 MB/s (115–128)** | N/A | N/A | 7.54 (0.92c) / 10.40 (1.27c) | N/A | 1.53 / N/A ms |
| `http` | **1979.7 MB/s (1468–1996)** | N/A | N/A | **2462.1 MB/s (2406–2805)** | N/A | N/A | 0.27 (0.68c) / 0.59 (1.47c) | N/A | 1.64 / N/A ms |
| `socks` | **1751.2 MB/s (1585–2868)** | N/A | N/A | **2402.8 MB/s (2035–2929)** | N/A | N/A | 0.24 (0.59c) / 0.54 (1.29c) | N/A | 1.42 / N/A ms |
