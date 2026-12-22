## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.22 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **478.4 MB/s (432–533)** | 286.9 MB/s (248–363) | +66.7% | **601.1 MB/s (334–665)** | 542.3 MB/s (510–573) | +10.8% | 2.66 (1.42c) / 2.29 (1.23c) | 3.22 (1.75c) / 2.20 (1.19c) | 2.19 / 15.26 ms |
| `ss-chacha20` | **474.1 MB/s (437–534)** | 247.8 MB/s (241–301) | +91.3% | **607.4 MB/s (559–622)** | 509.6 MB/s (492–533) | +19.2% | 2.64 (1.57c) / 2.86 (1.70c) | 3.71 (1.88c) / 2.22 (1.13c) | 1.82 / 2.07 ms |
| `ss-2022` | **660.6 MB/s (549–764)** | 414.6 MB/s (362–601) | +59.3% | **1124.0 MB/s (987–1129)** | 1068.2 MB/s (878–1166) | +5.2% | 1.10 (1.20c) / 1.34 (1.47c) | 1.25 (1.28c) / 1.25 (1.28c) | 1.97 / 2.52 ms |
| `vless-plain` | **1052.6 MB/s (778–1548)** | 1055.0 MB/s (776–1998) | -0.2% | **2229.9 MB/s (1888–2360)** | 2165.8 MB/s (1863–2437) | +3.0% | 0.39 (0.84c) / 0.46 (1.00c) | 0.46 (1.00c) / 0.66 (1.42c) | 1.91 / 1.96 ms |
| `vless-tls-vision` | **577.9 MB/s (528–675)** | 330.2 MB/s (254–382) | +75.0% | **708.8 MB/s (672–733)** | 592.4 MB/s (565–642) | +19.6% | 2.00 (1.40c) / 1.88 (1.31c) | 2.73 (1.63c) / 2.20 (1.31c) | 5.16 / 3.16 ms |
| `trojan-tls` | **598.1 MB/s (564–602)** | 379.2 MB/s (287–402) | +57.7% | **747.4 MB/s (737–786)** | 626.2 MB/s (567–642) | +19.4% | 2.05 (1.55c) / 2.20 (1.66c) | 2.81 (1.73c) / 1.98 (1.22c) | 5.12 / 3.11 ms |
| `hysteria2` | **100.9 MB/s (93–103)** | 91.0 MB/s (87–92) | +10.9% | **105.3 MB/s (102–117)** | 86.5 MB/s (86–87) | +21.8% | 9.08 (0.96c) / 16.48 (1.75c) | 21.68 (1.88c) / 15.21 (1.32c) | 1.85 / 1.98 ms |
| `snell-v6` | **746.4 MB/s (582–813)** | 273.3 MB/s (215–303) | +173.1% | **997.2 MB/s (953–1070)** | 467.7 MB/s (460–495) | +113.2% | 1.47 (1.48c) / 1.64 (1.65c) | 4.49 (2.13c) / 1.95 (0.93c) | 2.09 / 2.48 ms |
| `vmess` | **488.0 MB/s (388–655)** | 221.5 MB/s (172–294) | +120.3% | **576.4 MB/s (565–600)** | 539.0 MB/s (495–545) | +6.9% | 2.98 (1.72c) / 2.49 (1.44c) | 3.42 (1.79c) / 2.22 (1.17c) | 1.92 / 2.14 ms |
| `anytls` | **557.5 MB/s (470–670)** | 484.1 MB/s (382–511) | +15.2% | **709.6 MB/s (674–751)** | 906.1 MB/s (839–938) | -21.7% | 2.15 (1.52c) / 2.15 (1.52c) | 1.71 (1.52c) / 1.90 (1.70c) | 1.68 / 1.77 ms |
| `tuic` | **104.6 MB/s (101–107)** | 90.6 MB/s (87–94) | +15.4% | **106.4 MB/s (104–107)** | 85.9 MB/s (86–87) | +23.8% | 9.20 (0.98c) / 16.80 (1.78c) | 23.07 (1.99c) / 15.14 (1.30c) | 1.74 / 2.03 ms |
| `http` | **1538.5 MB/s (708–2084)** | 1355.6 MB/s (718–1710) | +13.5% | **2436.7 MB/s (2137–2573)** | 2287.4 MB/s (1746–2366) | +6.5% | 0.49 (1.17c) / 0.54 (1.29c) | 0.44 (0.92c) / 0.61 (1.28c) | 1.78 / 1.95 ms |
| `socks` | **1394.5 MB/s (945–1809)** | 765.8 MB/s (608–1932) | +82.1% | **2308.5 MB/s (1907–2696)** | 2303.4 MB/s (1875–2379) | +0.2% | 0.39 (0.89c) / 0.66 (1.50c) | 0.59 (1.25c) / 0.68 (1.46c) | 2.13 / 1.94 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.83 / 13.96 ms | 2.19 / 15.26 ms | 12.69 / 25.19 ms |
| `ss-chacha20` | 0.71 / 0.82 ms | 1.82 / 2.07 ms | 12.00 / 23.58 ms |
| `ss-2022` | 0.78 / 1.14 ms | 1.97 / 2.52 ms | 12.51 / 26.73 ms |
| `vless-plain` | 0.81 / 0.81 ms | 1.91 / 1.96 ms | 12.69 / 22.91 ms |
| `vless-tls-vision` | 4.12 / 1.97 ms | 5.16 / 3.16 ms | 15.33 / 15.65 ms |
| `trojan-tls` | 4.10 / 1.98 ms | 5.12 / 3.11 ms | 15.44 / 21.87 ms |
| `hysteria2` | 0.47 / 0.54 ms | 1.85 / 1.98 ms | 11.84 / 24.27 ms |
| `snell-v6` | 0.79 / 0.93 ms | 2.09 / 2.48 ms | 12.79 / 20.52 ms |
| `vmess` | 0.71 / 0.83 ms | 1.92 / 2.14 ms | 12.67 / 25.01 ms |
| `anytls` | 0.46 / 0.58 ms | 1.68 / 1.77 ms | 12.24 / 23.39 ms |
| `tuic` | 0.47 / 0.55 ms | 1.74 / 2.03 ms | 12.55 / 26.23 ms |
| `http` | 0.86 / 1.01 ms | 1.78 / 1.95 ms | 2.00 / 26.34 ms |
| `socks` | 1.39 / 1.34 ms | 2.13 / 1.94 ms | 13.32 / 15.74 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **478.4 MB/s (432–533)** | 656.2 MB/s (385–707) | -27.1% | **601.1 MB/s (334–665)** | 645.7 MB/s (601–664) | -6.9% | 2.66 (1.42c) / 2.29 (1.23c) | 2.32 (1.48c) / 2.56 (1.63c) | 2.19 / 2.13 ms |
| `ss-chacha20` | **474.1 MB/s (437–534)** | 483.4 MB/s (377–504) | -1.9% | **607.4 MB/s (559–622)** | 578.8 MB/s (536–583) | +4.9% | 2.64 (1.57c) / 2.86 (1.70c) | 2.52 (1.42c) / 2.71 (1.53c) | 1.82 / 1.85 ms |
| `ss-2022` | **660.6 MB/s (549–764)** | 940.1 MB/s (420–1061) | -29.7% | **1124.0 MB/s (987–1129)** | 1082.9 MB/s (976–1175) | +3.8% | 1.10 (1.20c) / 1.34 (1.47c) | 1.15 (1.24c) / 1.37 (1.48c) | 1.97 / 2.24 ms |
| `vless-plain` | **1052.6 MB/s (778–1548)** | 828.0 MB/s (605–1197) | +27.1% | **2229.9 MB/s (1888–2360)** | 2172.3 MB/s (2055–2400) | +2.6% ⚠️ | 0.39 (0.84c) / 0.46 (1.00c) | 0.49 (1.07c) / 0.73 (1.61c) | 1.91 / 1.73 ms |
| `vless-tls-vision` | **577.9 MB/s (528–675)** | 497.4 MB/s (385–627) | +16.2% | **708.8 MB/s (672–733)** | 704.0 MB/s (659–708) | +0.7% | 2.00 (1.40c) / 1.88 (1.31c) | 2.44 (1.68c) / 1.85 (1.28c) | 5.16 / 2.81 ms |
| `trojan-tls` | **598.1 MB/s (564–602)** | 666.2 MB/s (349–697) | -10.2% | **747.4 MB/s (737–786)** | 683.9 MB/s (655–711) | +9.3% | 2.05 (1.55c) / 2.20 (1.66c) | 2.27 (1.56c) / 2.29 (1.57c) | 5.12 / 2.75 ms |
| `hysteria2` | **100.9 MB/s (93–103)** | 66.3 MB/s (61–70) | +52.1% | **105.3 MB/s (102–117)** | 50.6 MB/s (50–51) | +107.9% | 9.08 (0.96c) / 16.48 (1.75c) | 30.79 (1.56c) / 25.27 (1.28c) | 1.85 / 1.84 ms |
| `snell-v6` | **746.4 MB/s (582–813)** | 411.6 MB/s (349–671) | +81.3% | **997.2 MB/s (953–1070)** | 922.5 MB/s (834–951) | +8.1% | 1.47 (1.48c) / 1.64 (1.65c) | 1.56 (1.41c) / 1.73 (1.56c) | 2.09 / 2.22 ms |
| `vmess` | **488.0 MB/s (388–655)** | N/A | N/A | **576.4 MB/s (565–600)** | N/A | N/A | 2.98 (1.72c) / 2.49 (1.44c) | N/A | 1.92 / N/A ms |
| `anytls` | **557.5 MB/s (470–670)** | N/A | N/A | **709.6 MB/s (674–751)** | N/A | N/A | 2.15 (1.52c) / 2.15 (1.52c) | N/A | 1.68 / N/A ms |
| `tuic` | **104.6 MB/s (101–107)** | N/A | N/A | **106.4 MB/s (104–107)** | N/A | N/A | 9.20 (0.98c) / 16.80 (1.78c) | N/A | 1.74 / N/A ms |
| `http` | **1538.5 MB/s (708–2084)** | N/A | N/A | **2436.7 MB/s (2137–2573)** | N/A | N/A | 0.49 (1.17c) / 0.54 (1.29c) | N/A | 1.78 / N/A ms |
| `socks` | **1394.5 MB/s (945–1809)** | N/A | N/A | **2308.5 MB/s (1907–2696)** | N/A | N/A | 0.39 (0.89c) / 0.66 (1.50c) | N/A | 2.13 / N/A ms |
