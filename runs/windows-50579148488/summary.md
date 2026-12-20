## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.97 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **874.2 MB/s (562–930)** | 327.6 MB/s (255–346) | +166.9% | **974.7 MB/s (884–985)** | 834.1 MB/s (795–883) | +16.9% | 1.49 (1.42c) / 1.69 (1.61c) | 1.93 (1.62c) / 1.17 (0.99c) | 1.47 / 12.43 ms |
| `ss-chacha20` | **715.8 MB/s (595–781)** | 343.4 MB/s (236–376) | +108.4% | **728.7 MB/s (700–806)** | 641.7 MB/s (632–700) | +13.6% | 2.17 (1.61c) / 2.00 (1.48c) | 2.69 (1.75c) / 1.76 (1.14c) | 1.53 / 14.52 ms |
| `ss-2022` | **810.5 MB/s (668–1164)** | 458.0 MB/s (408–508) | +77.0% | **1642.1 MB/s (1384–1681)** | 1370.5 MB/s (1000–1615) | +19.8% | 0.64 (1.00c) / 1.29 (2.03c) | 0.95 (1.23c) / 1.00 (1.29c) | 1.58 / 15.01 ms |
| `vless-plain` | **1900.4 MB/s (1312–2468)** | 743.9 MB/s (710–2228) | +155.5% | **2477.6 MB/s (2206–2677)** | 1994.0 MB/s (1825–2440) | +24.3% | 0.37 (0.89c) / 0.56 (1.37c) | 0.34 (0.71c) / 0.49 (1.01c) | 1.54 / 14.34 ms |
| `vless-tls-vision` | **621.0 MB/s (586–778)** | 434.6 MB/s (357–632) | +42.9% | **911.3 MB/s (893–977)** | 847.1 MB/s (821–978) | +7.6% | 1.20 (1.11c) / 1.66 (1.54c) | 1.71 (1.47c) / 1.49 (1.28c) | 4.41 / 15.53 ms |
| `trojan-tls` | **698.4 MB/s (629–822)** | 533.5 MB/s (515–728) | +30.9% | **988.6 MB/s (932–1032)** | 931.9 MB/s (842–1003) | +6.1% | 1.15 (1.13c) / 1.39 (1.37c) | 1.76 (1.62c) / 1.44 (1.33c) | 3.77 / 8.35 ms |
| `hysteria2` | **111.9 MB/s (108–115)** | 78.3 MB/s (73–97) | +42.9% | **151.9 MB/s (147–155)** | 157.6 MB/s (155–161) | -3.6% | 5.98 (0.90c) / 11.11 (1.68c) | 11.94 (1.89c) / 8.25 (1.30c) | 2.08 / 7.01 ms |
| `snell-v6` | **964.4 MB/s (562–1056)** | 382.7 MB/s (318–467) | +152.0% | **1339.9 MB/s (1162–1388)** | 758.0 MB/s (686–773) | +76.8% | 0.90 (1.18c) / 1.29 (1.69c) | 2.59 (1.93c) / 1.44 (1.07c) | 6.80 / 2.36 ms |
| `vmess` | **812.4 MB/s (434–969)** | 273.7 MB/s (146–365) | +196.8% | **845.6 MB/s (832–976)** | 829.2 MB/s (783–857) | +2.0% | 1.37 (1.21c) / 2.03 (1.79c) | 1.98 (1.63c) / 1.37 (1.13c) | 1.52 / 11.84 ms |
| `anytls` | **727.5 MB/s (649–932)** | 602.6 MB/s (505–891) | +20.7% | **1068.6 MB/s (962–1084)** | 1234.8 MB/s (1169–1383) | -13.5% | 1.42 (1.48c) / 1.66 (1.73c) | 1.02 (1.29c) / 1.10 (1.39c) | 1.26 / 6.95 ms |
| `tuic` | **118.0 MB/s (111–122)** | 80.4 MB/s (75–95) | +46.8% | **148.3 MB/s (147–154)** | 158.9 MB/s (157–162) | -6.7% | 5.96 (0.89c) / 10.25 (1.53c) | 12.33 (1.96c) / 7.79 (1.24c) | 1.58 / 6.99 ms |
| `http` | **1388.8 MB/s (698–2046)** | 635.2 MB/s (366–1153) | +118.6% | **2579.8 MB/s (2164–2697)** | 1827.7 MB/s (1565–2291) | +41.2% | 0.29 (0.72c) / 0.44 (1.09c) | 0.41 (0.78c) / 0.61 (1.14c) | 1.57 / 14.22 ms |
| `socks` | **2469.3 MB/s (2024–2693)** | 639.8 MB/s (513–1225) | +286.0% | **2403.9 MB/s (2247–2522)** | 1990.8 MB/s (1425–2344) | +20.7% | 0.32 (0.76c) / 0.61 (1.47c) | 0.46 (0.90c) / 0.59 (1.14c) | 1.60 / 15.56 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.55 / 11.36 ms | 1.47 / 12.43 ms | 12.06 / 16.11 ms |
| `ss-chacha20` | 0.56 / 13.43 ms | 1.53 / 14.52 ms | 11.71 / 16.29 ms |
| `ss-2022` | 0.59 / 14.04 ms | 1.58 / 15.01 ms | 11.96 / 16.19 ms |
| `vless-plain` | 0.60 / 13.37 ms | 1.54 / 14.34 ms | 11.79 / 15.87 ms |
| `vless-tls-vision` | 3.48 / 14.37 ms | 4.41 / 15.53 ms | 14.30 / 16.73 ms |
| `trojan-tls` | 2.91 / 7.18 ms | 3.77 / 8.35 ms | 14.17 / 16.15 ms |
| `hysteria2` | 0.47 / 5.63 ms | 2.08 / 7.01 ms | 12.62 / 16.45 ms |
| `snell-v6` | 5.53 / 0.78 ms | 6.80 / 2.36 ms | 12.02 / 20.56 ms |
| `vmess` | 0.55 / 10.69 ms | 1.52 / 11.84 ms | 12.32 / 16.21 ms |
| `anytls` | 0.34 / 5.85 ms | 1.26 / 6.95 ms | 11.37 / 16.26 ms |
| `tuic` | 0.41 / 5.71 ms | 1.58 / 6.99 ms | 11.85 / 15.99 ms |
| `http` | 0.73 / 13.37 ms | 1.57 / 14.22 ms | 12.18 / 15.88 ms |
| `socks` | 1.03 / 14.99 ms | 1.60 / 15.56 ms | 12.12 / 16.11 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **874.2 MB/s (562–930)** | 396.1 MB/s (282–941) | +120.7% | **974.7 MB/s (884–985)** | 992.4 MB/s (903–996) | -1.8% | 1.49 (1.42c) / 1.69 (1.61c) | 1.66 (1.61c) / 1.42 (1.38c) | 1.47 / 1.53 ms |
| `ss-chacha20` | **715.8 MB/s (595–781)** | 578.3 MB/s (343–733) | +23.8% | **728.7 MB/s (700–806)** | 809.1 MB/s (682–824) | -9.9% | 2.17 (1.61c) / 2.00 (1.48c) | 1.95 (1.53c) / 2.05 (1.60c) | 1.53 / 1.57 ms |
| `ss-2022` | **810.5 MB/s (668–1164)** | 1168.9 MB/s (592–1494) | -30.7% | **1642.1 MB/s (1384–1681)** | 1577.3 MB/s (1409–1661) | +4.1% | 0.64 (1.00c) / 1.29 (2.03c) | 0.76 (1.16c) / 0.93 (1.43c) | 1.58 / 1.58 ms |
| `vless-plain` | **1900.4 MB/s (1312–2468)** | 813.7 MB/s (390–1043) | +133.6% | **2477.6 MB/s (2206–2677)** | 1993.1 MB/s (1942–2365) | +24.3% | 0.37 (0.89c) / 0.56 (1.37c) | 0.41 (0.87c) / 0.73 (1.54c) | 1.54 / 1.50 ms |
| `vless-tls-vision` | **621.0 MB/s (586–778)** | 800.0 MB/s (517–906) | -22.4% | **911.3 MB/s (893–977)** | 919.6 MB/s (839–982) | -0.9% | 1.20 (1.11c) / 1.66 (1.54c) | 1.39 (1.27c) / 1.76 (1.61c) | 4.41 / 2.88 ms |
| `trojan-tls` | **698.4 MB/s (629–822)** | 441.0 MB/s (374–973) | +58.4% | **988.6 MB/s (932–1032)** | 982.5 MB/s (935–1077) | +0.6% | 1.15 (1.13c) / 1.39 (1.37c) | 1.22 (1.22c) / 1.83 (1.84c) | 3.77 / 2.33 ms |
| `hysteria2` | **111.9 MB/s (108–115)** | 83.5 MB/s (79–90) | +34.1% | **151.9 MB/s (147–155)** | 85.0 MB/s (79–90) | +78.7% | 5.98 (0.90c) / 11.11 (1.68c) | 15.02 (1.27c) / 13.70 (1.16c) | 2.08 / 1.64 ms |
| `snell-v6` | **964.4 MB/s (562–1056)** | 562.8 MB/s (278–771) | +71.4% | **1339.9 MB/s (1162–1388)** | 1244.6 MB/s (1159–1282) | +7.7% | 0.90 (1.18c) / 1.29 (1.69c) | 0.88 (1.08c) / 1.61 (1.98c) | 6.80 / 1.94 ms |
| `vmess` | **812.4 MB/s (434–969)** | N/A | N/A | **845.6 MB/s (832–976)** | N/A | N/A | 1.37 (1.21c) / 2.03 (1.79c) | N/A | 1.52 / N/A ms |
| `anytls` | **727.5 MB/s (649–932)** | N/A | N/A | **1068.6 MB/s (962–1084)** | N/A | N/A | 1.42 (1.48c) / 1.66 (1.73c) | N/A | 1.26 / N/A ms |
| `tuic` | **118.0 MB/s (111–122)** | N/A | N/A | **148.3 MB/s (147–154)** | N/A | N/A | 5.96 (0.89c) / 10.25 (1.53c) | N/A | 1.58 / N/A ms |
| `http` | **1388.8 MB/s (698–2046)** | N/A | N/A | **2579.8 MB/s (2164–2697)** | N/A | N/A | 0.29 (0.72c) / 0.44 (1.09c) | N/A | 1.57 / N/A ms |
| `socks` | **2469.3 MB/s (2024–2693)** | N/A | N/A | **2403.9 MB/s (2247–2522)** | N/A | N/A | 0.32 (0.76c) / 0.61 (1.47c) | N/A | 1.60 / N/A ms |
