## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **478.7 MB/s (371–567)** | 294.2 MB/s (276–307) | +62.7% | **659.5 MB/s (597–683)** | 616.0 MB/s (555–655) | +7.1% | 2.05 (1.33c) / 2.39 (1.55c) | 2.69 (1.63c) / 1.83 (1.11c) | 1.90 / 1.92 ms |
| `ss-chacha20` | **427.9 MB/s (349–462)** | 290.0 MB/s (221–355) | +47.6% | **505.8 MB/s (470–517)** | 401.7 MB/s (352–496) | +25.9% | 2.54 (1.27c) / 2.93 (1.46c) | 3.64 (1.46c) / 2.22 (0.89c) | 1.99 / 2.16 ms |
| `ss-2022` | **718.6 MB/s (526–779)** | 411.0 MB/s (339–825) | +74.9% | **1110.0 MB/s (1074–1147)** | 1142.5 MB/s (1010–1200) | -2.8% | 1.17 (1.31c) / 1.15 (1.28c) | 1.42 (1.57c) / 1.25 (1.38c) | 1.81 / 2.10 ms |
| `vless-plain` | **1046.6 MB/s (736–1148)** | 563.3 MB/s (399–660) | +85.8% | **1315.7 MB/s (1093–1567)** | 1386.0 MB/s (1332–1762) | -5.1% | 0.41 (0.54c) / 0.81 (1.05c) | 0.78 (1.16c) / 0.71 (1.05c) | 1.94 / 2.01 ms |
| `vless-tls-vision` | **364.7 MB/s (293–381)** | 404.6 MB/s (350–427) | -9.9% | **519.7 MB/s (443–557)** | 531.5 MB/s (461–648) | -2.2% | 2.03 (1.00c) / 2.08 (1.03c) | 2.64 (1.42c) / 1.83 (0.99c) | 5.07 / 3.46 ms |
| `trojan-tls` | **500.9 MB/s (442–564)** | 423.0 MB/s (276–447) | +18.4% | **561.1 MB/s (513–606)** | 468.7 MB/s (421–512) | +19.7% | 1.73 (0.97c) / 2.08 (1.17c) | 2.44 (1.14c) / 1.95 (0.91c) | 4.89 / 3.40 ms |
| `hysteria2` | **91.0 MB/s (81–111)** | 116.6 MB/s (115–120) | -22.0% | **92.2 MB/s (76–115)** | 104.9 MB/s (105–107) | -12.1% | 10.06 (0.93c) / 13.96 (1.29c) | 11.79 (1.24c) / 10.08 (1.06c) | 1.91 / 2.04 ms |
| `snell-v6` | **803.4 MB/s (532–828)** | 283.7 MB/s (268–324) | +183.2% | **815.2 MB/s (670–997)** | 383.3 MB/s (372–395) | +112.7% | 1.15 (0.94c) / 1.71 (1.40c) | 3.73 (1.43c) / 1.76 (0.67c) | 2.23 / 2.44 ms |
| `vmess` | **489.1 MB/s (249–598)** | 282.9 MB/s (240–363) | +72.9% | **536.4 MB/s (459–700)** | 440.9 MB/s (391–494) | +21.7% | 2.32 (1.25c) / 2.95 (1.60c) | 3.03 (1.33c) / 1.98 (0.87c) | 1.63 / 2.14 ms |
| `anytls` | **706.6 MB/s (385–744)** | 440.5 MB/s (438–616) | +60.4% | **736.3 MB/s (728–790)** | 678.2 MB/s (629–748) | +8.6% ⚠️ | 1.59 (1.19c) / 2.37 (1.77c) | 1.56 (1.07c) / 1.49 (1.02c) | 1.33 / 1.67 ms |
| `tuic` | **111.1 MB/s (107–121)** | 115.5 MB/s (113–121) | -3.9% | **121.0 MB/s (121–125)** | 106.0 MB/s (106–107) | +14.1% | 7.89 (0.96c) / 14.11 (1.72c) | 11.84 (1.26c) / 9.96 (1.06c) | 1.51 / 2.32 ms |
| `http` | **1628.6 MB/s (668–1919)** | 633.4 MB/s (475–886) | +157.1% | **2027.6 MB/s (1871–2138)** | 1259.8 MB/s (986–1542) | +60.9% ⚠️ | 0.59 (1.19c) / 0.78 (1.58c) | 0.41 (0.52c) / 0.85 (1.06c) | 1.57 / 1.95 ms |
| `socks` | **1185.1 MB/s (1012–1957)** | 485.4 MB/s (398–767) | +144.1% | **2069.0 MB/s (2046–2082)** | 1368.4 MB/s (1080–1412) | +51.2% ⚠️ | 0.56 (1.16c) / 0.78 (1.61c) | 0.64 (0.82c) / 0.83 (1.07c) | 1.69 / 2.06 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.71 / 0.76 ms | 1.90 / 1.92 ms | 12.30 / 20.82 ms |
| `ss-chacha20` | 0.74 / 0.88 ms | 1.99 / 2.16 ms | 12.25 / 26.37 ms |
| `ss-2022` | 0.67 / 0.95 ms | 1.81 / 2.10 ms | 12.74 / 25.78 ms |
| `vless-plain` | 0.67 / 0.85 ms | 1.94 / 2.01 ms | 12.54 / 16.56 ms |
| `vless-tls-vision` | 3.83 / 2.32 ms | 5.07 / 3.46 ms | 18.27 / 23.92 ms |
| `trojan-tls` | 3.78 / 2.14 ms | 4.89 / 3.40 ms | 16.16 / 23.11 ms |
| `hysteria2` | 0.50 / 0.60 ms | 1.91 / 2.04 ms | 12.60 / 25.43 ms |
| `snell-v6` | 0.82 / 0.82 ms | 2.23 / 2.44 ms | 12.92 / 17.13 ms |
| `vmess` | 0.62 / 0.84 ms | 1.63 / 2.14 ms | 12.15 / 20.09 ms |
| `anytls` | 0.38 / 0.53 ms | 1.33 / 1.67 ms | 1.43 / 17.66 ms |
| `tuic` | 0.41 / 0.62 ms | 1.51 / 2.32 ms | 11.74 / 27.31 ms |
| `http` | 0.72 / 0.98 ms | 1.57 / 1.95 ms | 11.38 / 27.09 ms |
| `socks` | 1.14 / 1.41 ms | 1.69 / 2.06 ms | 12.40 / 25.75 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **478.7 MB/s (371–567)** | 504.3 MB/s (385–551) | -5.1% | **659.5 MB/s (597–683)** | 448.1 MB/s (396–482) | +47.2% | 2.05 (1.33c) / 2.39 (1.55c) | 2.20 (0.97c) / 2.71 (1.20c) | 1.90 / 2.14 ms |
| `ss-chacha20` | **427.9 MB/s (349–462)** | 407.0 MB/s (325–455) | +5.1% | **505.8 MB/s (470–517)** | 384.2 MB/s (359–418) | +31.6% | 2.54 (1.27c) / 2.93 (1.46c) | 2.66 (1.04c) / 2.83 (1.10c) | 1.99 / 2.35 ms |
| `ss-2022` | **718.6 MB/s (526–779)** | 771.2 MB/s (440–789) | -6.8% | **1110.0 MB/s (1074–1147)** | 927.6 MB/s (806–986) | +19.7% | 1.17 (1.31c) / 1.15 (1.28c) | 1.07 (0.97c) / 1.42 (1.27c) | 1.81 / 2.22 ms |
| `vless-plain` | **1046.6 MB/s (736–1148)** | 799.1 MB/s (668–1075) | +31.0% | **1315.7 MB/s (1093–1567)** | 1326.9 MB/s (1065–1427) | -0.8% | 0.41 (0.54c) / 0.81 (1.05c) | 0.61 (0.79c) / 0.81 (1.04c) | 1.94 / 1.96 ms |
| `vless-tls-vision` | **364.7 MB/s (293–381)** | 463.1 MB/s (338–542) | -21.3% | **519.7 MB/s (443–557)** | 472.0 MB/s (451–489) | +10.1% | 2.03 (1.00c) / 2.08 (1.03c) | 2.00 (0.94c) / 2.39 (1.12c) | 5.07 / 3.13 ms |
| `trojan-tls` | **500.9 MB/s (442–564)** | 505.8 MB/s (377–620) | -1.0% | **561.1 MB/s (513–606)** | 517.8 MB/s (503–542) | +8.3% | 1.73 (0.97c) / 2.08 (1.17c) | 1.90 (1.00c) / 2.47 (1.29c) | 4.89 / 3.01 ms |
| `hysteria2` | **91.0 MB/s (81–111)** | 84.3 MB/s (58–95) | +7.9% | **92.2 MB/s (76–115)** | 51.9 MB/s (51–61) | +77.6% | 10.06 (0.93c) / 13.96 (1.29c) | 21.41 (1.16c) / 18.48 (1.00c) | 1.91 / 1.79 ms |
| `snell-v6` | **803.4 MB/s (532–828)** | 753.0 MB/s (529–792) | +6.7% | **815.2 MB/s (670–997)** | 1007.2 MB/s (917–1021) | -19.1% | 1.15 (0.94c) / 1.71 (1.40c) | 1.34 (1.32c) / 1.71 (1.68c) | 2.23 / 1.90 ms |
| `vmess` | **489.1 MB/s (249–598)** | N/A | N/A | **536.4 MB/s (459–700)** | N/A | N/A | 2.32 (1.25c) / 2.95 (1.60c) | N/A | 1.63 / N/A ms |
| `anytls` | **706.6 MB/s (385–744)** | N/A | N/A | **736.3 MB/s (728–790)** | N/A | N/A | 1.59 (1.19c) / 2.37 (1.77c) | N/A | 1.33 / N/A ms |
| `tuic` | **111.1 MB/s (107–121)** | N/A | N/A | **121.0 MB/s (121–125)** | N/A | N/A | 7.89 (0.96c) / 14.11 (1.72c) | N/A | 1.51 / N/A ms |
| `http` | **1628.6 MB/s (668–1919)** | N/A | N/A | **2027.6 MB/s (1871–2138)** | N/A | N/A | 0.59 (1.19c) / 0.78 (1.58c) | N/A | 1.57 / N/A ms |
| `socks` | **1185.1 MB/s (1012–1957)** | N/A | N/A | **2069.0 MB/s (2046–2082)** | N/A | N/A | 0.56 (1.16c) / 0.78 (1.61c) | N/A | 1.69 / N/A ms |
