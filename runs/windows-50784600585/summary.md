## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.19 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **644.7 MB/s (559–910)** | 339.7 MB/s (298–509) | +89.8% | **909.9 MB/s (852–926)** | 798.6 MB/s (755–813) | +13.9% | 1.59 (1.43c) / 1.88 (1.70c) | 2.10 (1.66c) / 1.64 (1.30c) | 1.30 / 1.54 ms |
| `ss-chacha20` | **581.3 MB/s (437–768)** | 416.6 MB/s (364–469) | +39.5% | **825.8 MB/s (782–853)** | 713.8 MB/s (700–734) | +15.7% | 1.85 (1.52c) / 2.32 (1.89c) | 2.59 (1.85c) / 1.83 (1.31c) | 1.30 / 1.60 ms |
| `ss-2022` | **796.8 MB/s (705–1258)** | 565.9 MB/s (509–1003) | +40.8% | **1692.3 MB/s (1373–1733)** | 1340.5 MB/s (1305–1536) | +26.2% | 0.81 (1.30c) / 1.27 (2.05c) | 1.05 (1.46c) / 1.00 (1.39c) | 1.31 / 14.46 ms |
| `vless-plain` | **2857.9 MB/s (1577–3369)** | 1411.8 MB/s (663–2070) | +102.4% | **3371.4 MB/s (2709–3498)** | 3109.5 MB/s (2809–3245) | +8.4% | 0.29 (0.92c) / 0.51 (1.62c) | 0.37 (1.12c) / 0.56 (1.72c) | 1.20 / 1.38 ms |
| `vless-tls-vision` | **842.5 MB/s (513–912)** | 430.5 MB/s (340–532) | +95.7% | **1006.9 MB/s (977–1030)** | 835.5 MB/s (755–904) | +20.5% | 1.27 (1.27c) / 1.88 (1.88c) | 2.10 (1.76c) / 1.51 (1.27c) | 3.67 / 2.42 ms |
| `trojan-tls` | **687.4 MB/s (657–862)** | 545.3 MB/s (433–549) | +26.1% | **1070.2 MB/s (1020–1097)** | 883.6 MB/s (766–904) | +21.1% | 1.22 (1.30c) / 1.47 (1.55c) | 1.90 (1.63c) / 1.61 (1.38c) | 3.71 / 2.30 ms |
| `hysteria2` | **152.3 MB/s (109–159)** | 68.6 MB/s (63–79) | +121.9% | **161.0 MB/s (156–163)** | 133.4 MB/s (131–134) | +20.6% | 5.91 (0.94c) / 9.77 (1.56c) | 13.77 (1.83c) / 9.47 (1.26c) | 1.27 / 1.43 ms |
| `snell-v6` | **895.1 MB/s (868–1107)** | 350.8 MB/s (314–377) | +155.2% | **1493.8 MB/s (1385–1575)** | 610.4 MB/s (521–706) | +144.7% | 0.90 (1.35c) / 1.39 (2.07c) | 3.22 (1.91c) / 1.20 (0.71c) | 1.49 / 1.87 ms |
| `vmess` | **453.2 MB/s (421–797)** | 312.6 MB/s (179–496) | +45.0% | **875.8 MB/s (819–886)** | 694.9 MB/s (553–746) | +26.0% | 1.81 (1.56c) / 2.03 (1.75c) | 2.34 (1.57c) / 1.47 (0.98c) | 1.30 / 1.65 ms |
| `anytls` | **748.2 MB/s (667–864)** | 526.3 MB/s (494–734) | +42.2% | **1045.9 MB/s (976–1057)** | 1053.9 MB/s (952–1209) | -0.8% | 1.42 (1.46c) / 1.64 (1.69c) | 1.07 (1.14c) / 1.42 (1.51c) | 1.12 / 1.32 ms |
| `tuic` | **117.4 MB/s (113–121)** | 81.4 MB/s (72–88) | +44.2% | **153.8 MB/s (151–155)** | 134.7 MB/s (129–137) | +14.1% | 6.13 (0.94c) / 10.86 (1.66c) | 11.72 (1.56c) / 9.01 (1.20c) | 1.21 / 1.51 ms |
| `http` | **2497.4 MB/s (2153–3012)** | 499.6 MB/s (404–1612) | +399.9% | **2961.3 MB/s (2770–3413)** | 1743.4 MB/s (1410–2285) | +69.9% ⚠️ | 0.32 (0.96c) / 0.54 (1.63c) | 0.37 (0.65c) / 0.56 (0.99c) | 1.23 / 1.54 ms |
| `socks` | **1577.3 MB/s (1223–3276)** | 618.8 MB/s (510–1823) | +154.9% | **2829.6 MB/s (2325–3460)** | 2403.4 MB/s (1510–2483) | +17.7% | 0.37 (1.02c) / 0.44 (1.23c) | 0.46 (0.96c) / 0.27 (0.55c) | 1.27 / 1.57 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.51 / 0.65 ms | 1.30 / 1.54 ms | 12.00 / 25.74 ms |
| `ss-chacha20` | 0.49 / 0.66 ms | 1.30 / 1.60 ms | 1.51 / 26.01 ms |
| `ss-2022` | 0.51 / 13.52 ms | 1.31 / 14.46 ms | 12.21 / 16.13 ms |
| `vless-plain` | 0.47 / 0.58 ms | 1.20 / 1.38 ms | 1.29 / 15.74 ms |
| `vless-tls-vision` | 2.95 / 1.54 ms | 3.67 / 2.42 ms | 4.02 / 26.73 ms |
| `trojan-tls` | 2.99 / 1.53 ms | 3.71 / 2.30 ms | 14.25 / 19.41 ms |
| `hysteria2` | 0.31 / 0.39 ms | 1.27 / 1.43 ms | 11.22 / 25.50 ms |
| `snell-v6` | 0.54 / 0.63 ms | 1.49 / 1.87 ms | 11.93 / 23.69 ms |
| `vmess` | 0.48 / 0.66 ms | 1.30 / 1.65 ms | 11.24 / 26.29 ms |
| `anytls` | 0.29 / 0.41 ms | 1.12 / 1.32 ms | 11.75 / 15.56 ms |
| `tuic` | 0.34 / 0.41 ms | 1.21 / 1.51 ms | 1.67 / 17.16 ms |
| `http` | 0.59 / 0.77 ms | 1.23 / 1.54 ms | 1.29 / 16.44 ms |
| `socks` | 0.83 / 1.05 ms | 1.27 / 1.57 ms | 1.31 / 17.12 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **644.7 MB/s (559–910)** | 562.4 MB/s (418–900) | +14.6% | **909.9 MB/s (852–926)** | 866.9 MB/s (778–934) | +5.0% | 1.59 (1.43c) / 1.88 (1.70c) | 1.44 (1.24c) / 1.95 (1.67c) | 1.30 / 1.60 ms |
| `ss-chacha20` | **581.3 MB/s (437–768)** | 543.7 MB/s (413–636) | +6.9% | **825.8 MB/s (782–853)** | 595.1 MB/s (419–694) | +38.8% ⚠️ | 1.85 (1.52c) / 2.32 (1.89c) | 1.88 (1.06c) / 2.05 (1.15c) | 1.30 / 13.13 ms |
| `ss-2022` | **796.8 MB/s (705–1258)** | 641.0 MB/s (576–1110) | +24.3% | **1692.3 MB/s (1373–1733)** | 1245.4 MB/s (1044–1332) | +35.9% ⚠️ | 0.81 (1.30c) / 1.27 (2.05c) | 0.83 (1.00c) / 1.00 (1.21c) | 1.31 / 1.69 ms |
| `vless-plain` | **2857.9 MB/s (1577–3369)** | 1031.6 MB/s (718–1851) | +177.0% | **3371.4 MB/s (2709–3498)** | 2334.1 MB/s (1741–2434) | +44.4% ⚠️ | 0.29 (0.92c) / 0.51 (1.62c) | 0.37 (0.80c) / 0.41 (0.90c) | 1.20 / 1.39 ms |
| `vless-tls-vision` | **842.5 MB/s (513–912)** | 511.9 MB/s (396–755) | +64.6% | **1006.9 MB/s (977–1030)** | 951.8 MB/s (826–974) | +5.8% | 1.27 (1.27c) / 1.88 (1.88c) | 1.59 (1.46c) / 1.83 (1.68c) | 3.67 / 2.05 ms |
| `trojan-tls` | **687.4 MB/s (657–862)** | 584.2 MB/s (412–813) | +17.7% | **1070.2 MB/s (1020–1097)** | 917.8 MB/s (742–982) | +16.6% | 1.22 (1.30c) / 1.47 (1.55c) | 1.29 (1.12c) / 2.03 (1.75c) | 3.71 / 2.05 ms |
| `hysteria2` | **152.3 MB/s (109–159)** | 95.4 MB/s (83–104) | +59.6% | **161.0 MB/s (156–163)** | 72.3 MB/s (68–76) | +122.6% | 5.91 (0.94c) / 9.77 (1.56c) | 16.97 (1.24c) / 14.75 (1.08c) | 1.27 / 1.69 ms |
| `snell-v6` | **895.1 MB/s (868–1107)** | 737.6 MB/s (644–909) | +21.4% | **1493.8 MB/s (1385–1575)** | 1172.4 MB/s (882–1207) | +27.4% | 0.90 (1.35c) / 1.39 (2.07c) | 1.22 (1.33c) / 1.51 (1.64c) | 1.49 / 1.65 ms |
| `vmess` | **453.2 MB/s (421–797)** | N/A | N/A | **875.8 MB/s (819–886)** | N/A | N/A | 1.81 (1.56c) / 2.03 (1.75c) | N/A | 1.30 / N/A ms |
| `anytls` | **748.2 MB/s (667–864)** | N/A | N/A | **1045.9 MB/s (976–1057)** | N/A | N/A | 1.42 (1.46c) / 1.64 (1.69c) | N/A | 1.12 / N/A ms |
| `tuic` | **117.4 MB/s (113–121)** | N/A | N/A | **153.8 MB/s (151–155)** | N/A | N/A | 6.13 (0.94c) / 10.86 (1.66c) | N/A | 1.21 / N/A ms |
| `http` | **2497.4 MB/s (2153–3012)** | N/A | N/A | **2961.3 MB/s (2770–3413)** | N/A | N/A | 0.32 (0.96c) / 0.54 (1.63c) | N/A | 1.23 / N/A ms |
| `socks` | **1577.3 MB/s (1223–3276)** | N/A | N/A | **2829.6 MB/s (2325–3460)** | N/A | N/A | 0.37 (1.02c) / 0.44 (1.23c) | N/A | 1.27 / N/A ms |
