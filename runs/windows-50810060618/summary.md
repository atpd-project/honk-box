## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **874.4 MB/s (735–948)** | 545.3 MB/s (363–797) | +60.4% | **1383.1 MB/s (1330–1429)** | 1227.8 MB/s (1140–1273) | +12.6% | 0.93 (1.28c) / 1.34 (1.85c) | 1.37 (1.66c) / 0.95 (1.15c) | 11.06 / 1.05 ms |
| `ss-chacha20` | **681.1 MB/s (649–960)** | 444.2 MB/s (355–547) | +53.3% | **1293.6 MB/s (1105–1338)** | 1043.8 MB/s (996–1103) | +23.9% | 1.17 (1.48c) / 1.64 (2.06c) | 1.66 (1.73c) / 1.12 (1.17c) | 1.02 / 1.14 ms |
| `ss-2022` | **974.0 MB/s (771–1282)** | 479.7 MB/s (399–573) | +103.0% | **2433.6 MB/s (1631–2475)** | 2246.2 MB/s (1680–2340) | +8.3% | 0.54 (1.19c) / 0.59 (1.30c) | 0.61 (1.23c) / 0.44 (0.88c) | 1.04 / 6.42 ms |
| `vless-plain` | **2219.8 MB/s (1067–4725)** | 1083.0 MB/s (618–4451) | +105.0% | **3856.2 MB/s (3168–4967)** | 4071.9 MB/s (3324–4452) | -5.3% | 0.12 (0.48c) / 0.39 (1.53c) | 0.22 (0.84c) / 0.27 (1.03c) | 0.94 / 1.12 ms |
| `vless-tls-vision` | **866.4 MB/s (435–968)** | 790.0 MB/s (521–794) | +9.7% | **1514.3 MB/s (1424–1545)** | 1239.6 MB/s (1085–1346) | +22.2% | 0.88 (1.32c) / 1.32 (1.98c) | 1.39 (1.70c) / 1.00 (1.22c) | 2.74 / 1.98 ms |
| `trojan-tls` | **876.8 MB/s (727–915)** | 824.3 MB/s (515–884) | +6.4% | **1543.0 MB/s (1503–1625)** | 1370.4 MB/s (1240–1389) | +12.6% | 0.81 (1.25c) / 1.15 (1.77c) | 1.20 (1.59c) / 0.90 (1.20c) | 2.85 / 2.01 ms |
| `hysteria2` | **43.1 MB/s (27–61)** | 32.0 MB/s (27–47) | +34.4% | **168.5 MB/s (165–169)** | 136.2 MB/s (112–144) | +23.7% | 3.61 (0.61c) / 6.42 (1.08c) | 8.69 (1.14c) / 6.57 (0.86c) | 11.04 / 1.14 ms |
| `snell-v6` | **1103.8 MB/s (763–1356)** | 453.9 MB/s (351–593) | +143.2% | **2159.9 MB/s (2122–2218)** | 1030.6 MB/s (994–1052) | +109.6% | 0.61 (1.32c) / 0.95 (2.06c) | 1.85 (1.90c) / 0.98 (1.00c) | 1.17 / 1.43 ms |
| `vmess` | **861.8 MB/s (508–1166)** | 317.5 MB/s (256–795) | +171.4% | **1318.5 MB/s (1291–1342)** | 1144.1 MB/s (1050–1172) | +15.2% | 0.98 (1.28c) / 1.47 (1.93c) | 1.51 (1.71c) / 0.93 (1.05c) | 11.95 / 1.22 ms |
| `anytls` | **775.1 MB/s (449–1001)** | 682.2 MB/s (673–1172) | +13.6% | **1354.1 MB/s (1164–1423)** | 1881.6 MB/s (1675–1950) | -28.0% | 0.81 (1.07c) / 1.34 (1.78c) | 0.83 (1.53c) / 0.85 (1.58c) | 1.39 / 0.96 ms |
| `tuic` | **43.9 MB/s (36–82)** | 40.4 MB/s (33–43) | +8.8% | **172.2 MB/s (166–173)** | 144.6 MB/s (134–155) | +19.0% | 4.54 (0.77c) / 7.84 (1.33c) | 8.62 (1.23c) / 5.59 (0.80c) | 11.00 / 1.10 ms |
| `http` | **2157.9 MB/s (1145–4475)** | 1657.8 MB/s (694–3414) | +30.2% | **4732.1 MB/s (3709–5037)** | 3847.4 MB/s (3011–4396) | +23.0% | 0.17 (0.77c) / 0.27 (1.21c) | 0.24 (0.91c) / 0.32 (1.18c) | 1.04 / 1.07 ms |
| `socks` | **1233.0 MB/s (913–3061)** | 1676.1 MB/s (670–3846) | -26.4% | **4506.2 MB/s (4359–4736)** | 3929.2 MB/s (3052–4424) | +14.7% | 0.15 (0.67c) / 0.44 (2.00c) | 0.27 (0.99c) / 0.29 (1.08c) | 1.08 / 1.13 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 10.31 / 0.43 ms | 11.06 / 1.05 ms | 11.46 / 21.76 ms |
| `ss-chacha20` | 0.38 / 0.45 ms | 1.02 / 1.14 ms | 11.53 / 15.53 ms |
| `ss-2022` | 0.41 / 5.71 ms | 1.04 / 6.42 ms | 11.67 / 16.33 ms |
| `vless-plain` | 0.37 / 0.48 ms | 0.94 / 1.12 ms | 11.15 / 15.58 ms |
| `vless-tls-vision` | 2.11 / 1.26 ms | 2.74 / 1.98 ms | 13.23 / 23.94 ms |
| `trojan-tls` | 2.18 / 1.27 ms | 2.85 / 2.01 ms | 14.08 / 24.73 ms |
| `hysteria2` | 10.31 / 0.32 ms | 11.04 / 1.14 ms | 11.80 / 23.64 ms |
| `snell-v6` | 0.40 / 0.46 ms | 1.17 / 1.43 ms | 11.50 / 1.59 ms |
| `vmess` | 10.85 / 0.47 ms | 11.95 / 1.22 ms | 12.32 / 1.80 ms |
| `anytls` | 0.40 / 0.29 ms | 1.39 / 0.96 ms | 12.44 / 22.97 ms |
| `tuic` | 10.19 / 0.29 ms | 11.00 / 1.10 ms | 11.85 / 19.84 ms |
| `http` | 0.48 / 0.54 ms | 1.04 / 1.07 ms | 11.93 / 14.29 ms |
| `socks` | 0.70 / 0.76 ms | 1.08 / 1.13 ms | 11.74 / 14.91 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **874.4 MB/s (735–948)** | 931.0 MB/s (573–1066) | -6.1% | **1383.1 MB/s (1330–1429)** | 1440.6 MB/s (1333–1466) | -4.0% | 0.93 (1.28c) / 1.34 (1.85c) | 1.20 (1.70c) / 1.10 (1.56c) | 11.06 / 15.13 ms |
| `ss-chacha20` | **681.1 MB/s (649–960)** | 508.1 MB/s (392–1134) | +34.1% | **1293.6 MB/s (1105–1338)** | 1246.0 MB/s (1206–1265) | +3.8% | 1.17 (1.48c) / 1.64 (2.06c) | 1.27 (1.57c) / 1.32 (1.63c) | 1.02 / 1.12 ms |
| `ss-2022` | **974.0 MB/s (771–1282)** | 857.2 MB/s (507–1042) | +13.6% | **2433.6 MB/s (1631–2475)** | 2380.7 MB/s (2264–2424) | +2.2% | 0.54 (1.19c) / 0.59 (1.30c) | 0.64 (1.50c) / 0.73 (1.74c) | 1.04 / 1.13 ms |
| `vless-plain` | **2219.8 MB/s (1067–4725)** | 494.3 MB/s (274–3555) | +349.1% | **3856.2 MB/s (3168–4967)** | 4004.9 MB/s (2722–4478) | -3.7% | 0.12 (0.48c) / 0.39 (1.53c) | 0.24 (0.85c) / 0.32 (1.11c) | 0.94 / 0.99 ms |
| `vless-tls-vision` | **866.4 MB/s (435–968)** | 605.5 MB/s (474–1397) | +43.1% | **1514.3 MB/s (1424–1545)** | 1504.2 MB/s (1386–1529) | +0.7% | 0.88 (1.32c) / 1.32 (1.98c) | 1.12 (1.67c) / 0.83 (1.23c) | 2.74 / 1.63 ms |
| `trojan-tls` | **876.8 MB/s (727–915)** | 724.6 MB/s (559–880) | +21.0% | **1543.0 MB/s (1503–1625)** | 1459.4 MB/s (1252–1510) | +5.7% | 0.81 (1.25c) / 1.15 (1.77c) | 0.83 (1.17c) / 1.20 (1.69c) | 2.85 / 1.63 ms |
| `hysteria2` | **43.1 MB/s (27–61)** | 55.4 MB/s (53–67) | -22.3% | **168.5 MB/s (165–169)** | 66.8 MB/s (58–74) | +152.4% | 3.61 (0.61c) / 6.42 (1.08c) | 10.35 (0.68c) / 9.28 (0.61c) | 11.04 / 1.35 ms |
| `snell-v6` | **1103.8 MB/s (763–1356)** | 523.9 MB/s (348–876) | +110.7% | **2159.9 MB/s (2122–2218)** | 1673.8 MB/s (1579–1829) | +29.0% | 0.61 (1.32c) / 0.95 (2.06c) | 0.81 (1.37c) / 1.02 (1.75c) | 1.17 / 1.57 ms |
| `vmess` | **861.8 MB/s (508–1166)** | N/A | N/A | **1318.5 MB/s (1291–1342)** | N/A | N/A | 0.98 (1.28c) / 1.47 (1.93c) | N/A | 11.95 / N/A ms |
| `anytls` | **775.1 MB/s (449–1001)** | N/A | N/A | **1354.1 MB/s (1164–1423)** | N/A | N/A | 0.81 (1.07c) / 1.34 (1.78c) | N/A | 1.39 / N/A ms |
| `tuic` | **43.9 MB/s (36–82)** | N/A | N/A | **172.2 MB/s (166–173)** | N/A | N/A | 4.54 (0.77c) / 7.84 (1.33c) | N/A | 11.00 / N/A ms |
| `http` | **2157.9 MB/s (1145–4475)** | N/A | N/A | **4732.1 MB/s (3709–5037)** | N/A | N/A | 0.17 (0.77c) / 0.27 (1.21c) | N/A | 1.04 / N/A ms |
| `socks` | **1233.0 MB/s (913–3061)** | N/A | N/A | **4506.2 MB/s (4359–4736)** | N/A | N/A | 0.15 (0.67c) / 0.44 (2.00c) | N/A | 1.08 / N/A ms |
