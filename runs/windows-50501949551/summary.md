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
| `ss-aes256` | **630.0 MB/s (531–657)** | 288.7 MB/s (254–342) | +118.2% | **613.5 MB/s (596–678)** | 560.3 MB/s (530–569) | +9.5% | 1.76 / 1.98 ms |
| `ss-chacha20` | **502.4 MB/s (411–580)** | 257.4 MB/s (243–335) | +95.2% | **612.6 MB/s (519–620)** | 513.5 MB/s (503–525) | +19.3% | 1.78 / 2.07 ms |
| `ss-2022` | **551.1 MB/s (440–604)** | 536.0 MB/s (385–632) | +2.8% | **1077.7 MB/s (942–1150)** | 1017.9 MB/s (768–1214) | +5.9% | 2.11 / 1.84 ms |
| `vless-plain` | **842.6 MB/s (787–980)** | 867.9 MB/s (502–1075) | -2.9% | **2073.9 MB/s (1735–2604)** | 2327.4 MB/s (1146–2510) | -10.9% | 1.89 / 1.89 ms |
| `vless-tls-vision` | **513.2 MB/s (497–586)** | 322.4 MB/s (297–383) | +59.2% | **685.9 MB/s (653–708)** | 622.3 MB/s (580–640) | +10.2% | 5.66 / 3.20 ms |
| `trojan-tls` | **510.5 MB/s (458–630)** | 329.9 MB/s (309–386) | +54.7% | **695.4 MB/s (580–775)** | 637.5 MB/s (594–663) | +9.1% | 5.01 / 3.15 ms |
| `hysteria2` | **98.6 MB/s (97–100)** | 92.4 MB/s (91–97) | +6.6% | **108.2 MB/s (105–121)** | 86.2 MB/s (86–87) | +25.6% | 1.81 / 1.98 ms |
| `snell-v6` | **675.5 MB/s (582–786)** | 264.3 MB/s (243–318) | +155.5% | **1079.5 MB/s (977–1102)** | 477.5 MB/s (472–494) | +126.1% | 2.04 / 2.49 ms |
| `vmess` | **477.1 MB/s (314–623)** | 291.1 MB/s (220–341) | +63.9% | **593.1 MB/s (571–605)** | 523.6 MB/s (509–556) | +13.3% | 1.83 / 2.08 ms |
| `anytls` | **568.2 MB/s (370–689)** | 490.6 MB/s (366–504) | +15.8% | **692.0 MB/s (686–721)** | 877.9 MB/s (792–892) | -21.2% | 1.57 / 1.66 ms |
| `tuic` | **105.3 MB/s (105–113)** | 92.9 MB/s (84–93) | +13.3% | **108.4 MB/s (108–111)** | 86.3 MB/s (86–87) | +25.6% | 1.83 / 1.96 ms |
| `http` | **1807.0 MB/s (929–2113)** | 1078.1 MB/s (478–1829) | +67.6% | **2501.1 MB/s (2161–2638)** | 2187.8 MB/s (1901–2431) | +14.3% | 1.77 / 1.86 ms |
| `socks` | **1352.0 MB/s (945–2241)** | 687.2 MB/s (461–1804) | +96.7% | **2571.1 MB/s (2239–2626)** | 2324.2 MB/s (1680–2398) | +10.6% | 1.77 / 1.87 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.71 / 0.79 ms | 1.76 / 1.98 ms |
| `ss-chacha20` | 0.69 / 0.84 ms | 1.78 / 2.07 ms |
| `ss-2022` | 0.81 / 0.83 ms | 2.11 / 1.84 ms |
| `vless-plain` | 0.75 / 0.80 ms | 1.89 / 1.89 ms |
| `vless-tls-vision` | 4.39 / 2.00 ms | 5.66 / 3.20 ms |
| `trojan-tls` | 4.01 / 2.00 ms | 5.01 / 3.15 ms |
| `hysteria2` | 0.45 / 0.52 ms | 1.81 / 1.98 ms |
| `snell-v6` | 0.73 / 0.87 ms | 2.04 / 2.49 ms |
| `vmess` | 0.68 / 0.78 ms | 1.83 / 2.08 ms |
| `anytls` | 0.42 / 0.52 ms | 1.57 / 1.66 ms |
| `tuic` | 0.50 / 0.54 ms | 1.83 / 1.96 ms |
| `http` | 0.83 / 0.93 ms | 1.77 / 1.86 ms |
| `socks` | 1.18 / 1.27 ms | 1.77 / 1.87 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **630.0 MB/s (531–657)** | 659.8 MB/s (442–755) | -4.5% | **613.5 MB/s (596–678)** | 628.5 MB/s (607–679) | -2.4% | 1.76 / 2.04 ms |
| `ss-chacha20` | **502.4 MB/s (411–580)** | 469.6 MB/s (324–507) | +7.0% | **612.6 MB/s (519–620)** | 571.8 MB/s (545–586) | +7.1% | 1.78 / 1.76 ms |
| `ss-2022` | **551.1 MB/s (440–604)** | 522.4 MB/s (499–1042) | +5.5% | **1077.7 MB/s (942–1150)** | 1259.2 MB/s (1125–1317) | -14.4% | 2.11 / 1.96 ms |
| `vless-plain` | **842.6 MB/s (787–980)** | 552.3 MB/s (429–855) | +52.6% | **2073.9 MB/s (1735–2604)** | 2211.9 MB/s (1479–2436) | -6.2% | 1.89 / 1.68 ms |
| `vless-tls-vision` | **513.2 MB/s (497–586)** | 430.0 MB/s (252–751) | +19.4% | **685.9 MB/s (653–708)** | 702.7 MB/s (602–720) | -2.4% | 5.66 / 2.75 ms |
| `trojan-tls` | **510.5 MB/s (458–630)** | 668.1 MB/s (602–736) | -23.6% | **695.4 MB/s (580–775)** | 709.7 MB/s (665–728) | -2.0% | 5.01 / 2.66 ms |
| `hysteria2` | **98.6 MB/s (97–100)** | 66.4 MB/s (63–71) | +48.4% | **108.2 MB/s (105–121)** | 51.6 MB/s (51–52) | +109.9% | 1.81 / 1.84 ms |
| `snell-v6` | **675.5 MB/s (582–786)** | 639.9 MB/s (411–692) | +5.6% | **1079.5 MB/s (977–1102)** | 926.5 MB/s (864–952) | +16.5% | 2.04 / 2.03 ms |
| `vmess` | **477.1 MB/s (314–623)** | - | - | **593.1 MB/s (571–605)** | - | - | 1.83 / - ms |
| `anytls` | **568.2 MB/s (370–689)** | - | - | **692.0 MB/s (686–721)** | - | - | 1.57 / - ms |
| `tuic` | **105.3 MB/s (105–113)** | - | - | **108.4 MB/s (108–111)** | - | - | 1.83 / - ms |
| `http` | **1807.0 MB/s (929–2113)** | - | - | **2501.1 MB/s (2161–2638)** | - | - | 1.77 / - ms |
| `socks` | **1352.0 MB/s (945–2241)** | - | - | **2571.1 MB/s (2239–2626)** | - | - | 1.77 / - ms |
