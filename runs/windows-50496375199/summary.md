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
| `ss-aes256` | **544.4 MB/s (434–625)** | 302.5 MB/s (243–375) | +79.9% | **621.4 MB/s (581–685)** | 572.3 MB/s (533–582) | +8.6% | 2.15 / 1.98 ms |
| `ss-chacha20` | **511.3 MB/s (403–567)** | 308.6 MB/s (257–332) | +65.7% | **548.6 MB/s (386–572)** | 505.3 MB/s (495–525) | +8.6% | 1.87 / 2.14 ms |
| `ss-2022` | **559.0 MB/s (447–794)** | 520.0 MB/s (472–650) | +7.5% | **1078.3 MB/s (992–1194)** | 1158.6 MB/s (938–1204) | -6.9% | 2.00 / 1.88 ms |
| `vless-plain` | **2037.1 MB/s (862–2222)** | 1180.0 MB/s (565–2142) | +72.6% | **2381.0 MB/s (1983–2687)** | 2277.2 MB/s (1573–2471) | +4.6% | 1.75 / 1.89 ms |
| `vless-tls-vision` | **489.3 MB/s (473–569)** | 361.2 MB/s (327–370) | +35.5% | **706.7 MB/s (689–728)** | 629.4 MB/s (576–641) | +12.3% | 5.41 / 3.17 ms |
| `trojan-tls` | **626.0 MB/s (524–725)** | 383.3 MB/s (297–401) | +63.3% | **751.2 MB/s (722–774)** | 628.1 MB/s (596–646) | +19.6% | 5.33 / 3.03 ms |
| `hysteria2` | **98.2 MB/s (96–105)** | 93.0 MB/s (92–94) | +5.6% | **111.0 MB/s (108–120)** | 89.3 MB/s (88–90) | +24.3% | 1.80 / 2.00 ms |
| `snell-v6` | **682.6 MB/s (490–772)** | 289.4 MB/s (256–312) | +135.9% | **1047.1 MB/s (953–1090)** | 493.5 MB/s (461–505) | +112.2% | 2.13 / 2.44 ms |
| `vmess` | **448.2 MB/s (372–599)** | 295.8 MB/s (273–363) | +51.5% | **601.4 MB/s (579–623)** | 543.9 MB/s (509–558) | +10.6% | 2.07 / 2.13 ms |
| `anytls` | **625.4 MB/s (582–780)** | 503.4 MB/s (403–515) | +24.2% | **711.7 MB/s (589–721)** | 845.7 MB/s (770–872) | -15.8% | 6.73 / 1.74 ms |
| `tuic` | **108.2 MB/s (107–109)** | 94.6 MB/s (92–101) | +14.3% | **110.0 MB/s (110–113)** | 88.7 MB/s (88–89) | +24.1% | 1.80 / 2.07 ms |
| `http` | **1956.9 MB/s (1790–2174)** | 1577.0 MB/s (363–1890) | +24.1% | **2475.5 MB/s (1891–2696)** | 2378.3 MB/s (1795–2486) | +4.1% | 1.76 / 1.90 ms |
| `socks` | **1917.2 MB/s (919–2177)** | 1574.0 MB/s (1009–2035) | +21.8% | **2263.7 MB/s (2067–2744)** | 2234.2 MB/s (2017–2515) | +1.3% | 1.74 / 2.01 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.82 / 0.81 ms | 2.15 / 1.98 ms |
| `ss-chacha20` | 0.73 / 0.86 ms | 1.87 / 2.14 ms |
| `ss-2022` | 0.79 / 0.87 ms | 2.00 / 1.88 ms |
| `vless-plain` | 0.68 / 0.80 ms | 1.75 / 1.89 ms |
| `vless-tls-vision` | 4.32 / 2.00 ms | 5.41 / 3.17 ms |
| `trojan-tls` | 4.31 / 1.95 ms | 5.33 / 3.03 ms |
| `hysteria2` | 0.45 / 0.53 ms | 1.80 / 2.00 ms |
| `snell-v6` | 0.78 / 0.88 ms | 2.13 / 2.44 ms |
| `vmess` | 0.78 / 0.82 ms | 2.07 / 2.13 ms |
| `anytls` | 5.40 / 0.54 ms | 6.73 / 1.74 ms |
| `tuic` | 0.49 / 0.57 ms | 1.80 / 2.07 ms |
| `http` | 0.84 / 1.00 ms | 1.76 / 1.90 ms |
| `socks` | 1.18 / 1.36 ms | 1.74 / 2.01 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **544.4 MB/s (434–625)** | 560.8 MB/s (492–738) | -2.9% | **621.4 MB/s (581–685)** | 680.8 MB/s (586–691) | -8.7% | 2.15 / 1.97 ms |
| `ss-chacha20` | **511.3 MB/s (403–567)** | 474.1 MB/s (339–536) | +7.8% | **548.6 MB/s (386–572)** | 580.6 MB/s (573–616) | -5.5% | 1.87 / 1.83 ms |
| `ss-2022` | **559.0 MB/s (447–794)** | 690.5 MB/s (462–777) | -19.1% | **1078.3 MB/s (992–1194)** | 1295.0 MB/s (1077–1301) | -16.7% | 2.00 / 1.93 ms |
| `vless-plain` | **2037.1 MB/s (862–2222)** | 822.2 MB/s (574–1271) | +147.8% | **2381.0 MB/s (1983–2687)** | 1971.5 MB/s (1735–2305) | +20.8% | 1.75 / 1.76 ms |
| `vless-tls-vision` | **489.3 MB/s (473–569)** | 423.8 MB/s (290–722) | +15.4% | **706.7 MB/s (689–728)** | 708.0 MB/s (664–728) | -0.2% | 5.41 / 2.73 ms |
| `trojan-tls` | **626.0 MB/s (524–725)** | 626.2 MB/s (519–711) | -0.0% | **751.2 MB/s (722–774)** | 697.4 MB/s (667–732) | +7.7% | 5.33 / 2.69 ms |
| `hysteria2` | **98.2 MB/s (96–105)** | 72.5 MB/s (63–74) | +35.6% | **111.0 MB/s (108–120)** | 52.9 MB/s (52–56) | +109.8% | 1.80 / 1.89 ms |
| `snell-v6` | **682.6 MB/s (490–772)** | 519.3 MB/s (414–642) | +31.4% | **1047.1 MB/s (953–1090)** | 936.1 MB/s (864–960) | +11.9% | 2.13 / 2.11 ms |
| `vmess` | **448.2 MB/s (372–599)** | - | - | **601.4 MB/s (579–623)** | - | - | 2.07 / - ms |
| `anytls` | **625.4 MB/s (582–780)** | - | - | **711.7 MB/s (589–721)** | - | - | 6.73 / - ms |
| `tuic` | **108.2 MB/s (107–109)** | - | - | **110.0 MB/s (110–113)** | - | - | 1.80 / - ms |
| `http` | **1956.9 MB/s (1790–2174)** | - | - | **2475.5 MB/s (1891–2696)** | - | - | 1.76 / - ms |
| `socks` | **1917.2 MB/s (919–2177)** | - | - | **2263.7 MB/s (2067–2744)** | - | - | 1.74 / - ms |
