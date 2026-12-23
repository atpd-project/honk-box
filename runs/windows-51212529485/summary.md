## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.27 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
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
| `ss-aes256` | **619.5 MB/s (322–725)** | 323.8 MB/s (266–355) | +91.3% | **655.6 MB/s (593–672)** | 543.0 MB/s (530–557) | +20.7% | 2.47 (1.58c) / 2.44 (1.56c) | 3.30 (1.79c) / 2.10 (1.14c) | 1.83 / 2.29 ms |
| `ss-chacha20` | **472.2 MB/s (446–595)** | 277.2 MB/s (244–330) | +70.4% | **570.6 MB/s (555–616)** | 516.2 MB/s (496–530) | +10.5% | 2.71 (1.58c) / 2.88 (1.68c) | 3.59 (1.84c) / 2.37 (1.21c) | 2.26 / 12.68 ms |
| `ss-2022` | **768.7 MB/s (645–868)** | 586.5 MB/s (410–643) | +31.1% | **1263.6 MB/s (1145–1274)** | 1023.4 MB/s (996–1110) | +23.5% | 1.00 (1.24c) / 1.42 (1.75c) | 1.47 (1.51c) / 1.29 (1.34c) | 1.81 / 2.08 ms |
| `ss-2022-multi` | **621.2 MB/s (478–817)** | 482.8 MB/s (451–783) | +28.7% | **1137.1 MB/s (962–1174)** | 1033.9 MB/s (936–1131) | +10.0% | 0.95 (1.05c) / 1.34 (1.48c) | 1.42 (1.47c) / 1.20 (1.24c) | 2.01 / 1.94 ms |
| `vless-plain` | **1149.7 MB/s (827–1508)** | 811.9 MB/s (435–1286) | +41.6% | **2155.9 MB/s (1648–2343)** | 1969.0 MB/s (1621–2361) | +9.5% | 0.29 (0.61c) / 0.73 (1.52c) | 0.49 (0.95c) / 0.56 (1.09c) | 1.91 / 1.93 ms |
| `vless-tls-vision` | **483.8 MB/s (398–606)** | 323.6 MB/s (301–372) | +49.5% | **696.0 MB/s (678–714)** | 624.0 MB/s (565–638) | +11.5% | 1.78 (1.24c) / 2.17 (1.51c) | 3.10 (1.88c) / 2.00 (1.22c) | 5.00 / 3.16 ms |
| `trojan-tls` | **518.2 MB/s (404–653)** | 362.8 MB/s (294–376) | +42.8% | **764.1 MB/s (743–774)** | 616.6 MB/s (598–628) | +23.9% | 1.81 (1.37c) / 2.39 (1.82c) | 2.61 (1.60c) / 1.95 (1.20c) | 4.99 / 3.06 ms |
| `hysteria2`¹ | **95.9 MB/s (95–111)** | 90.5 MB/s (86–94) | +5.9% | **106.6 MB/s (104–118)** | 85.3 MB/s (85–86) | +25.0% | 8.98 (0.98c) / 16.09 (1.75c) | 22.80 (1.95c) / 14.92 (1.27c) | 1.85 / 2.10 ms |
| `snell-v6` | **530.8 MB/s (471–571)** | 256.5 MB/s (224–309) | +107.0% | **1056.8 MB/s (907–1089)** | 472.2 MB/s (467–499) | +123.8% | 1.39 (1.43c) / 1.56 (1.61c) | 4.66 (2.24c) / 1.93 (0.93c) | 2.10 / 2.49 ms |
| `vmess` | **484.4 MB/s (369–610)** | 304.1 MB/s (253–374) | +59.3% | **601.7 MB/s (564–613)** | 526.1 MB/s (506–549) | +14.4% | 2.44 (1.44c) / 3.08 (1.82c) | 3.30 (1.74c) / 2.20 (1.16c) | 1.88 / 2.19 ms |
| `anytls`¹ | **412.3 MB/s (268–575)** | 494.7 MB/s (410–506) | -16.6% | **570.2 MB/s (412–612)** | 874.6 MB/s (860–935) | -34.8% | 2.05 (1.08c) / 2.86 (1.50c) | 1.44 (1.28c) / 2.12 (1.89c) | 2.72 / 1.83 ms |
| `tuic`¹ | **100.6 MB/s (78–107)** | 92.0 MB/s (89–95) | +9.3% | **105.0 MB/s (104–108)** | 85.9 MB/s (85–86) | +22.3% | 9.25 (0.98c) / 17.41 (1.84c) | 22.31 (1.91c) / 15.60 (1.34c) | 1.74 / 1.91 ms |
| `http` | **1281.5 MB/s (1050–2164)** | 1264.3 MB/s (391–1918) | +1.4% | **2431.3 MB/s (2167–2667)** | 2282.6 MB/s (1616–2405) | +6.5% | 0.49 (1.18c) / 0.59 (1.42c) | 0.61 (1.27c) / 0.37 (0.76c) | 1.78 / 1.90 ms |
| `socks` | **1134.0 MB/s (836–2061)** | 1078.6 MB/s (421–1736) | +5.1% | **2567.1 MB/s (2450–2697)** | 2165.7 MB/s (1558–2363) | +18.5% | 0.32 (0.81c) / 0.78 (2.00c) | 0.59 (1.16c) / 0.56 (1.11c) | 1.75 / 1.92 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.74 / 0.91 ms | 1.83 / 2.29 ms | 12.15 / 22.92 ms |
| `ss-chacha20` | 0.77 / 11.30 ms | 2.26 / 12.68 ms | 12.48 / 25.26 ms |
| `ss-2022` | 0.71 / 0.97 ms | 1.81 / 2.08 ms | 11.93 / 16.92 ms |
| `ss-2022-multi` | 0.80 / 0.88 ms | 2.01 / 1.94 ms | 12.51 / 21.05 ms |
| `vless-plain` | 0.75 / 0.81 ms | 1.91 / 1.93 ms | 11.88 / 23.28 ms |
| `vless-tls-vision` | 3.99 / 2.04 ms | 5.00 / 3.16 ms | 15.28 / 26.39 ms |
| `trojan-tls` | 4.04 / 1.97 ms | 4.99 / 3.06 ms | 15.23 / 23.10 ms |
| `hysteria2` | 0.47 / 0.57 ms | 1.85 / 2.10 ms | 12.62 / 26.86 ms |
| `snell-v6` | 0.79 / 0.90 ms | 2.10 / 2.49 ms | 12.56 / 20.26 ms |
| `vmess` | 0.72 / 0.84 ms | 1.88 / 2.19 ms | 12.63 / 27.35 ms |
| `anytls` | 0.68 / 0.55 ms | 2.72 / 1.83 ms | 15.20 / 24.14 ms |
| `tuic` | 0.49 / 0.53 ms | 1.74 / 1.91 ms | 12.07 / 22.33 ms |
| `http` | 0.85 / 0.95 ms | 1.78 / 1.90 ms | 11.83 / 16.26 ms |
| `socks` | 1.19 / 1.34 ms | 1.75 / 1.92 ms | 1.85 / 15.18 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **619.5 MB/s (322–725)** | 483.5 MB/s (343–726) | +28.1% | **655.6 MB/s (593–672)** | 627.3 MB/s (586–674) | +4.5% | 2.47 (1.58c) / 2.44 (1.56c) | 2.34 (1.48c) / 2.49 (1.57c) | 1.83 / 1.82 ms |
| `ss-chacha20` | **472.2 MB/s (446–595)** | 411.5 MB/s (358–580) | +14.8% | **570.6 MB/s (555–616)** | 584.0 MB/s (549–598) | -2.3% | 2.71 (1.58c) / 2.88 (1.68c) | 2.83 (1.63c) / 2.76 (1.59c) | 2.26 / 2.02 ms |
| `ss-2022` | **768.7 MB/s (645–868)** | 594.7 MB/s (550–680) | +29.3% | **1263.6 MB/s (1145–1274)** | 1236.8 MB/s (1139–1266) | +2.2% | 1.00 (1.24c) / 1.42 (1.75c) | 1.22 (1.48c) / 1.34 (1.63c) | 1.81 / 1.86 ms |
| `ss-2022-multi` | **621.2 MB/s (478–817)** | 722.4 MB/s (530–995) | -14.0% | **1137.1 MB/s (962–1174)** | 1269.6 MB/s (1087–1320) | -10.4% | 0.95 (1.05c) / 1.34 (1.48c) | 1.22 (1.47c) / 1.22 (1.47c) | 2.01 / 1.86 ms |
| `vless-plain` | **1149.7 MB/s (827–1508)** | 706.8 MB/s (672–1127) | +62.7% | **2155.9 MB/s (1648–2343)** | 1787.9 MB/s (1390–1985) | +20.6% | 0.29 (0.61c) / 0.73 (1.52c) | 0.46 (0.78c) / 0.78 (1.31c) | 1.91 / 1.73 ms |
| `vless-tls-vision` | **483.8 MB/s (398–606)** | 675.0 MB/s (464–782) | -28.3% | **696.0 MB/s (678–714)** | 678.0 MB/s (663–724) | +2.7% | 1.78 (1.24c) / 2.17 (1.51c) | 2.00 (1.38c) / 2.59 (1.79c) | 5.00 / 2.76 ms |
| `trojan-tls` | **518.2 MB/s (404–653)** | 473.2 MB/s (368–602) | +9.5% | **764.1 MB/s (743–774)** | 664.8 MB/s (651–718) | +14.9% | 1.81 (1.37c) / 2.39 (1.82c) | 2.12 (1.45c) / 2.22 (1.51c) | 4.99 / 2.73 ms |
| `hysteria2`¹ | **95.9 MB/s (95–111)** | 65.5 MB/s (62–72) | +46.3% | **106.6 MB/s (104–118)** | 51.6 MB/s (51–53) | +106.6% | 8.98 (0.98c) / 16.09 (1.75c) | 30.20 (1.56c) / 24.34 (1.26c) | 1.85 / 1.83 ms |
| `snell-v6` | **530.8 MB/s (471–571)** | 523.2 MB/s (429–671) | +1.5% | **1056.8 MB/s (907–1089)** | 952.0 MB/s (826–974) | +11.0% | 1.39 (1.43c) / 1.56 (1.61c) | 1.44 (1.34c) / 1.88 (1.74c) | 2.10 / 2.13 ms |
| `vmess` | **484.4 MB/s (369–610)** | N/A | N/A | **601.7 MB/s (564–613)** | N/A | N/A | 2.44 (1.44c) / 3.08 (1.82c) | N/A | 1.88 / N/A ms |
| `anytls`¹ | **412.3 MB/s (268–575)** | N/A | N/A | **570.2 MB/s (412–612)** | N/A | N/A | 2.05 (1.08c) / 2.86 (1.50c) | N/A | 2.72 / N/A ms |
| `tuic`¹ | **100.6 MB/s (78–107)** | N/A | N/A | **105.0 MB/s (104–108)** | N/A | N/A | 9.25 (0.98c) / 17.41 (1.84c) | N/A | 1.74 / N/A ms |
| `http` | **1281.5 MB/s (1050–2164)** | N/A | N/A | **2431.3 MB/s (2167–2667)** | N/A | N/A | 0.49 (1.18c) / 0.59 (1.42c) | N/A | 1.78 / N/A ms |
| `socks` | **1134.0 MB/s (836–2061)** | N/A | N/A | **2567.1 MB/s (2450–2697)** | N/A | N/A | 0.32 (0.81c) / 0.78 (2.00c) | N/A | 1.75 / N/A ms |
