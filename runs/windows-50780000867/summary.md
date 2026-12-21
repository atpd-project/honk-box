## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.19 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **752.7 MB/s (369–864)** | 399.8 MB/s (254–454) | +88.3% | **1020.7 MB/s (961–1055)** | 870.3 MB/s (725–899) | +17.3% | 1.25 (1.26c) / 1.56 (1.58c) | 1.95 (1.64c) / 1.37 (1.15c) | 1.56 / 13.53 ms |
| `ss-chacha20` | **635.2 MB/s (602–822)** | 315.3 MB/s (300–513) | +101.4% | **846.4 MB/s (798–872)** | 712.7 MB/s (652–760) | +18.8% | 1.73 (1.45c) / 2.12 (1.78c) | 2.32 (1.65c) / 1.56 (1.11c) | 1.77 / 1.84 ms |
| `ss-2022` | **938.2 MB/s (703–1155)** | 421.8 MB/s (336–806) | +122.5% | **1510.9 MB/s (1464–1609)** | 1293.9 MB/s (1172–1538) | +16.8% | 0.71 (1.08c) / 1.29 (1.97c) | 0.90 (1.21c) / 0.93 (1.24c) | 1.62 / 1.73 ms |
| `vless-plain` | **1044.7 MB/s (939–1441)** | 723.1 MB/s (636–1869) | +44.5% | **2095.2 MB/s (1667–2165)** | 2144.3 MB/s (1926–2259) | -2.3% | 0.46 (0.92c) / 0.56 (1.11c) | 0.37 (0.77c) / 0.64 (1.34c) | 11.09 / 1.77 ms |
| `vless-tls-vision` | **633.3 MB/s (359–733)** | 533.4 MB/s (510–754) | +18.7% | **1062.0 MB/s (954–1121)** | 899.1 MB/s (884–937) | +18.1% | 1.15 (1.21c) / 1.47 (1.55c) | 1.59 (1.43c) / 1.12 (1.01c) | 3.54 / 3.14 ms |
| `trojan-tls` | **704.6 MB/s (284–738)** | 551.2 MB/s (437–761) | +27.8% | **1044.0 MB/s (1024–1144)** | 965.4 MB/s (779–1035) | +8.1% | 1.34 (1.43c) / 1.44 (1.54c) | 1.54 (1.45c) / 1.37 (1.29c) | 3.55 / 2.61 ms |
| `hysteria2` | **104.1 MB/s (91–117)** | 76.5 MB/s (69–87) | +36.1% | **149.7 MB/s (146–155)** | 173.7 MB/s (164–174) | -13.8% | 5.86 (0.88c) / 10.40 (1.55c) | 11.52 (1.96c) / 7.28 (1.24c) | 1.65 / 1.70 ms |
| `snell-v6` | **793.7 MB/s (634–1096)** | 433.5 MB/s (400–483) | +83.1% | **1320.1 MB/s (1178–1392)** | 795.8 MB/s (755–816) | +65.9% | 1.00 (1.30c) / 1.27 (1.65c) | 2.27 (1.79c) / 1.17 (0.92c) | 2.03 / 7.47 ms |
| `vmess` | **774.5 MB/s (732–956)** | 299.0 MB/s (280–491) | +159.0% | **930.4 MB/s (927–954)** | 846.7 MB/s (807–912) | +9.9% | 1.54 (1.44c) / 1.95 (1.83c) | 2.03 (1.71c) / 1.37 (1.16c) | 1.63 / 1.85 ms |
| `anytls` | **664.6 MB/s (497–967)** | 671.5 MB/s (502–916) | -1.0% | **1072.9 MB/s (949–1080)** | 1379.8 MB/s (1247–1423) | -22.2% | 1.27 (1.32c) / 1.59 (1.65c) | 1.07 (1.44c) / 1.10 (1.47c) | 1.36 / 1.56 ms |
| `tuic` | **114.1 MB/s (103–118)** | 85.8 MB/s (77–108) | +33.0% | **149.4 MB/s (148–157)** | 171.1 MB/s (169–174) | -12.7% ⚠️ | 5.88 (0.89c) / 9.94 (1.50c) | 11.43 (1.96c) / 7.62 (1.31c) | 1.65 / 1.84 ms |
| `http` | **1236.6 MB/s (1210–1909)** | 1227.5 MB/s (634–2122) | +0.7% | **2331.0 MB/s (1975–2420)** | 2145.9 MB/s (1822–2284) | +8.6% | 0.37 (0.83c) / 0.81 (1.82c) | 0.64 (1.32c) / 0.51 (1.07c) | 6.48 / 13.94 ms |
| `socks` | **1186.6 MB/s (1160–1819)** | 1029.4 MB/s (781–1914) | +15.3% | **2364.8 MB/s (2140–2393)** | 2220.1 MB/s (1840–2336) | +6.5% | 0.39 (0.90c) / 0.68 (1.57c) | 0.46 (0.99c) / 0.66 (1.41c) | 1.73 / 1.80 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.58 / 12.31 ms | 1.56 / 13.53 ms | 11.90 / 16.43 ms |
| `ss-chacha20` | 0.67 / 0.72 ms | 1.77 / 1.84 ms | 11.89 / 25.98 ms |
| `ss-2022` | 0.61 / 0.76 ms | 1.62 / 1.73 ms | 11.98 / 25.44 ms |
| `vless-plain` | 10.14 / 0.79 ms | 11.09 / 1.77 ms | 12.24 / 21.32 ms |
| `vless-tls-vision` | 2.61 / 1.99 ms | 3.54 / 3.14 ms | 14.06 / 27.36 ms |
| `trojan-tls` | 2.64 / 1.60 ms | 3.55 / 2.61 ms | 13.76 / 24.05 ms |
| `hysteria2` | 0.44 / 0.46 ms | 1.65 / 1.70 ms | 11.88 / 21.96 ms |
| `snell-v6` | 0.68 / 5.91 ms | 2.03 / 7.47 ms | 12.19 / 16.14 ms |
| `vmess` | 0.60 / 0.72 ms | 1.63 / 1.85 ms | 11.93 / 19.92 ms |
| `anytls` | 0.42 / 0.46 ms | 1.36 / 1.56 ms | 11.63 / 23.12 ms |
| `tuic` | 0.45 / 0.52 ms | 1.65 / 1.84 ms | 12.32 / 25.34 ms |
| `http` | 5.65 / 13.07 ms | 6.48 / 13.94 ms | 11.99 / 16.28 ms |
| `socks` | 1.04 / 1.21 ms | 1.73 / 1.80 ms | 12.19 / 26.33 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **752.7 MB/s (369–864)** | 779.0 MB/s (562–965) | -3.4% | **1020.7 MB/s (961–1055)** | 977.1 MB/s (816–1051) | +4.5% | 1.25 (1.26c) / 1.56 (1.58c) | 1.39 (1.33c) / 1.56 (1.50c) | 1.56 / 1.68 ms |
| `ss-chacha20` | **635.2 MB/s (602–822)** | 475.9 MB/s (368–842) | +33.5% | **846.4 MB/s (798–872)** | 840.7 MB/s (746–853) | +0.7% | 1.73 (1.45c) / 2.12 (1.78c) | 1.71 (1.40c) / 2.12 (1.74c) | 1.77 / 1.69 ms |
| `ss-2022` | **938.2 MB/s (703–1155)** | 697.1 MB/s (481–1008) | +34.6% | **1510.9 MB/s (1464–1609)** | 1471.7 MB/s (1212–1502) | +2.7% | 0.71 (1.08c) / 1.29 (1.97c) | 0.85 (1.18c) / 0.95 (1.31c) | 1.62 / 1.63 ms |
| `vless-plain` | **1044.7 MB/s (939–1441)** | 743.2 MB/s (398–1911) | +40.6% | **2095.2 MB/s (1667–2165)** | 2088.7 MB/s (1609–2114) | +0.3% | 0.46 (0.92c) / 0.56 (1.11c) | 0.51 (0.96c) / 0.49 (0.91c) | 11.09 / 12.37 ms |
| `vless-tls-vision` | **633.3 MB/s (359–733)** | 504.1 MB/s (401–603) | +25.6% | **1062.0 MB/s (954–1121)** | 1067.6 MB/s (1028–1073) | -0.5% | 1.15 (1.21c) / 1.47 (1.55c) | 1.29 (1.37c) / 1.69 (1.78c) | 3.54 / 2.43 ms |
| `trojan-tls` | **704.6 MB/s (284–738)** | 512.9 MB/s (333–576) | +37.4% | **1044.0 MB/s (1024–1144)** | 1078.8 MB/s (996–1097) | -3.2% | 1.34 (1.43c) / 1.44 (1.54c) | 1.32 (1.40c) / 1.44 (1.53c) | 3.55 / 2.66 ms |
| `hysteria2` | **104.1 MB/s (91–117)** | 75.0 MB/s (61–81) | +38.9% | **149.7 MB/s (146–155)** | 87.0 MB/s (82–94) | +72.0% | 5.86 (0.88c) / 10.40 (1.55c) | 14.04 (1.22c) / 12.84 (1.12c) | 1.65 / 1.75 ms |
| `snell-v6` | **793.7 MB/s (634–1096)** | 701.5 MB/s (507–1003) | +13.1% | **1320.1 MB/s (1178–1392)** | 1251.4 MB/s (1078–1334) | +5.5% | 1.00 (1.30c) / 1.27 (1.65c) | 0.98 (1.20c) / 1.32 (1.62c) | 2.03 / 1.85 ms |
| `vmess` | **774.5 MB/s (732–956)** | N/A | N/A | **930.4 MB/s (927–954)** | N/A | N/A | 1.54 (1.44c) / 1.95 (1.83c) | N/A | 1.63 / N/A ms |
| `anytls` | **664.6 MB/s (497–967)** | N/A | N/A | **1072.9 MB/s (949–1080)** | N/A | N/A | 1.27 (1.32c) / 1.59 (1.65c) | N/A | 1.36 / N/A ms |
| `tuic` | **114.1 MB/s (103–118)** | N/A | N/A | **149.4 MB/s (148–157)** | N/A | N/A | 5.88 (0.89c) / 9.94 (1.50c) | N/A | 1.65 / N/A ms |
| `http` | **1236.6 MB/s (1210–1909)** | N/A | N/A | **2331.0 MB/s (1975–2420)** | N/A | N/A | 0.37 (0.83c) / 0.81 (1.82c) | N/A | 6.48 / N/A ms |
| `socks` | **1186.6 MB/s (1160–1819)** | N/A | N/A | **2364.8 MB/s (2140–2393)** | N/A | N/A | 0.39 (0.90c) / 0.68 (1.57c) | N/A | 1.73 / N/A ms |
