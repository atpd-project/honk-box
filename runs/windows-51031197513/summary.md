## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.23 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **539.6 MB/s (474–650)** | 338.1 MB/s (217–472) | +59.6% | **838.4 MB/s (770–863)** | 723.3 MB/s (604–774) | +15.9% | 1.56 (1.29c) / 2.29 (1.90c) | 2.27 (1.58c) / 1.59 (1.11c) | 2.16 / 2.55 ms |
| `ss-chacha20` | **529.5 MB/s (305–674)** | 270.2 MB/s (237–337) | +96.0% | **682.0 MB/s (651–705)** | 597.4 MB/s (558–618) | +14.2% | 1.98 (1.34c) / 2.59 (1.76c) | 2.90 (1.72c) / 2.10 (1.24c) | 1.90 / 2.28 ms |
| `ss-2022` | **998.2 MB/s (788–1080)** | 454.0 MB/s (305–560) | +119.9% | **1326.1 MB/s (1100–1353)** | 1169.1 MB/s (1059–1327) | +13.4% | 0.98 (1.25c) / 1.32 (1.69c) | 1.02 (1.20c) / 1.12 (1.31c) | 2.53 / 15.14 ms |
| `ss-2022-multi` | **675.6 MB/s (514–723)** | 339.6 MB/s (327–429) | +98.9% | **1129.4 MB/s (1016–1219)** | 1220.8 MB/s (1017–1254) | -7.5% | 0.73 (0.82c) / 1.20 (1.33c) | 1.07 (1.24c) / 0.78 (0.90c) | 12.38 / 13.60 ms |
| `vless-plain` | **1293.9 MB/s (840–1456)** | 785.1 MB/s (365–1349) | +64.8% | **2127.7 MB/s (2070–2197)** | 1879.3 MB/s (1647–2013) | +13.2% | 0.49 (1.04c) / 0.68 (1.46c) | 0.64 (1.17c) / 0.76 (1.39c) | 1.81 / 13.29 ms |
| `vless-tls-vision` | **541.1 MB/s (468–616)** | 423.7 MB/s (367–495) | +27.7% | **863.4 MB/s (847–904)** | 781.9 MB/s (744–801) | +10.4% | 1.44 (1.25c) / 2.08 (1.81c) | 1.90 (1.47c) / 1.56 (1.21c) | 15.03 / 15.77 ms |
| `trojan-tls` | **702.9 MB/s (550–813)** | 518.7 MB/s (425–619) | +35.5% | **927.0 MB/s (865–974)** | 808.6 MB/s (767–860) | +14.6% | 1.17 (1.09c) / 2.12 (1.97c) | 1.85 (1.50c) / 1.59 (1.28c) | 15.01 / 15.60 ms |
| `hysteria2`¹ | **123.9 MB/s (120–126)** | 107.4 MB/s (100–113) | +15.3% | **148.3 MB/s (147–164)** | 143.2 MB/s (142–144) | +3.6% | 6.20 (0.94c) / 10.69 (1.62c) | 13.35 (1.91c) / 9.11 (1.30c) | 7.18 / 14.53 ms |
| `snell-v6` | **673.8 MB/s (609–686)** | 351.5 MB/s (306–453) | +91.7% | **1120.9 MB/s (1032–1173)** | 658.5 MB/s (545–662) | +70.2% | 1.07 (1.18c) / 1.44 (1.59c) | 2.93 (1.84c) / 1.44 (0.90c) | 2.39 / 15.65 ms |
| `vmess` | **799.4 MB/s (511–859)** | 214.1 MB/s (166–276) | +273.4% | **800.6 MB/s (746–809)** | 668.6 MB/s (639–721) | +19.7% | 1.66 (1.31c) / 2.03 (1.60c) | 1.88 (1.27c) / 1.85 (1.25c) | 2.10 / 2.32 ms |
| `anytls`¹ | **552.8 MB/s (484–829)** | 663.4 MB/s (489–758) | -16.7% | **860.8 MB/s (824–902)** | 1069.0 MB/s (972–1122) | -19.5% | 1.69 (1.44c) / 1.90 (1.63c) | 1.22 (1.30c) / 1.47 (1.56c) | 1.82 / 1.86 ms |
| `tuic`¹ | **133.7 MB/s (132–141)** | 106.2 MB/s (102–115) | +25.9% | **158.2 MB/s (148–164)** | 142.7 MB/s (139–144) | +10.9% | 6.08 (0.94c) / 10.62 (1.65c) | 12.67 (1.80c) / 9.40 (1.34c) | 11.95 / 15.48 ms |
| `http` | **909.4 MB/s (861–1828)** | 810.7 MB/s (456–1890) | +12.2% | **1960.9 MB/s (1643–2151)** | 1857.4 MB/s (1543–2013) | +5.6% | 0.59 (1.12c) / 0.68 (1.31c) | 0.54 (0.96c) / 0.73 (1.32c) | 1.95 / 13.11 ms |
| `socks` | **928.7 MB/s (866–1402)** | 682.8 MB/s (572–882) | +36.0% | **2079.3 MB/s (1991–2153)** | 1717.0 MB/s (1493–1885) | +21.1% | 0.51 (1.06c) / 0.68 (1.42c) | 0.66 (1.12c) / 0.59 (1.00c) | 1.99 / 7.78 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.76 / 1.05 ms | 2.16 / 2.55 ms | 13.04 / 27.57 ms |
| `ss-chacha20` | 0.75 / 0.92 ms | 1.90 / 2.28 ms | 12.49 / 24.74 ms |
| `ss-2022` | 0.98 / 13.70 ms | 2.53 / 15.14 ms | 13.20 / 26.49 ms |
| `ss-2022-multi` | 10.72 / 11.95 ms | 12.38 / 13.60 ms | 13.40 / 27.94 ms |
| `vless-plain` | 0.70 / 11.86 ms | 1.81 / 13.29 ms | 12.60 / 27.15 ms |
| `vless-tls-vision` | 13.69 / 14.14 ms | 15.03 / 15.77 ms | 15.82 / 28.33 ms |
| `trojan-tls` | 13.75 / 14.04 ms | 15.01 / 15.60 ms | 15.66 / 28.50 ms |
| `hysteria2` | 5.49 / 12.46 ms | 7.18 / 14.53 ms | 13.28 / 25.13 ms |
| `snell-v6` | 0.85 / 13.62 ms | 2.39 / 15.65 ms | 13.24 / 26.81 ms |
| `vmess` | 0.74 / 0.89 ms | 2.10 / 2.32 ms | 12.68 / 26.51 ms |
| `anytls` | 0.51 / 0.55 ms | 1.82 / 1.86 ms | 12.71 / 25.13 ms |
| `tuic` | 10.37 / 13.32 ms | 11.95 / 15.48 ms | 13.02 / 24.76 ms |
| `http` | 0.91 / 11.85 ms | 1.95 / 13.11 ms | 12.41 / 27.30 ms |
| `socks` | 1.29 / 6.96 ms | 1.99 / 7.78 ms | 12.83 / 19.29 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **539.6 MB/s (474–650)** | 504.7 MB/s (271–910) | +6.9% | **838.4 MB/s (770–863)** | 818.9 MB/s (760–863) | +2.4% | 1.56 (1.29c) / 2.29 (1.90c) | 1.73 (1.42c) / 2.05 (1.68c) | 2.16 / 7.67 ms |
| `ss-chacha20` | **529.5 MB/s (305–674)** | 496.3 MB/s (304–610) | +6.7% | **682.0 MB/s (651–705)** | 686.1 MB/s (642–703) | -0.6% | 1.98 (1.34c) / 2.59 (1.76c) | 2.34 (1.58c) / 2.37 (1.59c) | 1.90 / 2.15 ms |
| `ss-2022` | **998.2 MB/s (788–1080)** | 678.9 MB/s (604–1140) | +47.0% | **1326.1 MB/s (1100–1353)** | 1339.6 MB/s (1325–1379) | -1.0% | 0.98 (1.25c) / 1.32 (1.69c) | 0.93 (1.25c) / 1.20 (1.62c) | 2.53 / 2.31 ms |
| `ss-2022-multi` | **675.6 MB/s (514–723)** | 588.5 MB/s (535–775) | +14.8% | **1129.4 MB/s (1016–1219)** | 1332.3 MB/s (1212–1393) | -15.2% ⚠️ | 0.73 (0.82c) / 1.20 (1.33c) | 0.95 (1.25c) / 1.27 (1.66c) | 12.38 / 2.17 ms |
| `vless-plain` | **1293.9 MB/s (840–1456)** | 1038.6 MB/s (918–2040) | +24.6% | **2127.7 MB/s (2070–2197)** | 1947.4 MB/s (1430–1981) | +9.3% | 0.49 (1.04c) / 0.68 (1.46c) | 0.54 (0.97c) / 0.73 (1.33c) | 1.81 / 1.91 ms |
| `vless-tls-vision` | **541.1 MB/s (468–616)** | 457.2 MB/s (314–586) | +18.4% | **863.4 MB/s (847–904)** | 887.5 MB/s (752–912) | -2.7% | 1.44 (1.25c) / 2.08 (1.81c) | 1.59 (1.37c) / 2.00 (1.73c) | 15.03 / 15.77 ms |
| `trojan-tls` | **702.9 MB/s (550–813)** | 623.7 MB/s (398–874) | +12.7% | **927.0 MB/s (865–974)** | 872.0 MB/s (838–911) | +6.3% | 1.17 (1.09c) / 2.12 (1.97c) | 1.81 (1.58c) / 1.73 (1.52c) | 15.01 / 15.69 ms |
| `hysteria2`¹ | **123.9 MB/s (120–126)** | 105.1 MB/s (80–108) | +17.9% | **148.3 MB/s (147–164)** | 76.7 MB/s (73–80) | +93.4% | 6.20 (0.94c) / 10.69 (1.62c) | 14.99 (1.15c) / 14.57 (1.12c) | 7.18 / 2.24 ms |
| `snell-v6` | **673.8 MB/s (609–686)** | 492.6 MB/s (431–838) | +36.8% | **1120.9 MB/s (1032–1173)** | 1104.3 MB/s (994–1115) | +1.5% | 1.07 (1.18c) / 1.44 (1.59c) | 1.22 (1.31c) / 1.61 (1.73c) | 2.39 / 7.61 ms |
| `vmess` | **799.4 MB/s (511–859)** | N/A | N/A | **800.6 MB/s (746–809)** | N/A | N/A | 1.66 (1.31c) / 2.03 (1.60c) | N/A | 2.10 / N/A ms |
| `anytls`¹ | **552.8 MB/s (484–829)** | N/A | N/A | **860.8 MB/s (824–902)** | N/A | N/A | 1.69 (1.44c) / 1.90 (1.63c) | N/A | 1.82 / N/A ms |
| `tuic`¹ | **133.7 MB/s (132–141)** | N/A | N/A | **158.2 MB/s (148–164)** | N/A | N/A | 6.08 (0.94c) / 10.62 (1.65c) | N/A | 11.95 / N/A ms |
| `http` | **909.4 MB/s (861–1828)** | N/A | N/A | **1960.9 MB/s (1643–2151)** | N/A | N/A | 0.59 (1.12c) / 0.68 (1.31c) | N/A | 1.95 / N/A ms |
| `socks` | **928.7 MB/s (866–1402)** | N/A | N/A | **2079.3 MB/s (1991–2153)** | N/A | N/A | 0.51 (1.06c) / 0.68 (1.42c) | N/A | 1.99 / N/A ms |
