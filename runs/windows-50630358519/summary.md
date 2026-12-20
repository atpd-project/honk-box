## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.83 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **882.9 MB/s (725–1182)** | 435.2 MB/s (407–626) | +102.9% | **1339.7 MB/s (1197–1354)** | 1099.1 MB/s (1087–1173) | +21.9% | 1.07 (1.40c) / 1.20 (1.56c) | 1.47 (1.64c) / 1.07 (1.20c) | 1.05 / 14.84 ms |
| `ss-chacha20` | **959.5 MB/s (610–1041)** | 479.8 MB/s (408–664) | +100.0% | **1168.8 MB/s (1119–1214)** | 1061.6 MB/s (941–1115) | +10.1% | 1.42 (1.65c) / 1.22 (1.42c) | 1.61 (1.68c) / 1.42 (1.47c) | 6.60 / 1.08 ms |
| `ss-2022` | **1414.8 MB/s (934–2150)** | 974.5 MB/s (577–1364) | +45.2% | **2371.5 MB/s (2037–2451)** | 1863.0 MB/s (1608–2089) | +27.3% | 0.44 (1.02c) / 0.76 (1.76c) | 0.83 (1.55c) / 0.68 (1.28c) | 1.02 / 1.11 ms |
| `vless-plain` | **1296.0 MB/s (1217–4682)** | 760.5 MB/s (694–4156) | +70.4% | **4595.3 MB/s (3450–4772)** | 4362.4 MB/s (3065–4684) | +5.3% ⚠️ | 0.24 (1.06c) / 0.27 (1.17c) | 0.32 (1.29c) / 0.46 (1.89c) | 1.06 / 1.02 ms |
| `vless-tls-vision` | **855.7 MB/s (387–1185)** | 793.5 MB/s (586–847) | +7.8% | **1389.5 MB/s (1349–1441)** | 1302.0 MB/s (1148–1356) | +6.7% | 0.83 (1.16c) / 1.17 (1.64c) | 1.47 (1.85c) / 1.07 (1.36c) | 2.65 / 1.73 ms |
| `trojan-tls` | **881.6 MB/s (808–1298)** | 574.7 MB/s (423–631) | +53.4% | **1614.8 MB/s (1583–1636)** | 1188.1 MB/s (987–1321) | +35.9% | 0.64 (1.02c) / 1.29 (2.08c) | 1.47 (1.73c) / 1.05 (1.24c) | 2.61 / 1.81 ms |
| `hysteria2` | **48.9 MB/s (34–78)** | 35.1 MB/s (31–41) | +39.3% | **152.5 MB/s (150–157)** | 123.5 MB/s (118–136) | +23.5% | 4.66 (0.72c) / 7.08 (1.09c) | 8.59 (1.07c) / 6.40 (0.80c) | 1.05 / 1.23 ms |
| `snell-v6` | **883.9 MB/s (859–1177)** | 421.5 MB/s (392–559) | +109.7% | **1702.3 MB/s (1584–1946)** | 962.8 MB/s (950–982) | +76.8% | 0.56 (0.96c) / 1.00 (1.71c) | 1.98 (1.91c) / 1.29 (1.25c) | 1.35 / 1.38 ms |
| `vmess` | **1116.9 MB/s (857–1198)** | 371.1 MB/s (249–704) | +200.9% | **1178.9 MB/s (1152–1272)** | 1052.0 MB/s (1002–1076) | +12.1% | 1.32 (1.57c) / 1.49 (1.78c) | 1.69 (1.76c) / 1.49 (1.56c) | 1.00 / 1.30 ms |
| `anytls` | **751.7 MB/s (593–1309)** | 686.7 MB/s (634–1035) | +9.5% | **1542.2 MB/s (1342–1568)** | 1550.1 MB/s (1539–1636) | -0.5% | 0.81 (1.21c) / 1.15 (1.72c) | 1.00 (1.57c) / 0.93 (1.46c) | 0.88 / 0.97 ms |
| `tuic` | **53.9 MB/s (45–61)** | 30.3 MB/s (27–36) | +77.7% | **152.6 MB/s (150–158)** | 142.7 MB/s (125–155) | +7.0% | 4.35 (0.67c) / 7.71 (1.19c) | 8.59 (1.19c) / 5.96 (0.82c) | 0.97 / 15.42 ms |
| `http` | **1737.3 MB/s (1330–4590)** | 2064.9 MB/s (1229–3933) | -15.9% | **4669.7 MB/s (3906–4869)** | 3107.1 MB/s (2204–3925) | +50.3% | 0.22 (0.99c) / 0.29 (1.32c) | 0.29 (0.89c) / 0.37 (1.12c) | 1.02 / 1.09 ms |
| `socks` | **1910.3 MB/s (1516–4863)** | 893.1 MB/s (369–3748) | +113.9% | **3546.0 MB/s (2972–4739)** | 3864.3 MB/s (2287–4155) | -8.2% | 0.22 (0.81c) / 0.39 (1.44c) | 0.29 (0.93c) / 0.34 (1.08c) | 1.05 / 1.03 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.39 / 14.03 ms | 1.05 / 14.84 ms | 11.54 / 16.03 ms |
| `ss-chacha20` | 5.57 / 0.43 ms | 6.60 / 1.08 ms | 11.96 / 15.65 ms |
| `ss-2022` | 0.38 / 0.50 ms | 1.02 / 1.11 ms | 11.59 / 15.36 ms |
| `vless-plain` | 0.40 / 0.42 ms | 1.06 / 1.02 ms | 11.47 / 14.78 ms |
| `vless-tls-vision` | 2.05 / 1.10 ms | 2.65 / 1.73 ms | 13.52 / 19.72 ms |
| `trojan-tls` | 2.01 / 1.16 ms | 2.61 / 1.81 ms | 13.06 / 12.34 ms |
| `hysteria2` | 0.27 / 0.32 ms | 1.05 / 1.23 ms | 11.16 / 16.11 ms |
| `snell-v6` | 0.47 / 0.46 ms | 1.35 / 1.38 ms | 11.59 / 14.87 ms |
| `vmess` | 0.37 / 0.48 ms | 1.00 / 1.30 ms | 11.39 / 15.42 ms |
| `anytls` | 0.24 / 0.30 ms | 0.88 / 0.97 ms | 11.26 / 16.35 ms |
| `tuic` | 0.27 / 14.42 ms | 0.97 / 15.42 ms | 11.23 / 16.06 ms |
| `http` | 0.47 / 0.53 ms | 1.02 / 1.09 ms | 11.52 / 16.28 ms |
| `socks` | 0.70 / 0.69 ms | 1.05 / 1.03 ms | 11.64 / 15.63 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **882.9 MB/s (725–1182)** | 732.9 MB/s (689–966) | +20.5% | **1339.7 MB/s (1197–1354)** | 1309.3 MB/s (1217–1367) | +2.3% | 1.07 (1.40c) / 1.20 (1.56c) | 1.05 (1.36c) / 1.39 (1.81c) | 1.05 / 1.03 ms |
| `ss-chacha20` | **959.5 MB/s (610–1041)** | 676.2 MB/s (538–1031) | +41.9% | **1168.8 MB/s (1119–1214)** | 1203.4 MB/s (1168–1247) | -2.9% | 1.42 (1.65c) / 1.22 (1.42c) | 1.37 (1.66c) / 1.22 (1.48c) | 6.60 / 14.31 ms |
| `ss-2022` | **1414.8 MB/s (934–2150)** | 811.9 MB/s (727–1233) | +74.3% | **2371.5 MB/s (2037–2451)** | 2272.8 MB/s (1947–2328) | +4.3% | 0.44 (1.02c) / 0.76 (1.76c) | 0.59 (1.29c) / 0.64 (1.40c) | 1.02 / 1.10 ms |
| `vless-plain` | **1296.0 MB/s (1217–4682)** | 689.0 MB/s (524–877) | +88.1% | **4595.3 MB/s (3450–4772)** | 4074.2 MB/s (3773–4207) | +12.8% | 0.24 (1.06c) / 0.27 (1.17c) | 0.20 (0.78c) / 0.49 (1.95c) | 1.06 / 1.05 ms |
| `vless-tls-vision` | **855.7 MB/s (387–1185)** | 560.3 MB/s (351–1423) | +52.7% | **1389.5 MB/s (1349–1441)** | 1453.3 MB/s (1314–1519) | -4.4% | 0.83 (1.16c) / 1.17 (1.64c) | 1.00 (1.43c) / 0.93 (1.33c) | 2.65 / 1.58 ms |
| `trojan-tls` | **881.6 MB/s (808–1298)** | 917.5 MB/s (636–1252) | -3.9% | **1614.8 MB/s (1583–1636)** | 1465.5 MB/s (1232–1513) | +10.2% | 0.64 (1.02c) / 1.29 (2.08c) | 1.05 (1.49c) / 1.00 (1.42c) | 2.61 / 1.44 ms |
| `hysteria2` | **48.9 MB/s (34–78)** | 40.6 MB/s (36–46) | +20.3% | **152.5 MB/s (150–157)** | 62.5 MB/s (53–66) | +144.3% | 4.66 (0.72c) / 7.08 (1.09c) | 12.57 (0.77c) / 10.28 (0.63c) | 1.05 / 13.11 ms |
| `snell-v6` | **883.9 MB/s (859–1177)** | 629.6 MB/s (512–684) | +40.4% | **1702.3 MB/s (1584–1946)** | 1766.0 MB/s (1541–1860) | -3.6% | 0.56 (0.96c) / 1.00 (1.71c) | 0.81 (1.39c) / 0.88 (1.52c) | 1.35 / 1.17 ms |
| `vmess` | **1116.9 MB/s (857–1198)** | N/A | N/A | **1178.9 MB/s (1152–1272)** | N/A | N/A | 1.32 (1.57c) / 1.49 (1.78c) | N/A | 1.00 / N/A ms |
| `anytls` | **751.7 MB/s (593–1309)** | N/A | N/A | **1542.2 MB/s (1342–1568)** | N/A | N/A | 0.81 (1.21c) / 1.15 (1.72c) | N/A | 0.88 / N/A ms |
| `tuic` | **53.9 MB/s (45–61)** | N/A | N/A | **152.6 MB/s (150–158)** | N/A | N/A | 4.35 (0.67c) / 7.71 (1.19c) | N/A | 0.97 / N/A ms |
| `http` | **1737.3 MB/s (1330–4590)** | N/A | N/A | **4669.7 MB/s (3906–4869)** | N/A | N/A | 0.22 (0.99c) / 0.29 (1.32c) | N/A | 1.02 / N/A ms |
| `socks` | **1910.3 MB/s (1516–4863)** | N/A | N/A | **3546.0 MB/s (2972–4739)** | N/A | N/A | 0.22 (0.81c) / 0.39 (1.44c) | N/A | 1.05 / N/A ms |
