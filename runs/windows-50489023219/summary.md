## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.93 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `AMD EPYC 9V74 80-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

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
| `ss-aes256` | **806.4 MB/s (676–869)** | 349.5 MB/s (286–553) | +130.7% | **938.6 MB/s (880–957)** | 811.8 MB/s (736–827) | +15.6% | 1.25 / 1.64 ms |
| `ss-chacha20` | **593.6 MB/s (502–612)** | 359.9 MB/s (321–450) | +64.9% | **850.1 MB/s (743–859)** | 738.3 MB/s (716–750) | +15.1% | 1.28 / 15.65 ms |
| `ss-2022` | **915.5 MB/s (664–993)** | 500.9 MB/s (426–1005) | +82.8% | **1718.6 MB/s (1555–1774)** | 1481.2 MB/s (1214–1635) | +16.0% | 1.28 / 1.69 ms |
| `vless-plain` | **1795.4 MB/s (1225–2086)** | 1212.6 MB/s (839–3100) | +48.1% | **3080.5 MB/s (2917–3508)** | 3229.9 MB/s (3161–3258) | -4.6% | 1.35 / 1.33 ms |
| `vless-tls-vision` | **552.8 MB/s (488–695)** | 528.1 MB/s (470–585) | +4.7% | **931.8 MB/s (878–976)** | 894.8 MB/s (856–930) | +4.1% | 4.37 / 2.66 ms |
| `trojan-tls` | **668.8 MB/s (649–851)** | 375.1 MB/s (307–578) | +78.3% | **1080.7 MB/s (1020–1110)** | 905.8 MB/s (853–949) | +19.3% | 3.63 / 2.31 ms |
| `hysteria2` | **110.2 MB/s (100–119)** | 72.5 MB/s (67–78) | +52.0% | **151.8 MB/s (149–154)** | 134.1 MB/s (132–134) | +13.2% | 1.27 / 1.52 ms |
| `snell-v6` | **693.0 MB/s (498–807)** | 296.0 MB/s (258–334) | +134.1% | **1555.3 MB/s (1241–1600)** | 713.1 MB/s (640–740) | +118.1% | 1.48 / 1.72 ms |
| `vmess` | **743.2 MB/s (609–824)** | 409.3 MB/s (329–450) | +81.6% | **874.9 MB/s (816–887)** | 791.2 MB/s (705–805) | +10.6% | 1.34 / 1.46 ms |
| `anytls` | **515.4 MB/s (452–813)** | 547.7 MB/s (414–701) | -5.9% | **999.9 MB/s (936–1040)** | 1010.3 MB/s (967–1187) | -1.0% | 1.13 / 1.22 ms |
| `tuic` | **115.8 MB/s (108–118)** | 77.6 MB/s (73–90) | +49.1% | **155.5 MB/s (152–156)** | 133.9 MB/s (131–135) | +16.1% | 1.17 / 12.66 ms |
| `http` | **2227.3 MB/s (1123–2942)** | 907.6 MB/s (344–1279) | +145.4% | **3445.7 MB/s (3380–3483)** | 2566.6 MB/s (1777–3304) | +34.2% | 1.19 / 1.49 ms |
| `socks` | **1513.6 MB/s (1190–1805)** | 568.4 MB/s (414–2689) | +166.3% | **3433.8 MB/s (2930–3798)** | 2457.0 MB/s (1994–3159) | +39.8% | 1.24 / 1.45 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.48 / 0.70 ms | 1.25 / 1.64 ms |
| `ss-chacha20` | 0.48 / 14.60 ms | 1.28 / 15.65 ms |
| `ss-2022` | 0.50 / 0.78 ms | 1.28 / 1.69 ms |
| `vless-plain` | 0.51 / 0.55 ms | 1.35 / 1.33 ms |
| `vless-tls-vision` | 3.51 / 1.70 ms | 4.37 / 2.66 ms |
| `trojan-tls` | 2.91 / 1.49 ms | 3.63 / 2.31 ms |
| `hysteria2` | 0.32 / 0.42 ms | 1.27 / 1.52 ms |
| `snell-v6` | 0.51 / 0.59 ms | 1.48 / 1.72 ms |
| `vmess` | 0.51 / 0.57 ms | 1.34 / 1.46 ms |
| `anytls` | 0.30 / 0.38 ms | 1.13 / 1.22 ms |
| `tuic` | 0.32 / 11.52 ms | 1.17 / 12.66 ms |
| `http` | 0.57 / 0.81 ms | 1.19 / 1.49 ms |
| `socks` | 0.83 / 1.00 ms | 1.24 / 1.45 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **806.4 MB/s (676–869)** | 688.2 MB/s (416–851) | +17.2% | **938.6 MB/s (880–957)** | 894.3 MB/s (884–950) | +5.0% | 1.25 / 1.28 ms |
| `ss-chacha20` | **593.6 MB/s (502–612)** | 587.7 MB/s (467–781) | +1.0% | **850.1 MB/s (743–859)** | 766.3 MB/s (730–835) | +10.9% | 1.28 / 1.31 ms |
| `ss-2022` | **915.5 MB/s (664–993)** | 691.2 MB/s (531–860) | +32.5% | **1718.6 MB/s (1555–1774)** | 1429.6 MB/s (1249–1531) | +20.2% | 1.28 / 1.67 ms |
| `vless-plain` | **1795.4 MB/s (1225–2086)** | 814.8 MB/s (784–1049) | +120.4% | **3080.5 MB/s (2917–3508)** | 2404.6 MB/s (2310–2454) | +28.1% | 1.35 / 1.40 ms |
| `vless-tls-vision` | **552.8 MB/s (488–695)** | 585.6 MB/s (417–761) | -5.6% | **931.8 MB/s (878–976)** | 716.5 MB/s (668–738) | +30.0% | 4.37 / 2.47 ms |
| `trojan-tls` | **668.8 MB/s (649–851)** | 639.4 MB/s (454–725) | +4.6% | **1080.7 MB/s (1020–1110)** | 736.7 MB/s (602–779) | +46.7% | 3.63 / 2.25 ms |
| `hysteria2` | **110.2 MB/s (100–119)** | 100.8 MB/s (89–113) | +9.4% | **151.8 MB/s (149–154)** | 63.1 MB/s (55–69) | +140.6% | 1.27 / 2.28 ms |
| `snell-v6` | **693.0 MB/s (498–807)** | 581.0 MB/s (500–829) | +19.3% | **1555.3 MB/s (1241–1600)** | 1029.9 MB/s (804–1073) | +51.0% | 1.48 / 1.74 ms |
| `vmess` | **743.2 MB/s (609–824)** | - | - | **874.9 MB/s (816–887)** | - | - | 1.34 / - ms |
| `anytls` | **515.4 MB/s (452–813)** | - | - | **999.9 MB/s (936–1040)** | - | - | 1.13 / - ms |
| `tuic` | **115.8 MB/s (108–118)** | - | - | **155.5 MB/s (152–156)** | - | - | 1.17 / - ms |
| `http` | **2227.3 MB/s (1123–2942)** | - | - | **3445.7 MB/s (3380–3483)** | - | - | 1.19 / - ms |
| `socks` | **1513.6 MB/s (1190–1805)** | - | - | **3433.8 MB/s (2930–3798)** | - | - | 1.24 / - ms |
