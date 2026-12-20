## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.83 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **660.1 MB/s (488–758)** | 279.3 MB/s (200–317) | +136.3% | **747.6 MB/s (686–790)** | 650.1 MB/s (587–659) | +15.0% | 1.47 (1.08c) / 2.49 (1.83c) | 2.66 (1.69c) / 1.83 (1.16c) | 2.50 / 15.36 ms |
| `ss-chacha20` | **494.3 MB/s (446–510)** | 268.1 MB/s (217–297) | +84.4% | **546.5 MB/s (489–589)** | 543.5 MB/s (522–561) | +0.5% | 2.25 (1.22c) / 2.64 (1.44c) | 3.27 (1.77c) / 2.29 (1.24c) | 2.55 / 2.84 ms |
| `ss-2022` | **676.4 MB/s (644–1159)** | 566.0 MB/s (427–622) | +19.5% | **1120.5 MB/s (960–1165)** | 1100.0 MB/s (920–1126) | +1.9% | 0.95 (1.02c) / 1.44 (1.54c) | 1.25 (1.31c) / 1.00 (1.06c) | 2.36 / 15.42 ms |
| `vless-plain` | **1539.8 MB/s (805–1782)** | 704.1 MB/s (308–1620) | +118.7% | **1967.4 MB/s (1729–1998)** | 1615.0 MB/s (1294–1782) | +21.8% | 0.39 (0.74c) / 0.78 (1.48c) | 0.73 (1.15c) / 0.64 (0.99c) | 2.11 / 14.62 ms |
| `vless-tls-vision` | **517.6 MB/s (472–715)** | 500.8 MB/s (263–526) | +3.4% | **781.0 MB/s (743–801)** | 701.1 MB/s (636–752) | +11.4% | 1.49 (1.16c) / 2.25 (1.74c) | 2.66 (1.87c) / 1.51 (1.06c) | 15.77 / 4.11 ms |
| `trojan-tls` | **700.6 MB/s (415–780)** | 412.7 MB/s (373–562) | +69.8% | **808.9 MB/s (731–849)** | 703.4 MB/s (634–765) | +15.0% | 1.64 (1.31c) / 1.98 (1.59c) | 2.25 (1.57c) / 1.78 (1.24c) | 16.49 / 10.10 ms |
| `hysteria2` | **115.2 MB/s (112–118)** | 100.0 MB/s (99–102) | +15.2% | **129.3 MB/s (128–134)** | 125.8 MB/s (117–126) | +2.9% | 7.45 (0.97c) / 13.33 (1.73c) | 13.23 (1.62c) / 9.79 (1.20c) | 3.60 / 15.06 ms |
| `snell-v6` | **812.2 MB/s (689–902)** | 372.1 MB/s (215–440) | +118.3% | **1048.9 MB/s (937–1094)** | 549.9 MB/s (544–567) | +90.8% | 1.12 (1.15c) / 1.61 (1.65c) | 3.49 (1.94c) / 1.59 (0.88c) | 2.65 / 15.77 ms |
| `vmess` | **517.6 MB/s (493–599)** | 296.3 MB/s (228–358) | +74.7% | **671.4 MB/s (632–696)** | 635.0 MB/s (571–656) | +5.7% | 1.90 (1.27c) / 2.69 (1.79c) | 2.47 (1.55c) / 2.05 (1.29c) | 2.29 / 14.53 ms |
| `anytls` | **713.4 MB/s (503–768)** | 512.0 MB/s (471–690) | +39.3% | **779.4 MB/s (727–811)** | 918.9 MB/s (900–1026) | -15.2% | 1.64 (1.27c) / 2.44 (1.90c) | 1.27 (1.20c) / 2.00 (1.89c) | 2.11 / 7.82 ms |
| `tuic` | **120.6 MB/s (119–129)** | 100.7 MB/s (95–107) | +19.8% | **129.5 MB/s (127–130)** | 124.9 MB/s (124–126) | +3.7% | 7.35 (0.95c) / 12.65 (1.63c) | 14.50 (1.82c) / 10.62 (1.33c) | 2.60 / 15.62 ms |
| `http` | **1241.2 MB/s (546–1779)** | 656.8 MB/s (609–1477) | +89.0% | **1703.7 MB/s (1557–1880)** | 1792.1 MB/s (1714–1895) | -4.9% | 0.46 (0.80c) / 0.93 (1.60c) | 0.68 (1.23c) / 0.68 (1.23c) | 2.25 / 7.93 ms |
| `socks` | **805.9 MB/s (617–1586)** | 644.1 MB/s (446–781) | +25.1% | **1686.8 MB/s (1577–1843)** | 1740.9 MB/s (1165–1786) | -3.1% | 0.44 (0.74c) / 1.05 (1.77c) | 0.68 (1.06c) / 0.78 (1.21c) | 2.34 / 13.57 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.92 / 13.52 ms | 2.50 / 15.36 ms | 13.22 / 28.55 ms |
| `ss-chacha20` | 0.92 / 1.33 ms | 2.55 / 2.84 ms | 13.13 / 24.80 ms |
| `ss-2022` | 0.86 / 13.85 ms | 2.36 / 15.42 ms | 13.16 / 23.72 ms |
| `vless-plain` | 0.77 / 12.94 ms | 2.11 / 14.62 ms | 13.04 / 16.52 ms |
| `vless-tls-vision` | 14.14 / 2.46 ms | 15.77 / 4.11 ms | 16.49 / 27.20 ms |
| `trojan-tls` | 14.88 / 8.42 ms | 16.49 / 10.10 ms | 17.44 / 27.99 ms |
| `hysteria2` | 0.86 / 12.62 ms | 3.60 / 15.06 ms | 13.45 / 25.89 ms |
| `snell-v6` | 0.87 / 13.53 ms | 2.65 / 15.77 ms | 13.48 / 28.33 ms |
| `vmess` | 0.80 / 12.63 ms | 2.29 / 14.53 ms | 13.18 / 26.20 ms |
| `anytls` | 0.59 / 6.04 ms | 2.11 / 7.82 ms | 12.90 / 25.32 ms |
| `tuic` | 0.69 / 13.36 ms | 2.60 / 15.62 ms | 13.60 / 27.23 ms |
| `http` | 1.01 / 6.52 ms | 2.25 / 7.93 ms | 13.18 / 27.40 ms |
| `socks` | 1.45 / 12.53 ms | 2.34 / 13.57 ms | 13.40 / 23.89 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **660.1 MB/s (488–758)** | 765.6 MB/s (752–773) | -13.8% | **747.6 MB/s (686–790)** | 738.7 MB/s (698–760) | +1.2% | 1.47 (1.08c) / 2.49 (1.83c) | 1.93 (1.40c) / 2.08 (1.51c) | 2.50 / 7.66 ms |
| `ss-chacha20` | **494.3 MB/s (446–510)** | 461.9 MB/s (422–584) | +7.0% | **546.5 MB/s (489–589)** | 589.8 MB/s (571–627) | -7.3% | 2.25 (1.22c) / 2.64 (1.44c) | 2.37 (1.40c) / 2.81 (1.66c) | 2.55 / 2.71 ms |
| `ss-2022` | **676.4 MB/s (644–1159)** | 795.7 MB/s (468–1152) | -15.0% | **1120.5 MB/s (960–1165)** | 1199.1 MB/s (1102–1212) | -6.5% | 0.95 (1.02c) / 1.44 (1.54c) | 0.95 (1.11c) / 1.42 (1.66c) | 2.36 / 2.51 ms |
| `vless-plain` | **1539.8 MB/s (805–1782)** | 922.0 MB/s (684–1421) | +67.0% | **1967.4 MB/s (1729–1998)** | 1772.6 MB/s (1525–1799) | +11.0% | 0.39 (0.74c) / 0.78 (1.48c) | 0.68 (1.17c) / 0.66 (1.13c) | 2.11 / 2.31 ms |
| `vless-tls-vision` | **517.6 MB/s (472–715)** | 534.4 MB/s (465–755) | -3.1% | **781.0 MB/s (743–801)** | 743.4 MB/s (684–779) | +5.1% | 1.49 (1.16c) / 2.25 (1.74c) | 1.88 (1.38c) / 2.03 (1.49c) | 15.77 / 3.76 ms |
| `trojan-tls` | **700.6 MB/s (415–780)** | 609.0 MB/s (533–833) | +15.0% | **808.9 MB/s (731–849)** | 694.7 MB/s (667–770) | +16.4% | 1.64 (1.31c) / 1.98 (1.59c) | 2.00 (1.42c) / 2.27 (1.61c) | 16.49 / 3.58 ms |
| `hysteria2` | **115.2 MB/s (112–118)** | 84.5 MB/s (67–91) | +36.4% | **129.3 MB/s (128–134)** | 65.3 MB/s (59–67) | +98.0% | 7.45 (0.97c) / 13.33 (1.73c) | 19.80 (1.28c) / 19.36 (1.25c) | 3.60 / 2.75 ms |
| `snell-v6` | **812.2 MB/s (689–902)** | 668.6 MB/s (432–706) | +21.5% | **1048.9 MB/s (937–1094)** | 925.2 MB/s (850–948) | +13.4% | 1.12 (1.15c) / 1.61 (1.65c) | 1.20 (1.09c) / 1.85 (1.69c) | 2.65 / 2.83 ms |
| `vmess` | **517.6 MB/s (493–599)** | N/A | N/A | **671.4 MB/s (632–696)** | N/A | N/A | 1.90 (1.27c) / 2.69 (1.79c) | N/A | 2.29 / N/A ms |
| `anytls` | **713.4 MB/s (503–768)** | N/A | N/A | **779.4 MB/s (727–811)** | N/A | N/A | 1.64 (1.27c) / 2.44 (1.90c) | N/A | 2.11 / N/A ms |
| `tuic` | **120.6 MB/s (119–129)** | N/A | N/A | **129.5 MB/s (127–130)** | N/A | N/A | 7.35 (0.95c) / 12.65 (1.63c) | N/A | 2.60 / N/A ms |
| `http` | **1241.2 MB/s (546–1779)** | N/A | N/A | **1703.7 MB/s (1557–1880)** | N/A | N/A | 0.46 (0.80c) / 0.93 (1.60c) | N/A | 2.25 / N/A ms |
| `socks` | **805.9 MB/s (617–1586)** | N/A | N/A | **1686.8 MB/s (1577–1843)** | N/A | N/A | 0.44 (0.74c) / 1.05 (1.77c) | N/A | 2.34 / N/A ms |
