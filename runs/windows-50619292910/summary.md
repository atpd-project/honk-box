## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.83 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **570.6 MB/s (440–617)** | 299.9 MB/s (260–380) | +90.3% | **626.7 MB/s (614–676)** | 545.9 MB/s (541–573) | +14.8% | 2.34 (1.49c) / 2.54 (1.62c) | 3.22 (1.77c) / 2.22 (1.22c) | 1.74 / 1.91 ms |
| `ss-chacha20` | **511.8 MB/s (482–575)** | 272.1 MB/s (244–341) | +88.1% | **606.4 MB/s (569–622)** | 503.9 MB/s (495–531) | +20.3% | 2.78 (1.67c) / 2.81 (1.69c) | 4.03 (2.05c) / 2.10 (1.07c) | 1.76 / 1.90 ms |
| `ss-2022` | **766.7 MB/s (522–881)** | 355.5 MB/s (332–735) | +115.7% | **1215.3 MB/s (1142–1283)** | 1041.0 MB/s (1011–1185) | +16.7% | 1.25 (1.51c) / 1.25 (1.51c) | 1.44 (1.54c) / 1.12 (1.20c) | 1.75 / 1.92 ms |
| `vless-plain` | **956.1 MB/s (717–1586)** | 796.3 MB/s (622–1940) | +20.1% | **2370.8 MB/s (2048–2581)** | 2382.7 MB/s (2115–2517) | -0.5% ⚠️ | 0.41 (0.97c) / 0.76 (1.77c) | 0.39 (0.92c) / 0.44 (1.03c) | 1.75 / 1.89 ms |
| `vless-tls-vision` | **502.9 MB/s (409–653)** | 383.4 MB/s (294–384) | +31.2% | **686.6 MB/s (670–712)** | 612.0 MB/s (590–626) | +12.2% | 2.05 (1.41c) / 1.85 (1.28c) | 2.81 (1.71c) / 2.15 (1.31c) | 5.45 / 3.11 ms |
| `trojan-tls` | **533.6 MB/s (490–639)** | 341.4 MB/s (313–394) | +56.3% | **755.2 MB/s (683–789)** | 631.9 MB/s (596–656) | +19.5% | 1.88 (1.40c) / 2.25 (1.67c) | 2.71 (1.71c) / 1.93 (1.21c) | 5.07 / 3.07 ms |
| `hysteria2` | **108.0 MB/s (103–130)** | 92.2 MB/s (88–94) | +17.1% | **118.6 MB/s (107–124)** | 86.7 MB/s (87–87) | +36.8% | 8.35 (0.96c) / 14.45 (1.67c) | 22.39 (1.95c) / 14.75 (1.28c) | 1.84 / 2.06 ms |
| `snell-v6` | **570.2 MB/s (403–790)** | 293.9 MB/s (280–319) | +94.0% | **1064.1 MB/s (998–1114)** | 492.0 MB/s (477–506) | +116.3% | 1.39 (1.47c) / 1.64 (1.73c) | 4.27 (2.10c) / 1.83 (0.90c) | 2.08 / 2.46 ms |
| `vmess` | **510.3 MB/s (364–629)** | 332.8 MB/s (288–389) | +53.3% | **614.4 MB/s (565–621)** | 531.0 MB/s (500–544) | +15.7% | 2.71 (1.62c) / 2.61 (1.56c) | 3.37 (1.76c) / 2.42 (1.27c) | 1.87 / 2.08 ms |
| `anytls` | **640.4 MB/s (604–708)** | 468.4 MB/s (394–512) | +36.7% | **753.5 MB/s (664–756)** | 895.7 MB/s (865–910) | -15.9% | 1.71 (1.23c) / 2.86 (2.06c) | 1.51 (1.34c) / 1.98 (1.76c) | 1.53 / 1.66 ms |
| `tuic` | **106.5 MB/s (105–109)** | 91.3 MB/s (88–96) | +16.6% | **107.5 MB/s (106–109)** | 86.5 MB/s (86–87) | +24.2% | 8.91 (0.95c) / 17.24 (1.85c) | 21.63 (1.87c) / 14.92 (1.29c) | 1.79 / 1.93 ms |
| `http` | **2077.7 MB/s (1207–2220)** | 1056.0 MB/s (544–2250) | +96.7% | **2554.4 MB/s (2342–2679)** | 2434.4 MB/s (2069–2485) | +4.9% | 0.46 (1.17c) / 0.51 (1.29c) | 0.46 (1.09c) / 0.59 (1.38c) | 1.80 / 1.86 ms |
| `socks` | **953.4 MB/s (864–1515)** | 1559.6 MB/s (557–2220) | -38.9% | **2455.7 MB/s (2075–2597)** | 1968.4 MB/s (1065–2305) | +24.8% ⚠️ | 0.59 (1.39c) / 0.49 (1.16c) | 0.46 (0.81c) / 0.44 (0.77c) | 1.79 / 1.93 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.69 / 0.78 ms | 1.74 / 1.91 ms | 11.76 / 22.81 ms |
| `ss-chacha20` | 0.67 / 0.75 ms | 1.76 / 1.90 ms | 12.04 / 12.75 ms |
| `ss-2022` | 0.68 / 0.87 ms | 1.75 / 1.92 ms | 2.32 / 17.43 ms |
| `vless-plain` | 0.67 / 0.79 ms | 1.75 / 1.89 ms | 12.06 / 16.13 ms |
| `vless-tls-vision` | 4.30 / 1.94 ms | 5.45 / 3.11 ms | 16.18 / 19.20 ms |
| `trojan-tls` | 4.11 / 1.99 ms | 5.07 / 3.07 ms | 15.81 / 25.47 ms |
| `hysteria2` | 0.46 / 0.56 ms | 1.84 / 2.06 ms | 11.72 / 26.70 ms |
| `snell-v6` | 0.76 / 0.88 ms | 2.08 / 2.46 ms | 12.73 / 18.21 ms |
| `vmess` | 0.70 / 0.82 ms | 1.87 / 2.08 ms | 12.21 / 14.56 ms |
| `anytls` | 0.43 / 0.50 ms | 1.53 / 1.66 ms | 11.61 / 19.54 ms |
| `tuic` | 0.49 / 0.50 ms | 1.79 / 1.93 ms | 12.26 / 15.93 ms |
| `http` | 0.87 / 0.95 ms | 1.80 / 1.86 ms | 12.74 / 23.65 ms |
| `socks` | 1.18 / 1.34 ms | 1.79 / 1.93 ms | 11.68 / 16.22 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **570.6 MB/s (440–617)** | 428.8 MB/s (409–720) | +33.1% | **626.7 MB/s (614–676)** | 659.3 MB/s (638–693) | -4.9% | 2.34 (1.49c) / 2.54 (1.62c) | 2.47 (1.63c) / 2.29 (1.52c) | 1.74 / 1.74 ms |
| `ss-chacha20` | **511.8 MB/s (482–575)** | 492.6 MB/s (286–588) | +3.9% | **606.4 MB/s (569–622)** | 614.6 MB/s (580–615) | -1.3% | 2.78 (1.67c) / 2.81 (1.69c) | 2.59 (1.55c) / 2.73 (1.64c) | 1.76 / 1.76 ms |
| `ss-2022` | **766.7 MB/s (522–881)** | 840.2 MB/s (456–946) | -8.7% | **1215.3 MB/s (1142–1283)** | 1191.3 MB/s (1152–1331) | +2.0% | 1.25 (1.51c) / 1.25 (1.51c) | 1.07 (1.32c) / 1.39 (1.71c) | 1.75 / 1.82 ms |
| `vless-plain` | **956.1 MB/s (717–1586)** | 531.3 MB/s (404–1087) | +80.0% | **2370.8 MB/s (2048–2581)** | 2021.1 MB/s (1632–2541) | +17.3% ⚠️ | 0.41 (0.97c) / 0.76 (1.77c) | 0.29 (0.59c) / 0.61 (1.23c) | 1.75 / 1.72 ms |
| `vless-tls-vision` | **502.9 MB/s (409–653)** | 492.2 MB/s (356–530) | +2.2% | **686.6 MB/s (670–712)** | 725.4 MB/s (672–731) | -5.3% | 2.05 (1.41c) / 1.85 (1.28c) | 2.25 (1.60c) / 2.44 (1.74c) | 5.45 / 2.67 ms |
| `trojan-tls` | **533.6 MB/s (490–639)** | 720.5 MB/s (501–812) | -25.9% | **755.2 MB/s (683–789)** | 715.3 MB/s (679–736) | +5.6% | 1.88 (1.40c) / 2.25 (1.67c) | 2.22 (1.59c) / 2.44 (1.74c) | 5.07 / 2.56 ms |
| `hysteria2` | **108.0 MB/s (103–130)** | 70.7 MB/s (60–74) | +52.8% | **118.6 MB/s (107–124)** | 51.9 MB/s (49–52) | +128.8% | 8.35 (0.96c) / 14.45 (1.67c) | 31.18 (1.60c) / 24.56 (1.26c) | 1.84 / 1.72 ms |
| `snell-v6` | **570.2 MB/s (403–790)** | 440.8 MB/s (377–546) | +29.4% | **1064.1 MB/s (998–1114)** | 935.7 MB/s (893–969) | +13.7% | 1.39 (1.47c) / 1.64 (1.73c) | 1.69 (1.57c) / 1.54 (1.44c) | 2.08 / 2.00 ms |
| `vmess` | **510.3 MB/s (364–629)** | N/A | N/A | **614.4 MB/s (565–621)** | N/A | N/A | 2.71 (1.62c) / 2.61 (1.56c) | N/A | 1.87 / N/A ms |
| `anytls` | **640.4 MB/s (604–708)** | N/A | N/A | **753.5 MB/s (664–756)** | N/A | N/A | 1.71 (1.23c) / 2.86 (2.06c) | N/A | 1.53 / N/A ms |
| `tuic` | **106.5 MB/s (105–109)** | N/A | N/A | **107.5 MB/s (106–109)** | N/A | N/A | 8.91 (0.95c) / 17.24 (1.85c) | N/A | 1.79 / N/A ms |
| `http` | **2077.7 MB/s (1207–2220)** | N/A | N/A | **2554.4 MB/s (2342–2679)** | N/A | N/A | 0.46 (1.17c) / 0.51 (1.29c) | N/A | 1.80 / N/A ms |
| `socks` | **953.4 MB/s (864–1515)** | N/A | N/A | **2455.7 MB/s (2075–2597)** | N/A | N/A | 0.59 (1.39c) / 0.49 (1.16c) | N/A | 1.79 / N/A ms |
