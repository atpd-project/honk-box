## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **669.8 MB/s (640–696)** | 368.7 MB/s (257–450) | +81.7% | **748.6 MB/s (585–758)** | 657.3 MB/s (609–688) | +13.9% | 1.76 (1.23c) / 2.59 (1.81c) | 2.61 (1.69c) / 1.88 (1.22c) | 1.62 / 2.17 ms |
| `ss-chacha20` | **531.0 MB/s (406–560)** | 356.7 MB/s (284–404) | +48.9% | **662.3 MB/s (620–682)** | 571.1 MB/s (561–606) | +16.0% | 2.29 (1.50c) / 2.81 (1.83c) | 2.69 (1.56c) / 2.76 (1.60c) | 1.65 / 2.33 ms |
| `ss-2022` | **837.1 MB/s (743–1141)** | 512.3 MB/s (393–632) | +63.4% | **1321.9 MB/s (1167–1380)** | 1200.6 MB/s (908–1285) | +10.1% | 0.78 (1.02c) / 1.51 (1.98c) | 1.39 (1.61c) / 1.27 (1.47c) | 1.71 / 12.99 ms |
| `vless-plain` | **1379.3 MB/s (1294–2127)** | 885.5 MB/s (363–2258) | +55.8% | **2638.7 MB/s (2358–2779)** | 2127.6 MB/s (1784–2608) | +24.0% | 0.29 (0.76c) / 0.78 (2.03c) | 0.46 (1.01c) / 0.64 (1.38c) | 7.27 / 1.74 ms |
| `vless-tls-vision` | **519.5 MB/s (217–562)** | 446.3 MB/s (368–470) | +16.4% | **793.1 MB/s (737–794)** | 723.5 MB/s (679–750) | +9.6% | 1.59 (1.24c) / 2.37 (1.85c) | 2.39 (1.72c) / 1.85 (1.33c) | 5.05 / 3.38 ms |
| `trojan-tls` | **623.3 MB/s (546–710)** | 473.4 MB/s (347–508) | +31.7% | **794.6 MB/s (729–858)** | 753.5 MB/s (723–771) | +5.5% | 1.59 (1.27c) / 2.10 (1.68c) | 2.47 (1.85c) / 1.69 (1.26c) | 5.60 / 3.13 ms |
| `hysteria2` | **122.6 MB/s (116–137)** | 79.0 MB/s (72–88) | +55.3% | **132.4 MB/s (130–133)** | 116.5 MB/s (115–117) | +13.7% | 7.10 (0.93c) / 13.55 (1.78c) | 15.97 (1.86c) / 11.94 (1.39c) | 1.69 / 1.77 ms |
| `snell-v6` | **780.8 MB/s (641–910)** | 387.1 MB/s (290–405) | +101.7% | **1193.5 MB/s (1131–1232)** | 594.6 MB/s (585–611) | +100.7% | 1.10 (1.31c) / 1.66 (1.97c) | 3.27 (1.95c) / 1.54 (0.92c) | 2.15 / 2.53 ms |
| `vmess` | **520.2 MB/s (483–677)** | 333.7 MB/s (251–388) | +55.9% | **702.1 MB/s (664–721)** | 650.6 MB/s (569–688) | +7.9% | 2.25 (1.56c) / 2.42 (1.68c) | 2.59 (1.63c) / 2.03 (1.27c) | 1.83 / 2.18 ms |
| `anytls` | **651.5 MB/s (493–769)** | 608.6 MB/s (412–626) | +7.1% | **852.1 MB/s (768–872)** | 988.1 MB/s (946–1032) | -13.8% | 1.76 (1.46c) / 1.95 (1.62c) | 1.34 (1.33c) / 1.90 (1.88c) | 1.55 / 1.71 ms |
| `tuic` | **117.8 MB/s (110–120)** | 88.1 MB/s (78–93) | +33.6% | **135.5 MB/s (134–137)** | 118.6 MB/s (117–120) | +14.3% | 6.98 (0.95c) / 12.70 (1.72c) | 15.67 (1.86c) / 11.52 (1.37c) | 1.84 / 1.72 ms |
| `http` | **1941.8 MB/s (1170–2306)** | 1810.2 MB/s (666–2565) | +7.3% | **2536.6 MB/s (1885–2595)** | 2578.8 MB/s (2115–2714) | -1.6% | 0.46 (1.10c) / 0.64 (1.50c) | 0.37 (0.91c) / 0.56 (1.40c) | 1.65 / 1.86 ms |
| `socks` | **2023.6 MB/s (1010–2370)** | 1113.8 MB/s (477–1257) | +81.7% | **2416.3 MB/s (2290–2730)** | 2275.6 MB/s (1769–2695) | +6.2% | 0.46 (1.13c) / 0.66 (1.61c) | 0.39 (0.87c) / 0.68 (1.52c) | 1.97 / 7.39 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.62 / 0.83 ms | 1.62 / 2.17 ms | 12.52 / 26.67 ms |
| `ss-chacha20` | 0.62 / 0.95 ms | 1.65 / 2.33 ms | 1.91 / 16.20 ms |
| `ss-2022` | 0.65 / 11.54 ms | 1.71 / 12.99 ms | 12.61 / 27.50 ms |
| `vless-plain` | 5.90 / 0.73 ms | 7.27 / 1.74 ms | 12.98 / 23.79 ms |
| `vless-tls-vision` | 3.73 / 2.09 ms | 5.05 / 3.38 ms | 16.17 / 26.98 ms |
| `trojan-tls` | 4.15 / 2.04 ms | 5.60 / 3.13 ms | 17.75 / 27.80 ms |
| `hysteria2` | 0.42 / 0.46 ms | 1.69 / 1.77 ms | 12.79 / 24.28 ms |
| `snell-v6` | 0.73 / 0.85 ms | 2.15 / 2.53 ms | 13.19 / 26.83 ms |
| `vmess` | 0.68 / 0.87 ms | 1.83 / 2.18 ms | 12.92 / 26.60 ms |
| `anytls` | 0.43 / 0.50 ms | 1.55 / 1.71 ms | 12.53 / 26.91 ms |
| `tuic` | 0.51 / 0.48 ms | 1.84 / 1.72 ms | 13.08 / 25.97 ms |
| `http` | 0.78 / 0.96 ms | 1.65 / 1.86 ms | 12.77 / 27.82 ms |
| `socks` | 1.25 / 6.58 ms | 1.97 / 7.39 ms | 12.92 / 27.72 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **669.8 MB/s (640–696)** | 698.3 MB/s (465–732) | -4.1% | **748.6 MB/s (585–758)** | 792.7 MB/s (734–813) | -5.6% | 1.76 (1.23c) / 2.59 (1.81c) | 1.85 (1.46c) / 2.27 (1.78c) | 1.62 / 1.63 ms |
| `ss-chacha20` | **531.0 MB/s (406–560)** | 660.2 MB/s (586–707) | -19.6% | **662.3 MB/s (620–682)** | 712.0 MB/s (683–731) | -7.0% | 2.29 (1.50c) / 2.81 (1.83c) | 2.22 (1.58c) / 2.25 (1.60c) | 1.65 / 1.65 ms |
| `ss-2022` | **837.1 MB/s (743–1141)** | 630.0 MB/s (502–1226) | +32.9% | **1321.9 MB/s (1167–1380)** | 1427.1 MB/s (1325–1453) | -7.4% | 0.78 (1.02c) / 1.51 (1.98c) | 1.02 (1.45c) / 1.25 (1.75c) | 1.71 / 14.56 ms |
| `vless-plain` | **1379.3 MB/s (1294–2127)** | 864.7 MB/s (439–1628) | +59.5% | **2638.7 MB/s (2358–2779)** | 2191.2 MB/s (1511–2433) | +20.4% ⚠️ | 0.29 (0.76c) / 0.78 (2.03c) | 0.39 (0.77c) / 0.61 (1.20c) | 7.27 / 1.46 ms |
| `vless-tls-vision` | **519.5 MB/s (217–562)** | 611.4 MB/s (390–791) | -15.0% | **793.1 MB/s (737–794)** | 831.0 MB/s (771–854) | -4.6% | 1.59 (1.24c) / 2.37 (1.85c) | 1.93 (1.59c) / 1.98 (1.63c) | 5.05 / 2.84 ms |
| `trojan-tls` | **623.3 MB/s (546–710)** | 567.2 MB/s (385–791) | +9.9% | **794.6 MB/s (729–858)** | 862.6 MB/s (788–891) | -7.9% | 1.59 (1.27c) / 2.10 (1.68c) | 1.85 (1.58c) / 1.88 (1.60c) | 5.60 / 2.51 ms |
| `hysteria2` | **122.6 MB/s (116–137)** | 95.9 MB/s (83–102) | +27.8% | **132.4 MB/s (130–133)** | 62.1 MB/s (40–67) | +113.0% | 7.10 (0.93c) / 13.55 (1.78c) | 21.24 (1.19c) / 18.36 (1.03c) | 1.69 / 1.83 ms |
| `snell-v6` | **780.8 MB/s (641–910)** | 631.1 MB/s (517–880) | +23.7% | **1193.5 MB/s (1131–1232)** | 1075.7 MB/s (1017–1101) | +11.0% | 1.10 (1.31c) / 1.66 (1.97c) | 1.56 (1.67c) / 1.66 (1.78c) | 2.15 / 2.18 ms |
| `vmess` | **520.2 MB/s (483–677)** | N/A | N/A | **702.1 MB/s (664–721)** | N/A | N/A | 2.25 (1.56c) / 2.42 (1.68c) | N/A | 1.83 / N/A ms |
| `anytls` | **651.5 MB/s (493–769)** | N/A | N/A | **852.1 MB/s (768–872)** | N/A | N/A | 1.76 (1.46c) / 1.95 (1.62c) | N/A | 1.55 / N/A ms |
| `tuic` | **117.8 MB/s (110–120)** | N/A | N/A | **135.5 MB/s (134–137)** | N/A | N/A | 6.98 (0.95c) / 12.70 (1.72c) | N/A | 1.84 / N/A ms |
| `http` | **1941.8 MB/s (1170–2306)** | N/A | N/A | **2536.6 MB/s (1885–2595)** | N/A | N/A | 0.46 (1.10c) / 0.64 (1.50c) | N/A | 1.65 / N/A ms |
| `socks` | **2023.6 MB/s (1010–2370)** | N/A | N/A | **2416.3 MB/s (2290–2730)** | N/A | N/A | 0.46 (1.13c) / 0.66 (1.61c) | N/A | 1.97 / N/A ms |
