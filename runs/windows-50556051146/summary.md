## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.94 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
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

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **555.0 MB/s (380–856)** | 382.2 MB/s (295–473) | +45.2% | **863.8 MB/s (781–912)** | 582.9 MB/s (544–594) | +48.2% | 11.80 / 14.38 ms |
| `ss-chacha20` | **529.1 MB/s (491–622)** | 248.8 MB/s (241–281) | +112.7% | **721.0 MB/s (684–732)** | 452.7 MB/s (417–496) | +59.3% | 1.92 / 2.70 ms |
| `ss-2022` | **1096.6 MB/s (712–1276)** | 380.9 MB/s (307–548) | +187.9% | **1375.9 MB/s (1303–1406)** | 962.3 MB/s (875–1080) | +43.0% | 1.79 / 14.22 ms |
| `vless-plain` | **1182.7 MB/s (883–1779)** | 927.3 MB/s (588–1572) | +27.5% | **1997.6 MB/s (1617–2317)** | 1615.0 MB/s (1340–1700) | +23.7% | 1.85 / 2.25 ms |
| `vless-tls-vision` | **573.8 MB/s (397–608)** | 425.0 MB/s (350–547) | +35.0% | **920.0 MB/s (900–927)** | 623.7 MB/s (602–657) | +47.5% | 4.88 / 16.05 ms |
| `trojan-tls` | **604.0 MB/s (307–687)** | 447.0 MB/s (345–596) | +35.1% | **952.0 MB/s (900–1001)** | 613.1 MB/s (579–706) | +55.3% | 4.49 / 3.56 ms |
| `hysteria2` | **125.2 MB/s (118–134)** | 147.9 MB/s (140–154) | -15.3% | **131.8 MB/s (118–149)** | 143.3 MB/s (141–146) | -8.0% | 7.19 / 2.28 ms |
| `snell-v6` | **689.8 MB/s (526–716)** | 321.2 MB/s (244–406) | +114.7% | **1153.5 MB/s (1065–1214)** | 345.0 MB/s (294–438) | +234.4% | 2.25 / 2.91 ms |
| `vmess` | **602.3 MB/s (390–630)** | 277.4 MB/s (207–297) | +117.1% | **747.5 MB/s (702–805)** | 735.6 MB/s (538–745) | +1.6% | 1.91 / 12.70 ms |
| `anytls` | **609.4 MB/s (560–885)** | 805.2 MB/s (539–823) | -24.3% | **830.8 MB/s (774–875)** | 1135.9 MB/s (1046–1187) | -26.9% | 1.86 / 12.58 ms |
| `tuic` | **120.9 MB/s (96–137)** | 127.2 MB/s (107–164) | -5.0% | **144.2 MB/s (125–156)** | 140.5 MB/s (137–141) | +2.6% | 2.04 / 7.79 ms |
| `http` | **1867.7 MB/s (755–2166)** | 650.5 MB/s (311–807) | +187.1% | **1716.1 MB/s (1313–1882)** | 1494.9 MB/s (1127–1583) | +14.8% | 2.08 / 2.25 ms |
| `socks` | **1356.9 MB/s (707–1466)** | 684.0 MB/s (398–961) | +98.4% | **1735.6 MB/s (1409–1770)** | 1524.1 MB/s (976–1616) | +13.9% | 1.96 / 2.00 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 10.56 / 12.90 ms | 11.80 / 14.38 ms |
| `ss-chacha20` | 0.76 / 1.05 ms | 1.92 / 2.70 ms |
| `ss-2022` | 0.68 / 12.92 ms | 1.79 / 14.22 ms |
| `vless-plain` | 0.69 / 0.96 ms | 1.85 / 2.25 ms |
| `vless-tls-vision` | 3.66 / 14.64 ms | 4.88 / 16.05 ms |
| `trojan-tls` | 3.44 / 2.18 ms | 4.49 / 3.56 ms |
| `hysteria2` | 5.49 / 0.63 ms | 7.19 / 2.28 ms |
| `snell-v6` | 0.79 / 1.08 ms | 2.25 / 2.91 ms |
| `vmess` | 0.71 / 11.30 ms | 1.91 / 12.70 ms |
| `anytls` | 0.48 / 11.23 ms | 1.86 / 12.58 ms |
| `tuic` | 0.57 / 6.09 ms | 2.04 / 7.79 ms |
| `http` | 0.97 / 1.21 ms | 2.08 / 2.25 ms |
| `socks` | 1.24 / 1.33 ms | 1.96 / 2.00 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **555.0 MB/s (380–856)** | 587.2 MB/s (475–602) | -5.5% | **863.8 MB/s (781–912)** | 618.5 MB/s (557–668) | +39.7% | 11.80 / 2.28 ms |
| `ss-chacha20` | **529.1 MB/s (491–622)** | 406.2 MB/s (336–487) | +30.3% | **721.0 MB/s (684–732)** | 510.3 MB/s (455–569) | +41.3% | 1.92 / 1.96 ms |
| `ss-2022` | **1096.6 MB/s (712–1276)** | 642.4 MB/s (546–893) | +70.7% | **1375.9 MB/s (1303–1406)** | 1019.8 MB/s (947–1092) | +34.9% | 1.79 / 2.12 ms |
| `vless-plain` | **1182.7 MB/s (883–1779)** | 1139.3 MB/s (824–1273) | +3.8% | **1997.6 MB/s (1617–2317)** | 1448.8 MB/s (1292–1600) | +37.9% | 1.85 / 2.03 ms |
| `vless-tls-vision` | **573.8 MB/s (397–608)** | 619.5 MB/s (427–665) | -7.4% | **920.0 MB/s (900–927)** | 659.3 MB/s (596–715) | +39.5% | 4.88 / 3.62 ms |
| `trojan-tls` | **604.0 MB/s (307–687)** | 674.4 MB/s (536–710) | -10.4% | **952.0 MB/s (900–1001)** | 631.6 MB/s (581–719) | +50.7% | 4.49 / 3.31 ms |
| `hysteria2` | **125.2 MB/s (118–134)** | 92.7 MB/s (74–97) | +35.0% | **131.8 MB/s (118–149)** | 54.9 MB/s (50–57) | +139.9% | 7.19 / 2.28 ms |
| `snell-v6` | **689.8 MB/s (526–716)** | 621.0 MB/s (605–626) | +11.1% | **1153.5 MB/s (1065–1214)** | 843.8 MB/s (703–882) | +36.7% | 2.25 / 2.43 ms |
| `vmess` | **602.3 MB/s (390–630)** | - | - | **747.5 MB/s (702–805)** | - | - | 1.91 / - ms |
| `anytls` | **609.4 MB/s (560–885)** | - | - | **830.8 MB/s (774–875)** | - | - | 1.86 / - ms |
| `tuic` | **120.9 MB/s (96–137)** | - | - | **144.2 MB/s (125–156)** | - | - | 2.04 / - ms |
| `http` | **1867.7 MB/s (755–2166)** | - | - | **1716.1 MB/s (1313–1882)** | - | - | 2.08 / - ms |
| `socks` | **1356.9 MB/s (707–1466)** | - | - | **1735.6 MB/s (1409–1770)** | - | - | 1.96 / - ms |
