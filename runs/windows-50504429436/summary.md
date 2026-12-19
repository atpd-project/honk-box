## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.93 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **496.1 MB/s (455–636)** | 344.6 MB/s (270–351) | +44.0% | **672.6 MB/s (597–690)** | 549.5 MB/s (525–573) | +22.4% | 1.78 / 1.96 ms |
| `ss-chacha20` | **479.4 MB/s (408–513)** | 287.8 MB/s (232–310) | +66.6% | **583.3 MB/s (536–593)** | 517.3 MB/s (478–530) | +12.8% | 1.99 / 2.03 ms |
| `ss-2022` | **553.4 MB/s (493–711)** | 478.2 MB/s (409–781) | +15.7% | **1153.8 MB/s (1031–1205)** | 1036.5 MB/s (924–1144) | +11.3% | 1.95 / 1.95 ms |
| `vless-plain` | **1482.8 MB/s (855–1781)** | 1598.9 MB/s (705–1827) | -7.3% | **2363.6 MB/s (2146–2643)** | 1979.1 MB/s (1667–2178) | +19.4% | 1.72 / 1.86 ms |
| `vless-tls-vision` | **470.9 MB/s (291–563)** | 352.2 MB/s (318–371) | +33.7% | **679.6 MB/s (658–739)** | 600.7 MB/s (554–646) | +13.1% | 5.04 / 3.18 ms |
| `trojan-tls` | **615.1 MB/s (461–677)** | 383.1 MB/s (324–397) | +60.6% | **773.1 MB/s (748–774)** | 613.7 MB/s (604–666) | +26.0% | 5.00 / 3.04 ms |
| `hysteria2` | **100.8 MB/s (97–104)** | 91.5 MB/s (87–96) | +10.1% | **110.2 MB/s (107–118)** | 86.9 MB/s (87–88) | +26.8% | 1.89 / 1.92 ms |
| `snell-v6` | **699.5 MB/s (549–790)** | 273.0 MB/s (227–310) | +156.2% | **1065.0 MB/s (1031–1096)** | 503.9 MB/s (483–509) | +111.4% | 2.11 / 2.42 ms |
| `vmess` | **508.9 MB/s (419–623)** | 301.1 MB/s (270–387) | +69.0% | **605.0 MB/s (573–616)** | 535.3 MB/s (509–554) | +13.0% | 1.80 / 2.04 ms |
| `anytls` | **633.6 MB/s (501–685)** | 491.0 MB/s (428–507) | +29.0% | **658.4 MB/s (630–735)** | 867.7 MB/s (837–915) | -24.1% | 1.57 / 1.80 ms |
| `tuic` | **105.9 MB/s (104–111)** | 90.6 MB/s (84–96) | +16.9% | **109.5 MB/s (108–110)** | 86.1 MB/s (86–87) | +27.2% | 1.73 / 1.94 ms |
| `http` | **1420.1 MB/s (1006–2122)** | 1510.0 MB/s (605–1684) | -6.0% | **2661.4 MB/s (2474–2801)** | 2070.2 MB/s (1543–2411) | +28.6% | 1.74 / 1.85 ms |
| `socks` | **1143.2 MB/s (769–2076)** | 935.3 MB/s (614–1750) | +22.2% | **2596.2 MB/s (2384–2761)** | 2046.0 MB/s (1786–2325) | +26.9% | 1.72 / 1.92 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.68 / 0.77 ms | 1.78 / 1.96 ms |
| `ss-chacha20` | 0.78 / 0.79 ms | 1.99 / 2.03 ms |
| `ss-2022` | 0.74 / 0.95 ms | 1.95 / 1.95 ms |
| `vless-plain` | 0.66 / 0.79 ms | 1.72 / 1.86 ms |
| `vless-tls-vision` | 4.01 / 2.02 ms | 5.04 / 3.18 ms |
| `trojan-tls` | 4.03 / 1.96 ms | 5.00 / 3.04 ms |
| `hysteria2` | 0.48 / 0.49 ms | 1.89 / 1.92 ms |
| `snell-v6` | 0.76 / 0.87 ms | 2.11 / 2.42 ms |
| `vmess` | 0.68 / 0.78 ms | 1.80 / 2.04 ms |
| `anytls` | 0.43 / 0.56 ms | 1.57 / 1.80 ms |
| `tuic` | 0.47 / 0.53 ms | 1.73 / 1.94 ms |
| `http` | 0.83 / 0.92 ms | 1.74 / 1.85 ms |
| `socks` | 1.12 / 1.33 ms | 1.72 / 1.92 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **496.1 MB/s (455–636)** | 548.8 MB/s (386–776) | -9.6% | **672.6 MB/s (597–690)** | 650.8 MB/s (614–687) | +3.4% | 1.78 / 2.04 ms |
| `ss-chacha20` | **479.4 MB/s (408–513)** | 432.8 MB/s (343–539) | +10.8% | **583.3 MB/s (536–593)** | 601.3 MB/s (555–620) | -3.0% | 1.99 / 1.83 ms |
| `ss-2022` | **553.4 MB/s (493–711)** | 882.8 MB/s (512–1028) | -37.3% | **1153.8 MB/s (1031–1205)** | 1277.7 MB/s (1017–1291) | -9.7% | 1.95 / 1.81 ms |
| `vless-plain` | **1482.8 MB/s (855–1781)** | 763.2 MB/s (425–1280) | +94.3% | **2363.6 MB/s (2146–2643)** | 2147.8 MB/s (1534–2499) | +10.0% | 1.72 / 1.69 ms |
| `vless-tls-vision` | **470.9 MB/s (291–563)** | 534.3 MB/s (403–686) | -11.9% | **679.6 MB/s (658–739)** | 718.8 MB/s (661–727) | -5.5% | 5.04 / 2.80 ms |
| `trojan-tls` | **615.1 MB/s (461–677)** | 662.0 MB/s (438–719) | -7.1% | **773.1 MB/s (748–774)** | 742.9 MB/s (630–747) | +4.1% | 5.00 / 2.71 ms |
| `hysteria2` | **100.8 MB/s (97–104)** | 68.1 MB/s (65–72) | +48.1% | **110.2 MB/s (107–118)** | 51.8 MB/s (49–54) | +112.8% | 1.89 / 1.82 ms |
| `snell-v6` | **699.5 MB/s (549–790)** | 540.2 MB/s (416–684) | +29.5% | **1065.0 MB/s (1031–1096)** | 955.7 MB/s (787–966) | +11.4% | 2.11 / 2.16 ms |
| `vmess` | **508.9 MB/s (419–623)** | - | - | **605.0 MB/s (573–616)** | - | - | 1.80 / - ms |
| `anytls` | **633.6 MB/s (501–685)** | - | - | **658.4 MB/s (630–735)** | - | - | 1.57 / - ms |
| `tuic` | **105.9 MB/s (104–111)** | - | - | **109.5 MB/s (108–110)** | - | - | 1.73 / - ms |
| `http` | **1420.1 MB/s (1006–2122)** | - | - | **2661.4 MB/s (2474–2801)** | - | - | 1.74 / - ms |
| `socks` | **1143.2 MB/s (769–2076)** | - | - | **2596.2 MB/s (2384–2761)** | - | - | 1.72 / - ms |
