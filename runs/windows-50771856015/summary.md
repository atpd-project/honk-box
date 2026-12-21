## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **408.3 MB/s (265–478)** | 302.2 MB/s (257–404) | +35.1% | **436.4 MB/s (366–481)** | 557.6 MB/s (551–580) | -21.7% | 2.69 (1.15c) / 2.86 (1.22c) | 3.30 (1.85c) / 2.25 (1.26c) | 1.97 / 1.93 ms |
| `ss-chacha20` | **391.5 MB/s (366–407)** | 303.5 MB/s (231–362) | +29.0% | **364.2 MB/s (361–418)** | 485.7 MB/s (326–506) | -25.0% | 3.03 (1.15c) / 2.61 (0.99c) | 3.71 (1.55c) / 2.20 (0.92c) | 2.17 / 2.14 ms |
| `ss-2022` | **491.8 MB/s (481–506)** | 546.8 MB/s (382–618) | -10.1% | **744.9 MB/s (632–768)** | 968.9 MB/s (945–1127) | -23.1% ⚠️ | 1.10 (0.78c) / 1.39 (0.99c) | 1.69 (1.71c) / 1.05 (1.06c) | 2.25 / 1.86 ms |
| `vless-plain` | **1238.0 MB/s (709–1258)** | 1828.2 MB/s (1124–1966) | -32.3% | **1483.3 MB/s (1133–1582)** | 1956.5 MB/s (1393–2450) | -24.2% | 0.27 (0.36c) / 0.59 (0.79c) | 0.34 (0.66c) / 0.66 (1.27c) | 2.01 / 1.87 ms |
| `vless-tls-vision` | **368.0 MB/s (302–407)** | 374.1 MB/s (336–393) | -1.6% | **485.6 MB/s (389–492)** | 618.0 MB/s (606–633) | -21.4% ⚠️ | 2.15 (0.98c) / 2.37 (1.09c) | 2.61 (1.61c) / 2.37 (1.46c) | 6.41 / 3.01 ms |
| `trojan-tls` | **382.8 MB/s (349–426)** | 369.0 MB/s (314–389) | +3.7% | **484.1 MB/s (449–527)** | 620.2 MB/s (574–680) | -21.9% ⚠️ | 1.93 (0.94c) / 2.15 (1.04c) | 2.56 (1.59c) / 1.93 (1.20c) | 7.25 / 3.03 ms |
| `hysteria2` | **88.0 MB/s (79–101)** | 91.6 MB/s (85–95) | -4.0% | **78.4 MB/s (57–92)** | 87.2 MB/s (86–88) | -10.1% ⚠️ | 11.82 (0.90c) / 14.67 (1.11c) | 22.24 (1.94c) / 15.21 (1.32c) | 12.14 / 1.89 ms |
| `snell-v6` | **537.3 MB/s (473–577)** | 260.3 MB/s (241–334) | +106.4% | **785.2 MB/s (691–830)** | 492.3 MB/s (481–513) | +59.5% | 1.29 (1.00c) / 1.64 (1.27c) | 4.27 (2.12c) / 1.71 (0.85c) | 2.27 / 2.59 ms |
| `vmess` | **381.8 MB/s (346–404)** | 294.6 MB/s (252–366) | +29.6% | **404.0 MB/s (398–433)** | 552.9 MB/s (521–558) | -26.9% | 2.93 (1.20c) / 2.95 (1.21c) | 3.35 (1.82c) / 2.44 (1.33c) | 2.27 / 1.97 ms |
| `anytls` | **443.0 MB/s (382–460)** | 510.1 MB/s (397–516) | -13.2% | **490.4 MB/s (431–535)** | 899.5 MB/s (866–911) | -45.5% | 2.22 (1.08c) / 2.83 (1.37c) | 1.44 (1.29c) / 1.95 (1.75c) | 1.70 / 1.63 ms |
| `tuic` | **106.5 MB/s (104–114)** | 90.6 MB/s (89–94) | +17.5% | **108.3 MB/s (108–109)** | 87.7 MB/s (87–88) | +23.5% | 8.86 (0.96c) / 16.72 (1.81c) | 21.88 (1.91c) / 14.94 (1.31c) | 1.65 / 1.95 ms |
| `http` | **1348.1 MB/s (776–2302)** | 1392.5 MB/s (1115–1928) | -3.2% | **2569.2 MB/s (2230–2762)** | 2373.7 MB/s (2160–2497) | +8.2% | 0.37 (0.92c) / 0.61 (1.54c) | 0.54 (1.25c) / 0.61 (1.42c) | 1.69 / 1.80 ms |
| `socks` | **1503.7 MB/s (1310–2339)** | 1187.4 MB/s (553–1948) | +26.6% | **2595.9 MB/s (2175–2614)** | 2369.4 MB/s (2090–2442) | +9.6% | 0.41 (1.02c) / 0.56 (1.39c) | 0.37 (0.84c) / 0.39 (0.89c) | 1.71 / 1.85 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.76 / 0.77 ms | 1.97 / 1.93 ms | 12.14 / 2.22 ms |
| `ss-chacha20` | 0.77 / 0.87 ms | 2.17 / 2.14 ms | 2.40 / 27.04 ms |
| `ss-2022` | 0.81 / 0.85 ms | 2.25 / 1.86 ms | 4.25 / 12.72 ms |
| `vless-plain` | 0.72 / 0.78 ms | 2.01 / 1.87 ms | 11.82 / 24.07 ms |
| `vless-tls-vision` | 5.15 / 1.90 ms | 6.41 / 3.01 ms | 17.72 / 19.37 ms |
| `trojan-tls` | 5.93 / 1.94 ms | 7.25 / 3.03 ms | 17.27 / 14.97 ms |
| `hysteria2` | 10.47 / 0.48 ms | 12.14 / 1.89 ms | 12.91 / 2.39 ms |
| `snell-v6` | 0.79 / 0.89 ms | 2.27 / 2.59 ms | 13.02 / 2.82 ms |
| `vmess` | 0.81 / 0.76 ms | 2.27 / 1.97 ms | 12.79 / 12.06 ms |
| `anytls` | 0.48 / 0.48 ms | 1.70 / 1.63 ms | 12.22 / 23.84 ms |
| `tuic` | 0.44 / 0.52 ms | 1.65 / 1.95 ms | 11.73 / 15.35 ms |
| `http` | 0.79 / 0.92 ms | 1.69 / 1.80 ms | 1.80 / 1.88 ms |
| `socks` | 1.17 / 1.29 ms | 1.71 / 1.85 ms | 11.97 / 2.40 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **408.3 MB/s (265–478)** | 497.2 MB/s (378–664) | -17.9% | **436.4 MB/s (366–481)** | 633.9 MB/s (620–689) | -31.1% ⚠️ | 2.69 (1.15c) / 2.86 (1.22c) | 2.71 (1.76c) / 2.37 (1.54c) | 1.97 / 1.76 ms |
| `ss-chacha20` | **391.5 MB/s (366–407)** | 511.9 MB/s (426–547) | -23.5% | **364.2 MB/s (361–418)** | 622.0 MB/s (581–634) | -41.4% ⚠️ | 3.03 (1.15c) / 2.61 (0.99c) | 2.76 (1.68c) / 2.73 (1.67c) | 2.17 / 1.75 ms |
| `ss-2022` | **491.8 MB/s (481–506)** | 775.0 MB/s (509–853) | -36.5% | **744.9 MB/s (632–768)** | 1288.5 MB/s (1163–1329) | -42.2% ⚠️ | 1.10 (0.78c) / 1.39 (0.99c) | 1.20 (1.52c) / 1.12 (1.43c) | 2.25 / 1.79 ms |
| `vless-plain` | **1238.0 MB/s (709–1258)** | 651.5 MB/s (427–1541) | +90.0% | **1483.3 MB/s (1133–1582)** | 2294.4 MB/s (1210–2392) | -35.4% | 0.27 (0.36c) / 0.59 (0.79c) | 0.73 (1.34c) / 0.56 (1.03c) | 2.01 / 1.72 ms |
| `vless-tls-vision` | **368.0 MB/s (302–407)** | 479.8 MB/s (231–727) | -23.3% | **485.6 MB/s (389–492)** | 679.3 MB/s (648–732) | -28.5% ⚠️ | 2.15 (0.98c) / 2.37 (1.09c) | 2.17 (1.48c) / 2.59 (1.76c) | 6.41 / 3.00 ms |
| `trojan-tls` | **382.8 MB/s (349–426)** | 506.2 MB/s (396–599) | -24.4% | **484.1 MB/s (449–527)** | 655.5 MB/s (635–695) | -26.2% ⚠️ | 1.93 (0.94c) / 2.15 (1.04c) | 2.03 (1.33c) / 2.42 (1.59c) | 7.25 / 2.79 ms |
| `hysteria2` | **88.0 MB/s (79–101)** | 69.1 MB/s (63–70) | +27.3% | **78.4 MB/s (57–92)** | 51.8 MB/s (49–52) | +51.4% ⚠️ | 11.82 (0.90c) / 14.67 (1.11c) | 30.05 (1.54c) / 25.22 (1.29c) | 12.14 / 1.81 ms |
| `snell-v6` | **537.3 MB/s (473–577)** | 584.4 MB/s (522–667) | -8.1% | **785.2 MB/s (691–830)** | 979.7 MB/s (878–988) | -19.9% ⚠️ | 1.29 (1.00c) / 1.64 (1.27c) | 1.39 (1.31c) / 1.88 (1.77c) | 2.27 / 2.09 ms |
| `vmess` | **381.8 MB/s (346–404)** | N/A | N/A | **404.0 MB/s (398–433)** | N/A | N/A | 2.93 (1.20c) / 2.95 (1.21c) | N/A | 2.27 / N/A ms |
| `anytls` | **443.0 MB/s (382–460)** | N/A | N/A | **490.4 MB/s (431–535)** | N/A | N/A | 2.22 (1.08c) / 2.83 (1.37c) | N/A | 1.70 / N/A ms |
| `tuic` | **106.5 MB/s (104–114)** | N/A | N/A | **108.3 MB/s (108–109)** | N/A | N/A | 8.86 (0.96c) / 16.72 (1.81c) | N/A | 1.65 / N/A ms |
| `http` | **1348.1 MB/s (776–2302)** | N/A | N/A | **2569.2 MB/s (2230–2762)** | N/A | N/A | 0.37 (0.92c) / 0.61 (1.54c) | N/A | 1.69 / N/A ms |
| `socks` | **1503.7 MB/s (1310–2339)** | N/A | N/A | **2595.9 MB/s (2175–2614)** | N/A | N/A | 0.41 (1.02c) / 0.56 (1.39c) | N/A | 1.71 / N/A ms |
