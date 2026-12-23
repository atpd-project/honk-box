## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `21.92 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

### 1. Functional E2E Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `ss-aes256` | **PASS** | 64 KiB SHA-256 verified |
| `routing-block` | **PASS** | blocked.invalid rejected |
| `ss-chacha20` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022-multi` | **PASS** | 64 KiB SHA-256 verified |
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. `¹` = already verified leading on 12-core real hardware / decoupled WSL2 server; tracked for reference only (not a primary 4-vCPU CI gate). Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **563.3 MB/s (394–609)** | 257.7 MB/s (173–402) | +118.6% | **662.5 MB/s (611–701)** | 287.7 MB/s (210–339) | +130.3% ⚠️ | 2.05 (1.36c) / 2.54 (1.68c) | 4.05 (1.12c) / 2.32 (0.64c) | 1.74 / 2.25 ms |
| `ss-chacha20` | **527.1 MB/s (416–593)** | 222.2 MB/s (198–299) | +137.3% | **584.2 MB/s (543–619)** | 365.5 MB/s (345–401) | +59.8% | 2.47 (1.44c) / 2.93 (1.71c) | 4.17 (1.53c) / 2.34 (0.86c) | 1.76 / 1.96 ms |
| `ss-2022` | **689.6 MB/s (548–983)** | 523.1 MB/s (400–699) | +31.8% | **1299.1 MB/s (1094–1314)** | 1135.4 MB/s (906–1187) | +14.4% | 0.93 (1.14c) / 1.47 (1.81c) | 1.47 (1.54c) / 1.12 (1.18c) | 1.75 / 1.90 ms |
| `ss-2022-multi` | **1066.5 MB/s (653–1102)** | 425.7 MB/s (352–570) | +150.5% | **1301.3 MB/s (1157–1332)** | 1035.9 MB/s (952–1085) | +25.6% | 0.95 (1.21c) / 1.20 (1.52c) | 1.47 (1.51c) / 1.15 (1.19c) | 1.78 / 1.96 ms |
| `vless-plain` | **1632.9 MB/s (991–2429)** | 1908.8 MB/s (626–2135) | -14.5% | **2532.6 MB/s (2306–2791)** | 2322.4 MB/s (2240–2535) | +9.1% | 0.39 (0.98c) / 0.61 (1.53c) | 0.59 (1.37c) / 0.54 (1.26c) | 1.68 / 2.04 ms |
| `vless-tls-vision` | **469.7 MB/s (423–562)** | 370.1 MB/s (277–406) | +26.9% | **761.0 MB/s (653–821)** | 640.1 MB/s (556–658) | +18.9% | 1.64 (1.21c) / 2.32 (1.72c) | 2.83 (1.76c) / 2.20 (1.36c) | 2.75 / 3.09 ms |
| `trojan-tls` | **520.6 MB/s (431–577)** | 364.1 MB/s (285–391) | +43.0% | **786.3 MB/s (735–791)** | 650.6 MB/s (626–673) | +20.9% | 1.61 (1.25c) / 1.93 (1.49c) | 2.93 (1.90c) / 1.78 (1.16c) | 2.77 / 3.08 ms |
| `hysteria2`¹ | **106.0 MB/s (100–107)** | 94.0 MB/s (86–101) | +12.8% | **97.6 MB/s (97–99)** | 88.3 MB/s (87–89) | +10.6% | 9.89 (0.97c) / 17.24 (1.68c) | 21.61 (1.90c) / 13.96 (1.23c) | 1.77 / 1.95 ms |
| `snell-v6` | **564.0 MB/s (481–769)** | 256.5 MB/s (191–311) | +119.9% | **1151.2 MB/s (1052–1198)** | 483.3 MB/s (475–513) | +138.2% | 1.22 (1.38c) / 1.51 (1.72c) | 4.35 (2.12c) / 1.90 (0.93c) | 2.06 / 2.44 ms |
| `vmess` | **481.3 MB/s (426–584)** | 286.5 MB/s (242–345) | +68.0% | **619.1 MB/s (582–623)** | 528.3 MB/s (522–566) | +17.2% | 2.32 (1.41c) / 3.10 (1.88c) | 3.61 (1.94c) / 1.95 (1.05c) | 1.78 / 2.25 ms |
| `anytls`¹ | **635.7 MB/s (513–663)** | 492.0 MB/s (413–516) | +29.2% | **770.8 MB/s (712–778)** | 867.5 MB/s (825–914) | -11.1% | 1.81 (1.37c) / 2.39 (1.82c) | 1.59 (1.36c) / 1.95 (1.68c) | 1.60 / 1.69 ms |
| `tuic`¹ | **98.4 MB/s (94–101)** | 89.7 MB/s (86–94) | +9.7% | **99.6 MB/s (99–100)** | 87.7 MB/s (87–88) | +13.5% | 9.67 (0.96c) / 17.07 (1.70c) | 21.22 (1.86c) / 14.99 (1.32c) | 1.75 / 1.98 ms |
| `http` | **1438.5 MB/s (947–2571)** | 916.7 MB/s (792–1941) | +56.9% | **2503.2 MB/s (1903–2676)** | 2150.3 MB/s (1717–2433) | +16.4% | 0.37 (0.86c) / 0.61 (1.43c) | 0.51 (1.08c) / 0.64 (1.34c) | 1.71 / 1.85 ms |
| `socks` | **1971.0 MB/s (864–2428)** | 2084.8 MB/s (938–2266) | -5.5% | **2523.3 MB/s (1935–2608)** | 2186.1 MB/s (1510–2572) | +15.4% | 0.41 (0.99c) / 0.66 (1.57c) | 0.64 (1.29c) / 0.61 (1.24c) | 1.74 / 1.90 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.66 / 0.94 ms | 1.74 / 2.25 ms | 11.92 / 26.24 ms |
| `ss-chacha20` | 0.69 / 0.81 ms | 1.76 / 1.96 ms | 11.87 / 24.42 ms |
| `ss-2022` | 0.68 / 0.85 ms | 1.75 / 1.90 ms | 12.03 / 14.79 ms |
| `ss-2022-multi` | 0.68 / 0.88 ms | 1.78 / 1.96 ms | 11.90 / 16.07 ms |
| `vless-plain` | 0.65 / 0.86 ms | 1.68 / 2.04 ms | 11.72 / 15.90 ms |
| `vless-tls-vision` | 1.65 / 1.98 ms | 2.75 / 3.09 ms | 13.23 / 19.60 ms |
| `trojan-tls` | 1.64 / 1.99 ms | 2.77 / 3.08 ms | 12.78 / 23.01 ms |
| `hysteria2` | 0.44 / 0.50 ms | 1.77 / 1.95 ms | 12.98 / 23.18 ms |
| `snell-v6` | 0.75 / 0.87 ms | 2.06 / 2.44 ms | 12.19 / 24.55 ms |
| `vmess` | 0.66 / 0.86 ms | 1.78 / 2.25 ms | 12.01 / 21.72 ms |
| `anytls` | 0.44 / 0.51 ms | 1.60 / 1.69 ms | 11.96 / 20.29 ms |
| `tuic` | 0.47 / 0.53 ms | 1.75 / 1.98 ms | 12.21 / 25.49 ms |
| `http` | 0.84 / 0.92 ms | 1.71 / 1.85 ms | 1.82 / 22.56 ms |
| `socks` | 1.13 / 1.30 ms | 1.74 / 1.90 ms | 1.98 / 26.34 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **563.3 MB/s (394–609)** | 627.8 MB/s (411–723) | -10.3% | **662.5 MB/s (611–701)** | 666.6 MB/s (625–685) | -0.6% | 2.05 (1.36c) / 2.54 (1.68c) | 2.25 (1.49c) / 2.71 (1.80c) | 1.74 / 2.08 ms |
| `ss-chacha20` | **527.1 MB/s (416–593)** | 454.5 MB/s (434–542) | +16.0% | **584.2 MB/s (543–619)** | 575.5 MB/s (544–594) | +1.5% | 2.47 (1.44c) / 2.93 (1.71c) | 2.32 (1.32c) / 2.95 (1.68c) | 1.76 / 1.96 ms |
| `ss-2022` | **689.6 MB/s (548–983)** | 475.6 MB/s (342–866) | +45.0% | **1299.1 MB/s (1094–1314)** | 1262.1 MB/s (1146–1323) | +2.9% | 0.93 (1.14c) / 1.47 (1.81c) | 0.98 (1.22c) / 1.37 (1.71c) | 1.75 / 1.87 ms |
| `ss-2022-multi` | **1066.5 MB/s (653–1102)** | 726.7 MB/s (373–769) | +46.8% | **1301.3 MB/s (1157–1332)** | 1289.2 MB/s (1080–1300) | +0.9% | 0.95 (1.21c) / 1.20 (1.52c) | 0.90 (1.12c) / 1.32 (1.63c) | 1.78 / 1.85 ms |
| `vless-plain` | **1632.9 MB/s (991–2429)** | 955.8 MB/s (469–1194) | +70.8% | **2532.6 MB/s (2306–2791)** | 2367.0 MB/s (2000–2458) | +7.0% | 0.39 (0.98c) / 0.61 (1.53c) | 0.46 (1.05c) / 0.73 (1.66c) | 1.68 / 1.72 ms |
| `vless-tls-vision` | **469.7 MB/s (423–562)** | 645.8 MB/s (494–722) | -27.3% | **761.0 MB/s (653–821)** | 715.5 MB/s (668–738) | +6.4% | 1.64 (1.21c) / 2.32 (1.72c) | 2.39 (1.69c) / 2.22 (1.57c) | 2.75 / 2.79 ms |
| `trojan-tls` | **520.6 MB/s (431–577)** | 434.1 MB/s (394–713) | +19.9% | **786.3 MB/s (735–791)** | 711.3 MB/s (708–731) | +10.5% | 1.61 (1.25c) / 1.93 (1.49c) | 2.15 (1.54c) / 2.15 (1.54c) | 2.77 / 2.70 ms |
| `hysteria2`¹ | **106.0 MB/s (100–107)** | 70.7 MB/s (65–76) | +49.9% | **97.6 MB/s (97–99)** | 52.2 MB/s (40–54) | +86.8% | 9.89 (0.97c) / 17.24 (1.68c) | 28.73 (1.42c) / 24.22 (1.19c) | 1.77 / 1.80 ms |
| `snell-v6` | **564.0 MB/s (481–769)** | 515.4 MB/s (418–653) | +9.4% | **1151.2 MB/s (1052–1198)** | 979.3 MB/s (885–997) | +17.6% | 1.22 (1.38c) / 1.51 (1.72c) | 1.32 (1.27c) / 1.95 (1.88c) | 2.06 / 2.04 ms |
| `vmess` | **481.3 MB/s (426–584)** | N/A | N/A | **619.1 MB/s (582–623)** | N/A | N/A | 2.32 (1.41c) / 3.10 (1.88c) | N/A | 1.78 / N/A ms |
| `anytls`¹ | **635.7 MB/s (513–663)** | N/A | N/A | **770.8 MB/s (712–778)** | N/A | N/A | 1.81 (1.37c) / 2.39 (1.82c) | N/A | 1.60 / N/A ms |
| `tuic`¹ | **98.4 MB/s (94–101)** | N/A | N/A | **99.6 MB/s (99–100)** | N/A | N/A | 9.67 (0.96c) / 17.07 (1.70c) | N/A | 1.75 / N/A ms |
| `http` | **1438.5 MB/s (947–2571)** | N/A | N/A | **2503.2 MB/s (1903–2676)** | N/A | N/A | 0.37 (0.86c) / 0.61 (1.43c) | N/A | 1.71 / N/A ms |
| `socks` | **1971.0 MB/s (864–2428)** | N/A | N/A | **2523.3 MB/s (1935–2608)** | N/A | N/A | 0.41 (0.99c) / 0.66 (1.57c) | N/A | 1.74 / N/A ms |
