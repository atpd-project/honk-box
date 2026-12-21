## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.21 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `INTEL(R) XEON(R) PLATINUM 8573C` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **589.5 MB/s (514–723)** | 340.8 MB/s (280–364) | +73.0% | **682.2 MB/s (550–738)** | 515.1 MB/s (409–607) | +32.4% | 1.56 (1.04c) / 2.44 (1.62c) | 2.81 (1.39c) / 1.95 (0.97c) | 1.97 / 15.14 ms |
| `ss-chacha20` | **529.1 MB/s (310–589)** | 303.3 MB/s (235–394) | +74.5% | **489.2 MB/s (453–548)** | 534.0 MB/s (524–577) | -8.4% | 2.54 (1.25c) / 2.61 (1.28c) | 3.12 (1.70c) / 2.25 (1.22c) | 1.96 / 2.39 ms |
| `ss-2022` | **533.8 MB/s (425–649)** | 524.8 MB/s (491–683) | +1.7% | **858.7 MB/s (774–926)** | 1086.5 MB/s (813–1206) | -21.0% | 0.83 (0.71c) / 1.29 (1.11c) | 1.20 (1.23c) / 1.00 (1.03c) | 2.77 / 2.15 ms |
| `vless-plain` | **816.1 MB/s (663–1089)** | 590.0 MB/s (498–897) | +38.3% | **1327.5 MB/s (1199–1343)** | 1620.5 MB/s (1441–1904) | -18.1% | 0.34 (0.44c) / 0.81 (1.04c) | 0.61 (0.98c) / 0.68 (1.09c) | 1.99 / 7.32 ms |
| `vless-tls-vision` | **416.7 MB/s (323–474)** | 427.0 MB/s (361–499) | -2.4% | **630.1 MB/s (575–665)** | 535.0 MB/s (491–546) | +17.8% | 1.59 (0.99c) / 2.00 (1.25c) | 2.08 (1.09c) / 1.85 (0.97c) | 5.22 / 3.64 ms |
| `trojan-tls` | **496.9 MB/s (473–590)** | 374.6 MB/s (350–487) | +32.6% | **823.9 MB/s (619–887)** | 542.3 MB/s (516–568) | +51.9% | 1.71 (1.34c) / 1.71 (1.34c) | 2.49 (1.35c) / 1.64 (0.89c) | 4.51 / 3.84 ms |
| `hysteria2` | **106.2 MB/s (88–119)** | 139.3 MB/s (131–143) | -23.8% | **113.5 MB/s (88–134)** | 127.9 MB/s (123–130) | -11.3% | 8.08 (0.89c) / 11.77 (1.29c) | 9.77 (1.25c) / 8.45 (1.08c) | 2.17 / 15.03 ms |
| `snell-v6` | **653.2 MB/s (569–689)** | 332.0 MB/s (273–378) | +96.7% | **1107.3 MB/s (898–1159)** | 443.0 MB/s (425–446) | +149.9% | 1.29 (1.36c) / 1.42 (1.49c) | 3.22 (1.42c) / 1.76 (0.77c) | 2.13 / 3.13 ms |
| `vmess` | **592.2 MB/s (549–782)** | 344.6 MB/s (285–426) | +71.8% | **661.9 MB/s (449–755)** | 501.6 MB/s (461–515) | +31.9% | 1.81 (1.12c) / 2.47 (1.52c) | 2.56 (1.25c) / 1.69 (0.82c) | 1.90 / 13.26 ms |
| `anytls` | **613.4 MB/s (340–624)** | 495.8 MB/s (460–718) | +23.7% | **847.6 MB/s (744–873)** | 759.9 MB/s (709–840) | +11.5% | 1.47 (1.21c) / 2.17 (1.80c) | 1.39 (1.06c) / 1.56 (1.20c) | 6.81 / 1.88 ms |
| `tuic` | **123.0 MB/s (116–128)** | 134.0 MB/s (125–148) | -8.3% | **138.2 MB/s (132–144)** | 128.3 MB/s (126–129) | +7.7% | 6.54 (0.91c) / 11.47 (1.59c) | 10.18 (1.30c) / 8.25 (1.06c) | 1.82 / 2.50 ms |
| `http` | **938.9 MB/s (865–1737)** | 488.6 MB/s (435–807) | +92.2% | **2128.1 MB/s (1825–2203)** | 1507.0 MB/s (1213–1552) | +41.2% | 0.41 (0.84c) / 0.64 (1.29c) | 0.46 (0.66c) / 0.64 (0.91c) | 1.76 / 2.07 ms |
| `socks` | **1165.1 MB/s (921–1569)** | 573.0 MB/s (420–926) | +103.3% | **2053.9 MB/s (1685–2145)** | 1446.0 MB/s (1274–1591) | +42.0% | 0.56 (1.11c) / 0.61 (1.20c) | 0.49 (0.69c) / 0.59 (0.83c) | 1.81 / 2.16 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.73 / 13.83 ms | 1.97 / 15.14 ms | 12.55 / 27.53 ms |
| `ss-chacha20` | 0.72 / 0.98 ms | 1.96 / 2.39 ms | 12.29 / 26.00 ms |
| `ss-2022` | 1.22 / 1.01 ms | 2.77 / 2.15 ms | 13.10 / 26.67 ms |
| `vless-plain` | 0.77 / 6.00 ms | 1.99 / 7.32 ms | 12.54 / 25.10 ms |
| `vless-tls-vision` | 4.14 / 2.27 ms | 5.22 / 3.64 ms | 15.23 / 27.94 ms |
| `trojan-tls` | 3.48 / 2.51 ms | 4.51 / 3.84 ms | 14.76 / 27.96 ms |
| `hysteria2` | 0.54 / 12.56 ms | 2.17 / 15.03 ms | 12.81 / 25.74 ms |
| `snell-v6` | 0.76 / 1.42 ms | 2.13 / 3.13 ms | 12.56 / 22.91 ms |
| `vmess` | 0.68 / 11.83 ms | 1.90 / 13.26 ms | 12.55 / 25.97 ms |
| `anytls` | 5.31 / 0.61 ms | 6.81 / 1.88 ms | 12.08 / 26.70 ms |
| `tuic` | 0.51 / 0.70 ms | 1.82 / 2.50 ms | 12.41 / 24.75 ms |
| `http` | 0.79 / 1.06 ms | 1.76 / 2.07 ms | 12.37 / 16.88 ms |
| `socks` | 1.18 / 1.41 ms | 1.81 / 2.16 ms | 12.43 / 25.67 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **589.5 MB/s (514–723)** | 460.1 MB/s (369–587) | +28.1% | **682.2 MB/s (550–738)** | 518.7 MB/s (503–592) | +31.5% | 1.56 (1.04c) / 2.44 (1.62c) | 1.73 (0.92c) / 2.22 (1.18c) | 1.97 / 7.66 ms |
| `ss-chacha20` | **529.1 MB/s (310–589)** | 335.6 MB/s (324–388) | +57.7% | **489.2 MB/s (453–548)** | 447.4 MB/s (432–514) | +9.3% | 2.54 (1.25c) / 2.61 (1.28c) | 2.32 (1.06c) / 2.61 (1.20c) | 1.96 / 2.05 ms |
| `ss-2022` | **533.8 MB/s (425–649)** | 852.6 MB/s (618–934) | -37.4% | **858.7 MB/s (774–926)** | 973.4 MB/s (887–1025) | -11.8% | 0.83 (0.71c) / 1.29 (1.11c) | 0.78 (0.75c) / 1.37 (1.31c) | 2.77 / 2.01 ms |
| `vless-plain` | **816.1 MB/s (663–1089)** | 1134.8 MB/s (912–1198) | -28.1% | **1327.5 MB/s (1199–1343)** | 1381.5 MB/s (1310–1455) | -3.9% | 0.34 (0.44c) / 0.81 (1.04c) | 0.59 (0.81c) / 0.88 (1.21c) | 1.99 / 2.06 ms |
| `vless-tls-vision` | **416.7 MB/s (323–474)** | 534.4 MB/s (404–589) | -22.0% | **630.1 MB/s (575–665)** | 532.2 MB/s (488–599) | +18.4% | 1.59 (0.99c) / 2.00 (1.25c) | 1.71 (0.92c) / 2.10 (1.13c) | 5.22 / 3.30 ms |
| `trojan-tls` | **496.9 MB/s (473–590)** | 629.0 MB/s (379–689) | -21.0% | **823.9 MB/s (619–887)** | 598.4 MB/s (524–628) | +37.7% | 1.71 (1.34c) / 1.71 (1.34c) | 1.61 (0.93c) / 2.10 (1.22c) | 4.51 / 3.36 ms |
| `hysteria2` | **106.2 MB/s (88–119)** | 95.7 MB/s (62–100) | +10.9% | **113.5 MB/s (88–134)** | 54.9 MB/s (50–73) | +106.7% | 8.08 (0.89c) / 11.77 (1.29c) | 18.99 (1.10c) / 16.14 (0.94c) | 2.17 / 1.92 ms |
| `snell-v6` | **653.2 MB/s (569–689)** | 759.4 MB/s (489–840) | -14.0% | **1107.3 MB/s (898–1159)** | 1046.9 MB/s (941–1082) | +5.8% | 1.29 (1.36c) / 1.42 (1.49c) | 1.34 (1.37c) / 1.39 (1.42c) | 2.13 / 2.12 ms |
| `vmess` | **592.2 MB/s (549–782)** | N/A | N/A | **661.9 MB/s (449–755)** | N/A | N/A | 1.81 (1.12c) / 2.47 (1.52c) | N/A | 1.90 / N/A ms |
| `anytls` | **613.4 MB/s (340–624)** | N/A | N/A | **847.6 MB/s (744–873)** | N/A | N/A | 1.47 (1.21c) / 2.17 (1.80c) | N/A | 6.81 / N/A ms |
| `tuic` | **123.0 MB/s (116–128)** | N/A | N/A | **138.2 MB/s (132–144)** | N/A | N/A | 6.54 (0.91c) / 11.47 (1.59c) | N/A | 1.82 / N/A ms |
| `http` | **938.9 MB/s (865–1737)** | N/A | N/A | **2128.1 MB/s (1825–2203)** | N/A | N/A | 0.41 (0.84c) / 0.64 (1.29c) | N/A | 1.76 / N/A ms |
| `socks` | **1165.1 MB/s (921–1569)** | N/A | N/A | **2053.9 MB/s (1685–2145)** | N/A | N/A | 0.56 (1.11c) / 0.61 (1.20c) | N/A | 1.81 / N/A ms |
