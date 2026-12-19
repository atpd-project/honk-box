## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.94 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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
| `ss-aes256` | **569.7 MB/s (407–625)** | 332.9 MB/s (278–352) | +71.1% | **663.6 MB/s (632–670)** | 557.5 MB/s (523–559) | +19.0% | 1.82 / 2.09 ms |
| `ss-chacha20` | **539.5 MB/s (479–632)** | 321.9 MB/s (265–353) | +67.6% | **600.6 MB/s (563–619)** | 520.1 MB/s (506–531) | +15.5% | 1.73 / 2.05 ms |
| `ss-2022` | **855.8 MB/s (628–1102)** | 439.9 MB/s (321–491) | +94.5% | **1274.8 MB/s (1169–1316)** | 1056.0 MB/s (942–1229) | +20.7% | 1.76 / 1.94 ms |
| `vless-plain` | **2102.2 MB/s (1324–2312)** | 1111.6 MB/s (517–1849) | +89.1% | **2496.0 MB/s (2213–2628)** | 2469.6 MB/s (2329–2584) | +1.1% | 1.67 / 1.88 ms |
| `vless-tls-vision` | **653.7 MB/s (429–680)** | 354.5 MB/s (265–385) | +84.4% | **685.8 MB/s (641–706)** | 617.7 MB/s (545–641) | +11.0% | 4.95 / 3.14 ms |
| `trojan-tls` | **621.0 MB/s (420–689)** | 323.2 MB/s (281–380) | +92.1% | **755.6 MB/s (728–779)** | 643.7 MB/s (613–652) | +17.4% | 4.92 / 3.09 ms |
| `hysteria2` | **103.1 MB/s (95–105)** | 91.1 MB/s (88–94) | +13.1% | **111.5 MB/s (110–122)** | 89.4 MB/s (89–90) | +24.7% | 1.80 / 1.99 ms |
| `snell-v6` | **781.2 MB/s (525–805)** | 281.2 MB/s (248–326) | +177.8% | **1065.4 MB/s (991–1103)** | 484.0 MB/s (470–493) | +120.1% | 2.05 / 2.44 ms |
| `vmess` | **555.2 MB/s (518–626)** | 285.4 MB/s (242–314) | +94.6% | **597.5 MB/s (570–617)** | 511.9 MB/s (508–552) | +16.7% | 1.77 / 2.06 ms |
| `anytls` | **644.2 MB/s (453–692)** | 502.2 MB/s (377–510) | +28.3% | **731.5 MB/s (679–745)** | 862.0 MB/s (836–950) | -15.1% | 1.67 / 1.71 ms |
| `tuic` | **109.7 MB/s (101–112)** | 90.9 MB/s (89–97) | +20.8% | **112.6 MB/s (112–114)** | 89.6 MB/s (88–91) | +25.7% | 1.84 / 1.94 ms |
| `http` | **1327.9 MB/s (959–1735)** | 930.4 MB/s (696–1874) | +42.7% | **2529.4 MB/s (2287–2723)** | 2208.5 MB/s (1891–2345) | +14.5% | 1.92 / 2.06 ms |
| `socks` | **1276.6 MB/s (657–1909)** | 1145.5 MB/s (701–1597) | +11.4% | **2622.1 MB/s (2562–2809)** | 2159.5 MB/s (1662–2348) | +21.4% | 1.73 / 2.20 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.69 / 0.86 ms | 1.82 / 2.09 ms |
| `ss-chacha20` | 0.67 / 0.79 ms | 1.73 / 2.05 ms |
| `ss-2022` | 0.70 / 0.89 ms | 1.76 / 1.94 ms |
| `vless-plain` | 0.66 / 0.80 ms | 1.67 / 1.88 ms |
| `vless-tls-vision` | 3.96 / 2.01 ms | 4.95 / 3.14 ms |
| `trojan-tls` | 3.94 / 2.00 ms | 4.92 / 3.09 ms |
| `hysteria2` | 0.45 / 0.55 ms | 1.80 / 1.99 ms |
| `snell-v6` | 0.72 / 0.86 ms | 2.05 / 2.44 ms |
| `vmess` | 0.67 / 0.79 ms | 1.77 / 2.06 ms |
| `anytls` | 0.44 / 0.53 ms | 1.67 / 1.71 ms |
| `tuic` | 0.51 / 0.53 ms | 1.84 / 1.94 ms |
| `http` | 0.91 / 1.03 ms | 1.92 / 2.06 ms |
| `socks` | 1.12 / 1.45 ms | 1.73 / 2.20 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **569.7 MB/s (407–625)** | 524.8 MB/s (370–709) | +8.6% | **663.6 MB/s (632–670)** | 675.7 MB/s (641–679) | -1.8% | 1.82 / 1.77 ms |
| `ss-chacha20` | **539.5 MB/s (479–632)** | 574.4 MB/s (460–608) | -6.1% | **600.6 MB/s (563–619)** | 611.0 MB/s (566–629) | -1.7% | 1.73 / 1.77 ms |
| `ss-2022` | **855.8 MB/s (628–1102)** | 543.3 MB/s (430–673) | +57.5% | **1274.8 MB/s (1169–1316)** | 1293.1 MB/s (1152–1336) | -1.4% | 1.76 / 1.77 ms |
| `vless-plain` | **2102.2 MB/s (1324–2312)** | 563.5 MB/s (451–712) | +273.1% | **2496.0 MB/s (2213–2628)** | 2211.9 MB/s (1842–2510) | +12.8% | 1.67 / 1.72 ms |
| `vless-tls-vision` | **653.7 MB/s (429–680)** | 503.1 MB/s (323–682) | +30.0% | **685.8 MB/s (641–706)** | 719.5 MB/s (669–733) | -4.7% | 4.95 / 3.04 ms |
| `trojan-tls` | **621.0 MB/s (420–689)** | 613.9 MB/s (262–724) | +1.1% | **755.6 MB/s (728–779)** | 710.2 MB/s (698–743) | +6.4% | 4.92 / 2.66 ms |
| `hysteria2` | **103.1 MB/s (95–105)** | 70.0 MB/s (68–80) | +47.3% | **111.5 MB/s (110–122)** | 52.2 MB/s (49–54) | +113.8% | 1.80 / 1.74 ms |
| `snell-v6` | **781.2 MB/s (525–805)** | 656.5 MB/s (420–704) | +19.0% | **1065.4 MB/s (991–1103)** | 939.5 MB/s (800–967) | +13.4% | 2.05 / 2.00 ms |
| `vmess` | **555.2 MB/s (518–626)** | - | - | **597.5 MB/s (570–617)** | - | - | 1.77 / - ms |
| `anytls` | **644.2 MB/s (453–692)** | - | - | **731.5 MB/s (679–745)** | - | - | 1.67 / - ms |
| `tuic` | **109.7 MB/s (101–112)** | - | - | **112.6 MB/s (112–114)** | - | - | 1.84 / - ms |
| `http` | **1327.9 MB/s (959–1735)** | - | - | **2529.4 MB/s (2287–2723)** | - | - | 1.92 / - ms |
| `socks` | **1276.6 MB/s (657–1909)** | - | - | **2622.1 MB/s (2562–2809)** | - | - | 1.73 / - ms |
