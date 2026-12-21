## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.15 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **847.4 MB/s (746–981)** | 676.2 MB/s (521–904) | +25.3% | **1428.2 MB/s (1344–1507)** | 1265.8 MB/s (1207–1342) | +12.8% | 1.07 (1.55c) / 1.17 (1.69c) | 1.39 (1.76c) / 0.90 (1.14c) | 0.96 / 1.03 ms |
| `ss-chacha20` | **816.1 MB/s (671–831)** | 545.0 MB/s (396–726) | +49.8% | **1288.6 MB/s (1237–1348)** | 1107.3 MB/s (984–1166) | +16.4% | 1.32 (1.70c) / 1.27 (1.63c) | 1.42 (1.53c) / 1.15 (1.24c) | 5.93 / 1.00 ms |
| `ss-2022` | **1013.6 MB/s (928–1384)** | 594.4 MB/s (408–1006) | +70.5% | **2518.8 MB/s (2260–2584)** | 1675.9 MB/s (1421–2161) | +50.3% ⚠️ | 0.66 (1.63c) / 0.61 (1.51c) | 0.61 (1.07c) / 0.66 (1.15c) | 1.06 / 0.99 ms |
| `vless-plain` | **2673.3 MB/s (1244–4898)** | 1372.2 MB/s (961–4927) | +94.8% | **5355.9 MB/s (4525–5441)** | 4506.4 MB/s (2986–4852) | +18.9% | 0.15 (0.76c) / 0.27 (1.39c) | 0.27 (1.11c) / 0.34 (1.41c) | 10.88 / 0.96 ms |
| `vless-tls-vision` | **771.8 MB/s (518–1003)** | 835.9 MB/s (515–841) | -7.7% | **1636.2 MB/s (1517–1711)** | 1413.5 MB/s (1226–1445) | +15.8% | 0.83 (1.36c) / 0.98 (1.59c) | 1.27 (1.73c) / 0.85 (1.16c) | 7.61 / 1.69 ms |
| `trojan-tls` | **1307.1 MB/s (448–1340)** | 878.9 MB/s (572–973) | +48.7% | **1732.9 MB/s (1493–1792)** | 1339.9 MB/s (1251–1375) | +29.3% | 0.81 (1.35c) / 0.95 (1.59c) | 1.17 (1.54c) / 0.95 (1.25c) | 2.49 / 1.63 ms |
| `hysteria2` | **29.4 MB/s (18–50)** | 39.6 MB/s (30–41) | -25.8% | **161.4 MB/s (158–164)** | 122.6 MB/s (110–170) | +31.6% | 4.05 (0.65c) / 6.57 (1.06c) | 6.93 (0.88c) / 5.66 (0.72c) | 0.98 / 1.06 ms |
| `snell-v6` | **1141.2 MB/s (958–1731)** | 574.1 MB/s (500–622) | +98.8% | **2336.4 MB/s (2031–2368)** | 962.9 MB/s (834–1045) | +142.6% ⚠️ | 0.49 (1.11c) / 1.05 (2.38c) | 1.64 (1.56c) / 0.81 (0.77c) | 1.07 / 1.38 ms |
| `vmess` | **828.4 MB/s (638–1484)** | 499.3 MB/s (370–609) | +65.9% | **1459.6 MB/s (1442–1484)** | 1148.3 MB/s (1080–1183) | +27.1% | 1.05 (1.53c) / 1.10 (1.60c) | 1.44 (1.63c) / 1.00 (1.13c) | 0.98 / 1.14 ms |
| `anytls` | **996.4 MB/s (604–1061)** | 899.9 MB/s (616–1306) | +10.7% | **1725.4 MB/s (1528–1787)** | 1367.6 MB/s (1216–1452) | +26.2% ⚠️ | 0.83 (1.41c) / 0.93 (1.57c) | 0.73 (0.99c) / 0.90 (1.22c) | 0.84 / 1.04 ms |
| `tuic` | **37.4 MB/s (18–55)** | 103.0 MB/s (72–163) | -63.7% | **164.4 MB/s (157–168)** | 231.4 MB/s (135–238) | -29.0% | 3.81 (0.62c) / 6.23 (1.01c) | 6.37 (1.26c) / 4.59 (0.90c) | 10.71 / 1.20 ms |
| `http` | **1940.6 MB/s (1184–3587)** | 816.8 MB/s (461–1793) | +137.6% | **5305.3 MB/s (4130–5432)** | 2267.9 MB/s (1677–3625) | +133.9% | 0.24 (1.18c) / 0.17 (0.82c) | 0.22 (0.54c) / 0.39 (0.95c) | 0.91 / 1.09 ms |
| `socks` | **2102.7 MB/s (1050–5142)** | 977.4 MB/s (410–1121) | +115.1% | **5294.4 MB/s (3780–5488)** | 1801.4 MB/s (1178–3574) | +193.9% | 0.22 (1.06c) / 0.20 (0.94c) | 0.29 (0.53c) / 0.34 (0.61c) | 0.95 / 1.08 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.35 / 0.42 ms | 0.96 / 1.03 ms | 11.08 / 15.91 ms |
| `ss-chacha20` | 5.32 / 0.40 ms | 5.93 / 1.00 ms | 11.46 / 19.08 ms |
| `ss-2022` | 0.39 / 0.45 ms | 1.06 / 0.99 ms | 11.53 / 15.15 ms |
| `vless-plain` | 10.32 / 0.40 ms | 10.88 / 0.96 ms | 11.47 / 14.73 ms |
| `vless-tls-vision` | 7.05 / 1.09 ms | 7.61 / 1.69 ms | 13.22 / 19.81 ms |
| `trojan-tls` | 1.94 / 1.05 ms | 2.49 / 1.63 ms | 12.86 / 19.67 ms |
| `hysteria2` | 0.24 / 0.31 ms | 0.98 / 1.06 ms | 11.58 / 23.51 ms |
| `snell-v6` | 0.37 / 0.45 ms | 1.07 / 1.38 ms | 11.34 / 1.51 ms |
| `vmess` | 0.36 / 0.45 ms | 0.98 / 1.14 ms | 11.36 / 15.76 ms |
| `anytls` | 0.22 / 0.31 ms | 0.84 / 1.04 ms | 10.87 / 20.08 ms |
| `tuic` | 10.08 / 0.31 ms | 10.71 / 1.20 ms | 11.56 / 13.19 ms |
| `http` | 0.43 / 0.54 ms | 0.91 / 1.09 ms | 11.24 / 15.76 ms |
| `socks` | 0.62 / 0.70 ms | 0.95 / 1.08 ms | 11.50 / 1.23 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **847.4 MB/s (746–981)** | 933.3 MB/s (707–1194) | -9.2% | **1428.2 MB/s (1344–1507)** | 1200.7 MB/s (1098–1211) | +18.9% ⚠️ | 1.07 (1.55c) / 1.17 (1.69c) | 1.07 (1.25c) / 1.00 (1.17c) | 0.96 / 6.35 ms |
| `ss-chacha20` | **816.1 MB/s (671–831)** | 696.9 MB/s (657–827) | +17.1% | **1288.6 MB/s (1237–1348)** | 1349.3 MB/s (1200–1355) | -4.5% | 1.32 (1.70c) / 1.27 (1.63c) | 1.12 (1.46c) / 0.95 (1.24c) | 5.93 / 1.65 ms |
| `ss-2022` | **1013.6 MB/s (928–1384)** | 776.5 MB/s (493–2240) | +30.5% | **2518.8 MB/s (2260–2584)** | 2360.5 MB/s (1625–2618) | +6.7% | 0.66 (1.63c) / 0.61 (1.51c) | 0.56 (1.23c) / 0.59 (1.28c) | 1.06 / 1.17 ms |
| `vless-plain` | **2673.3 MB/s (1244–4898)** | 487.5 MB/s (314–1822) | +448.3% | **5355.9 MB/s (4525–5441)** | 3498.1 MB/s (2689–4736) | +53.1% | 0.15 (0.76c) / 0.27 (1.39c) | 0.17 (0.58c) / 0.27 (0.91c) | 10.88 / 13.07 ms |
| `vless-tls-vision` | **771.8 MB/s (518–1003)** | 579.0 MB/s (442–936) | +33.3% | **1636.2 MB/s (1517–1711)** | 1621.1 MB/s (1502–1687) | +0.9% | 0.83 (1.36c) / 0.98 (1.59c) | 1.02 (1.65c) / 0.90 (1.45c) | 7.61 / 6.74 ms |
| `trojan-tls` | **1307.1 MB/s (448–1340)** | 979.1 MB/s (800–1589) | +33.5% | **1732.9 MB/s (1493–1792)** | 1530.5 MB/s (1357–1628) | +13.2% | 0.81 (1.35c) / 0.95 (1.59c) | 1.05 (1.59c) / 0.98 (1.48c) | 2.49 / 1.61 ms |
| `hysteria2` | **29.4 MB/s (18–50)** | 46.9 MB/s (42–60) | -37.2% | **161.4 MB/s (158–164)** | 68.4 MB/s (56–70) | +136.0% | 4.05 (0.65c) / 6.57 (1.06c) | 9.60 (0.61c) / 8.96 (0.57c) | 0.98 / 14.02 ms |
| `snell-v6` | **1141.2 MB/s (958–1731)** | 1102.2 MB/s (568–1195) | +3.5% | **2336.4 MB/s (2031–2368)** | 1299.4 MB/s (919–1383) | +79.8% ⚠️ | 0.49 (1.11c) / 1.05 (2.38c) | 0.71 (0.83c) / 1.05 (1.24c) | 1.07 / 1.26 ms |
| `vmess` | **828.4 MB/s (638–1484)** | N/A | N/A | **1459.6 MB/s (1442–1484)** | N/A | N/A | 1.05 (1.53c) / 1.10 (1.60c) | N/A | 0.98 / N/A ms |
| `anytls` | **996.4 MB/s (604–1061)** | N/A | N/A | **1725.4 MB/s (1528–1787)** | N/A | N/A | 0.83 (1.41c) / 0.93 (1.57c) | N/A | 0.84 / N/A ms |
| `tuic` | **37.4 MB/s (18–55)** | N/A | N/A | **164.4 MB/s (157–168)** | N/A | N/A | 3.81 (0.62c) / 6.23 (1.01c) | N/A | 10.71 / N/A ms |
| `http` | **1940.6 MB/s (1184–3587)** | N/A | N/A | **5305.3 MB/s (4130–5432)** | N/A | N/A | 0.24 (1.18c) / 0.17 (0.82c) | N/A | 0.91 / N/A ms |
| `socks` | **2102.7 MB/s (1050–5142)** | N/A | N/A | **5294.4 MB/s (3780–5488)** | N/A | N/A | 0.22 (1.06c) / 0.20 (0.94c) | N/A | 0.95 / N/A ms |
