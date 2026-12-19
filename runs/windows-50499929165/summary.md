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
| `ss-aes256` | **594.6 MB/s (518–634)** | 335.8 MB/s (254–354) | +77.1% | **640.9 MB/s (618–685)** | 557.8 MB/s (531–574) | +14.9% | 1.76 / 1.98 ms |
| `ss-chacha20` | **572.0 MB/s (527–631)** | 312.3 MB/s (258–371) | +83.1% | **624.5 MB/s (577–628)** | 514.4 MB/s (504–528) | +21.4% | 1.75 / 1.96 ms |
| `ss-2022` | **864.7 MB/s (699–999)** | 595.0 MB/s (468–777) | +45.3% | **1305.9 MB/s (1134–1320)** | 1068.1 MB/s (1024–1183) | +22.3% | 1.76 / 1.88 ms |
| `vless-plain` | **1140.1 MB/s (890–2116)** | 1023.8 MB/s (750–2354) | +11.4% | **2215.9 MB/s (1921–2388)** | 2446.5 MB/s (1927–2602) | -9.4% | 1.94 / 1.88 ms |
| `vless-tls-vision` | **530.5 MB/s (439–548)** | 375.2 MB/s (303–387) | +41.4% | **635.9 MB/s (604–658)** | 598.0 MB/s (584–669) | +6.3% | 5.94 / 3.06 ms |
| `trojan-tls` | **525.0 MB/s (441–629)** | 385.5 MB/s (372–450) | +36.2% | **771.6 MB/s (716–809)** | 621.2 MB/s (604–648) | +24.2% | 4.90 / 3.07 ms |
| `hysteria2` | **105.7 MB/s (86–107)** | 88.4 MB/s (88–100) | +19.5% | **107.9 MB/s (107–110)** | 87.9 MB/s (87–89) | +22.8% | 1.78 / 1.90 ms |
| `snell-v6` | **626.8 MB/s (558–715)** | 241.7 MB/s (237–309) | +159.3% | **1072.4 MB/s (1006–1105)** | 479.1 MB/s (458–500) | +123.8% | 2.04 / 2.38 ms |
| `vmess` | **570.4 MB/s (435–589)** | 289.2 MB/s (194–371) | +97.2% | **610.5 MB/s (583–623)** | 541.6 MB/s (523–557) | +12.7% | 1.83 / 2.05 ms |
| `anytls` | **488.8 MB/s (433–715)** | 508.1 MB/s (503–521) | -3.8% | **709.5 MB/s (663–735)** | 881.7 MB/s (800–898) | -19.5% | 1.62 / 1.66 ms |
| `tuic` | **107.0 MB/s (103–109)** | 90.6 MB/s (90–93) | +18.1% | **110.3 MB/s (108–116)** | 88.1 MB/s (87–88) | +25.2% | 1.69 / 1.87 ms |
| `http` | **2177.2 MB/s (968–2381)** | 1899.1 MB/s (1160–2127) | +14.6% | **2564.1 MB/s (2121–2842)** | 2391.4 MB/s (2047–2579) | +7.2% | 1.73 / 1.85 ms |
| `socks` | **1692.5 MB/s (1281–2178)** | 1369.8 MB/s (730–2126) | +23.6% | **2665.1 MB/s (1845–2834)** | 2278.9 MB/s (2032–2554) | +16.9% | 1.78 / 1.89 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.68 / 0.80 ms | 1.76 / 1.98 ms |
| `ss-chacha20` | 0.69 / 0.76 ms | 1.75 / 1.96 ms |
| `ss-2022` | 0.70 / 0.84 ms | 1.76 / 1.88 ms |
| `vless-plain` | 0.77 / 0.76 ms | 1.94 / 1.88 ms |
| `vless-tls-vision` | 4.87 / 1.92 ms | 5.94 / 3.06 ms |
| `trojan-tls` | 3.97 / 1.95 ms | 4.90 / 3.07 ms |
| `hysteria2` | 0.45 / 0.51 ms | 1.78 / 1.90 ms |
| `snell-v6` | 0.76 / 0.86 ms | 2.04 / 2.38 ms |
| `vmess` | 0.70 / 0.82 ms | 1.83 / 2.05 ms |
| `anytls` | 0.45 / 0.50 ms | 1.62 / 1.66 ms |
| `tuic` | 0.46 / 0.50 ms | 1.69 / 1.87 ms |
| `http` | 0.85 / 0.92 ms | 1.73 / 1.85 ms |
| `socks` | 1.14 / 1.30 ms | 1.78 / 1.89 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **594.6 MB/s (518–634)** | 593.5 MB/s (426–720) | +0.2% | **640.9 MB/s (618–685)** | 679.2 MB/s (627–700) | -5.6% | 1.76 / 1.77 ms |
| `ss-chacha20` | **572.0 MB/s (527–631)** | 570.4 MB/s (494–608) | +0.3% | **624.5 MB/s (577–628)** | 618.0 MB/s (584–626) | +1.1% | 1.75 / 1.75 ms |
| `ss-2022` | **864.7 MB/s (699–999)** | 676.3 MB/s (564–1028) | +27.9% | **1305.9 MB/s (1134–1320)** | 1219.3 MB/s (1159–1334) | +7.1% | 1.76 / 1.78 ms |
| `vless-plain` | **1140.1 MB/s (890–2116)** | 650.7 MB/s (592–1587) | +75.2% | **2215.9 MB/s (1921–2388)** | 2253.5 MB/s (2029–2512) | -1.7% | 1.94 / 1.68 ms |
| `vless-tls-vision` | **530.5 MB/s (439–548)** | 423.8 MB/s (372–504) | +25.2% | **635.9 MB/s (604–658)** | 703.7 MB/s (671–723) | -9.6% | 5.94 / 2.61 ms |
| `trojan-tls` | **525.0 MB/s (441–629)** | 673.7 MB/s (615–718) | -22.1% | **771.6 MB/s (716–809)** | 715.1 MB/s (682–741) | +7.9% | 4.90 / 2.62 ms |
| `hysteria2` | **105.7 MB/s (86–107)** | 69.2 MB/s (67–71) | +52.7% | **107.9 MB/s (107–110)** | 52.7 MB/s (48–54) | +104.7% | 1.78 / 1.76 ms |
| `snell-v6` | **626.8 MB/s (558–715)** | 624.1 MB/s (491–674) | +0.4% | **1072.4 MB/s (1006–1105)** | 953.6 MB/s (870–981) | +12.4% | 2.04 / 2.10 ms |
| `vmess` | **570.4 MB/s (435–589)** | - | - | **610.5 MB/s (583–623)** | - | - | 1.83 / - ms |
| `anytls` | **488.8 MB/s (433–715)** | - | - | **709.5 MB/s (663–735)** | - | - | 1.62 / - ms |
| `tuic` | **107.0 MB/s (103–109)** | - | - | **110.3 MB/s (108–116)** | - | - | 1.69 / - ms |
| `http` | **2177.2 MB/s (968–2381)** | - | - | **2564.1 MB/s (2121–2842)** | - | - | 1.73 / - ms |
| `socks` | **1692.5 MB/s (1281–2178)** | - | - | **2665.1 MB/s (1845–2834)** | - | - | 1.78 / - ms |
