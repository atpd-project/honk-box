## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.54 MiB` | **sing-box.exe**: `62.33 MiB` (`sing-box version 1.15.0-beta.6-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `AMD EPYC 7763 64-Core Processor` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `fast`

### 1. Functional E2E Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `mixed-http` | **PASS** | HTTP proxy verified |
| `mixed-socks5` | **PASS** | 64 KiB SHA-256 verified |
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
| `trusttunnel-h2` | **PASS** | 64 KiB SHA-256 verified |
| `trusttunnel-h3` | **PASS** | 64 KiB SHA-256 verified |
| `vless-reality-vision` | **PASS** | 64 KiB SHA-256 verified |
| `naive` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-ss2022` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-snell-v6` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-vless-plain` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-vmess` | **PASS** | 64 KiB SHA-256 verified |
| `shadowtls-trojan` | **PASS** | 64 KiB SHA-256 verified |

### 2. Windows Client Speed Comparison (`honk.exe` vs `sing-box.exe` client, `shared honk.exe backend`)

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses. `N/A` = protocol not supported/configured for that competitor. `cli / srv ms/MB` reports 4-stream CPU cost per MiB and average busy cores. `⚠️` = one side had `<75%` of the peer's total busy cores (`>=2.5c`), indicating likely host CPU contention. `¹` = already verified leading on 12-core real hardware / decoupled WSL2 server; tracked for reference only (not a primary 4-vCPU CI gate). Compare Δ within the same runner tier (`slow` / `mid` / `fast`), not raw MB/s across tiers.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `sb` cli / srv ms/MB | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1582.6 MB/s (1494–1594)** | 389.0 MB/s (368–473) | +306.9% | **1913.8 MB/s (1747–1969)** | 703.5 MB/s (660–719) | +172.1% | 0.66 (1.23c) / 0.56 (1.05c) | 3.69 (2.55c) / 0.54 (0.37c) | 1.46 / 1.80 ms |
| `ss-chacha20` | **1048.0 MB/s (791–1065)** | 393.7 MB/s (324–407) | +166.2% | **1342.1 MB/s (1220–1387)** | 626.1 MB/s (579–640) | +114.4% | 1.10 (1.44c) / 1.02 (1.35c) | 3.69 (2.27c) / 1.20 (0.74c) | 1.46 / 1.82 ms |
| `ss-2022` | **1651.5 MB/s (1141–1680)** | 815.3 MB/s (624–847) | +102.6% | **2013.9 MB/s (1901–2416)** | 1319.5 MB/s (1229–1415) | +52.6% | 0.59 (1.23c) / 0.51 (1.07c) | 1.49 (1.97c) / 0.61 (0.81c) | 1.49 / 1.82 ms |
| `ss-2022-multi` | **1756.4 MB/s (1561–1938)** | 462.8 MB/s (375–831) | +279.6% | **2018.3 MB/s (1955–2140)** | 1245.5 MB/s (1176–1381) | +62.0% | 0.59 (1.18c) / 0.49 (0.99c) | 1.66 (2.09c) / 0.54 (0.67c) | 1.45 / 1.80 ms |
| `vless-plain` | **2189.7 MB/s (1340–2307)** | 1517.5 MB/s (858–2010) | +44.3% | **3083.3 MB/s (2670–3200)** | 2345.8 MB/s (1974–2570) | +31.4% | 0.27 (0.79c) / 0.27 (0.79c) | 0.64 (1.47c) / 0.32 (0.74c) | 1.49 / 1.82 ms |
| `vless-tls-vision` | **1391.5 MB/s (983–1615)** | 465.2 MB/s (427–473) | +199.1% | **1941.5 MB/s (1617–2129)** | 701.0 MB/s (664–731) | +177.0% | 0.68 (1.28c) / 0.59 (1.10c) | 3.20 (2.23c) / 0.61 (0.42c) | 2.31 / 2.91 ms |
| `trojan-tls` | **1440.5 MB/s (1034–1667)** | 442.3 MB/s (417–494) | +225.7% | **2031.0 MB/s (1920–2213)** | 693.2 MB/s (616–741) | +193.0% | 0.64 (1.31c) / 0.51 (1.06c) | 3.61 (2.48c) / 0.41 (0.28c) | 2.31 / 2.89 ms |
| `hysteria2`¹ | **302.2 MB/s (248–327)** | 190.7 MB/s (171–197) | +58.5% | **269.4 MB/s (261–286)** | 195.5 MB/s (191–207) | +37.8% ⚠️ | 3.47 (0.94c) / 3.86 (1.05c) | 11.30 (2.24c) / 5.10 (1.01c) | 1.58 / 1.88 ms |
| `snell-v6` | **1357.0 MB/s (923–1420)** | 364.2 MB/s (205–420) | +272.6% | **1492.9 MB/s (1409–1699)** | 623.2 MB/s (588–637) | +139.5% | 0.73 (1.11c) / 0.76 (1.15c) | 3.78 (2.33c) / 0.68 (0.42c) | 1.58 / 11.89 ms |
| `vmess` | **860.5 MB/s (798–1140)** | 312.0 MB/s (297–346) | +175.8% | **1597.0 MB/s (1397–1638)** | 565.5 MB/s (536–575) | +182.4% | 0.98 (1.53c) / 0.85 (1.34c) | 4.27 (2.38c) / 1.07 (0.60c) | 1.50 / 1.90 ms |
| `anytls`¹ | **1352.8 MB/s (792–1447)** | 510.0 MB/s (362–613) | +165.3% | **1801.0 MB/s (1680–1913)** | 1150.3 MB/s (1060–1198) | +56.6% | 0.85 (1.54c) / 0.71 (1.28c) | 2.03 (2.29c) / 0.56 (0.64c) | 1.41 / 1.51 ms |
| `tuic`¹ | **190.0 MB/s (177–195)** | 132.9 MB/s (131–134) | +43.0% | **214.2 MB/s (213–239)** | 168.9 MB/s (167–186) | +26.9% ⚠️ | 4.27 (0.95c) / 5.15 (1.14c) | 9.94 (1.71c) / 6.76 (1.16c) | 1.48 / 2.05 ms |
| `http` | **2390.3 MB/s (1362–2473)** | 752.1 MB/s (541–1240) | +217.8% | **2800.9 MB/s (2789–3060)** | 1960.9 MB/s (1550–2244) | +42.8% | 0.34 (0.99c) / 0.24 (0.70c) | 0.73 (1.39c) / 0.32 (0.60c) | 1.46 / 1.92 ms |
| `socks` | **2194.8 MB/s (2115–2351)** | 1285.9 MB/s (705–1718) | +70.7% | **2918.1 MB/s (2853–3198)** | 2264.0 MB/s (2120–2552) | +28.9% | 0.41 (1.23c) / 0.34 (1.02c) | 0.81 (1.87c) / 0.29 (0.68c) | 1.72 / 1.78 ms |
| `trusttunnel-h2` | **719.4 MB/s (657–947)** | N/A | N/A | **1302.5 MB/s (1147–1335)** | N/A | N/A | 1.34 (1.68c) / 1.00 (1.25c) | N/A | 1.34 / N/A ms |
| `trusttunnel-h3` | **205.4 MB/s (200–222)** | N/A | N/A | **194.2 MB/s (184–202)** | N/A | N/A | 7.20 (1.39c) / 5.15 (1.00c) | N/A | 1.69 / N/A ms |
| `vless-reality-vision` | **1225.3 MB/s (868–1315)** | 447.5 MB/s (393–483) | +173.8% | **1674.9 MB/s (1518–1880)** | 713.2 MB/s (674–730) | +134.8% ⚠️ | 0.71 (1.20c) / 0.49 (0.83c) | 3.54 (2.49c) / 0.71 (0.50c) | 2.45 / 3.13 ms |
| `naive` | **925.5 MB/s (870–950)** | 339.1 MB/s (327–346) | +173.0% | **460.2 MB/s (368–574)** | 273.6 MB/s (240–281) | +68.2% | 3.03 (1.36c) / 2.78 (1.25c) | 6.71 (1.79c) / 3.03 (0.81c) | 1.48 / 2.28 ms |
| `shadowtls` | **496.5 MB/s (459–515)** | 238.8 MB/s (220–248) | +107.9% | **753.6 MB/s (740–756)** | 375.8 MB/s (372–391) | +100.5% | 1.56 (1.17c) / 2.47 (1.85c) | 4.57 (1.73c) / 3.93 (1.49c) | 3.45 / 3.89 ms |
| `shadowtls-ss2022` | **536.1 MB/s (484–549)** | 422.7 MB/s (404–465) | +26.8% | **743.4 MB/s (706–807)** | 592.4 MB/s (539–600) | +25.5% | 1.83 (1.38c) / 2.12 (1.60c) | 2.64 (1.53c) / 2.69 (1.56c) | 3.40 / 3.80 ms |
| `shadowtls-snell-v6` | **440.4 MB/s (389–463)** | 215.7 MB/s (205–221) | +104.2% | **702.7 MB/s (691–737)** | 349.9 MB/s (347–363) | +100.8% | 1.76 (1.25c) / 2.56 (1.82c) | 4.93 (1.73c) / 4.05 (1.42c) | 3.57 / 4.28 ms |
| `shadowtls-vless-plain` | **339.1 MB/s (311–344)** | 245.5 MB/s (235–274) | +38.1% | **468.7 MB/s (420–556)** | 425.9 MB/s (418–448) | +10.0% | 2.71 (1.31c) / 2.54 (1.23c) | 4.25 (1.83c) / 3.00 (1.29c) | 3.58 / 3.84 ms |
| `shadowtls-vmess` | **467.1 MB/s (446–490)** | 218.5 MB/s (211–224) | +113.8% | **705.8 MB/s (667–734)** | 332.2 MB/s (327–342) | +112.5% | 1.81 (1.26c) / 2.69 (1.87c) | 5.44 (1.82c) / 4.08 (1.36c) | 8.23 / 4.34 ms |
| `shadowtls-trojan` | **502.5 MB/s (474–561)** | 229.3 MB/s (220–232) | +119.1% | **733.3 MB/s (658–778)** | 372.9 MB/s (363–390) | +96.6% | 1.85 (1.33c) / 2.52 (1.80c) | 4.74 (1.77c) / 3.86 (1.44c) | 4.32 / 5.07 ms |

### 3. Client Latency Breakdown (`shared honk.exe backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.64 / 0.79 ms | 1.46 / 1.80 ms | 12.47 / 12.11 ms |
| `ss-chacha20` | 0.64 / 0.78 ms | 1.46 / 1.82 ms | 12.13 / 12.17 ms |
| `ss-2022` | 0.66 / 0.90 ms | 1.49 / 1.82 ms | 12.38 / 12.65 ms |
| `ss-2022-multi` | 0.62 / 0.86 ms | 1.45 / 1.80 ms | 11.89 / 12.09 ms |
| `vless-plain` | 0.62 / 0.81 ms | 1.49 / 1.82 ms | 11.95 / 12.06 ms |
| `vless-tls-vision` | 1.46 / 1.88 ms | 2.31 / 2.91 ms | 12.60 / 13.06 ms |
| `trojan-tls` | 1.46 / 1.90 ms | 2.31 / 2.89 ms | 12.96 / 12.95 ms |
| `hysteria2` | 0.45 / 0.57 ms | 1.58 / 1.88 ms | 12.13 / 12.00 ms |
| `snell-v6` | 0.65 / 10.63 ms | 1.58 / 11.89 ms | 11.81 / 12.58 ms |
| `vmess` | 0.63 / 0.77 ms | 1.50 / 1.90 ms | 11.62 / 2.13 ms |
| `anytls` | 0.44 / 0.51 ms | 1.41 / 1.51 ms | 11.17 / 11.71 ms |
| `tuic` | 0.45 / 0.62 ms | 1.48 / 2.05 ms | 12.07 / 12.44 ms |
| `http` | 0.89 / 1.24 ms | 1.46 / 1.92 ms | 11.96 / 12.59 ms |
| `socks` | 1.09 / 1.14 ms | 1.72 / 1.78 ms | 11.61 / 11.89 ms |
| `trusttunnel-h2` | 0.77 / N/A ms | 1.34 / N/A ms | 10.70 / N/A ms |
| `trusttunnel-h3` | 1.00 / N/A ms | 1.69 / N/A ms | 11.98 / N/A ms |
| `vless-reality-vision` | 1.64 / 2.08 ms | 2.45 / 3.13 ms | 2.51 / 13.28 ms |
| `naive` | 0.86 / 0.57 ms | 1.48 / 2.28 ms | 12.30 / 12.52 ms |
| `shadowtls` | 2.16 / 2.37 ms | 3.45 / 3.89 ms | 14.17 / 13.92 ms |
| `shadowtls-ss2022` | 2.16 / 2.44 ms | 3.40 / 3.80 ms | 14.16 / 14.42 ms |
| `shadowtls-snell-v6` | 2.22 / 2.47 ms | 3.57 / 4.28 ms | 14.17 / 15.02 ms |
| `shadowtls-vless-plain` | 2.28 / 2.39 ms | 3.58 / 3.84 ms | 14.26 / 14.50 ms |
| `shadowtls-vmess` | 6.87 / 2.58 ms | 8.23 / 4.34 ms | 14.44 / 15.14 ms |
| `shadowtls-trojan` | 3.42 / 4.00 ms | 4.32 / 5.07 ms | 14.71 / 15.72 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared honk.exe backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **1582.6 MB/s (1494–1594)** | 625.8 MB/s (316–883) | +152.9% | **1913.8 MB/s (1747–1969)** | 1368.5 MB/s (1332–1479) | +39.9% | 0.66 (1.23c) / 0.56 (1.05c) | 1.49 (2.07c) / 0.66 (0.92c) | 1.46 / 1.52 ms |
| `ss-chacha20` | **1048.0 MB/s (791–1065)** | 293.9 MB/s (122–620) | +256.6% | **1342.1 MB/s (1220–1387)** | 1141.0 MB/s (800–1195) | +17.6% | 1.10 (1.44c) / 1.02 (1.35c) | 1.54 (1.59c) / 1.15 (1.19c) | 1.46 / 1.54 ms |
| `ss-2022` | **1651.5 MB/s (1141–1680)** | 772.0 MB/s (668–1081) | +113.9% | **2013.9 MB/s (1901–2416)** | 1568.8 MB/s (1512–1745) | +28.4% | 0.59 (1.23c) / 0.51 (1.07c) | 1.02 (1.63c) / 0.54 (0.85c) | 1.49 / 1.57 ms |
| `ss-2022-multi` | **1756.4 MB/s (1561–1938)** | 984.2 MB/s (605–1062) | +78.5% | **2018.3 MB/s (1955–2140)** | 1653.7 MB/s (1632–1742) | +22.1% ⚠️ | 0.59 (1.18c) / 0.49 (0.99c) | 1.29 (2.15c) / 0.49 (0.81c) | 1.45 / 1.56 ms |
| `vless-plain` | **2189.7 MB/s (1340–2307)** | 1518.5 MB/s (615–1643) | +44.2% | **3083.3 MB/s (2670–3200)** | 2503.4 MB/s (2406–2604) | +23.2% | 0.27 (0.79c) / 0.27 (0.79c) | 0.71 (1.76c) / 0.27 (0.67c) | 1.49 / 1.52 ms |
| `vless-tls-vision` | **1391.5 MB/s (983–1615)** | 606.6 MB/s (436–855) | +129.4% | **1941.5 MB/s (1617–2129)** | 1339.8 MB/s (1268–1360) | +44.9% | 0.68 (1.28c) / 0.59 (1.10c) | 1.42 (1.88c) / 0.51 (0.68c) | 2.31 / 2.47 ms |
| `trojan-tls` | **1440.5 MB/s (1034–1667)** | 568.3 MB/s (408–860) | +153.5% | **2031.0 MB/s (1920–2213)** | 1513.2 MB/s (1479–1592) | +34.2% | 0.64 (1.31c) / 0.51 (1.06c) | 1.32 (2.01c) / 0.61 (0.93c) | 2.31 / 2.47 ms |
| `hysteria2`¹ | **302.2 MB/s (248–327)** | 222.7 MB/s (188–232) | +35.7% | **269.4 MB/s (261–286)** | 141.8 MB/s (125–148) | +90.0% | 3.47 (0.94c) / 3.86 (1.05c) | 12.30 (1.70c) / 5.44 (0.75c) | 1.58 / 1.74 ms |
| `snell-v6` | **1357.0 MB/s (923–1420)** | 498.3 MB/s (399–645) | +172.3% | **1492.9 MB/s (1409–1699)** | 1175.4 MB/s (1126–1215) | +27.0% | 0.73 (1.11c) / 0.76 (1.15c) | 1.61 (1.89c) / 0.66 (0.77c) | 1.58 / 1.56 ms |
| `vmess` | **860.5 MB/s (798–1140)** | N/A | N/A | **1597.0 MB/s (1397–1638)** | N/A | N/A | 0.98 (1.53c) / 0.85 (1.34c) | N/A | 1.50 / N/A ms |
| `anytls`¹ | **1352.8 MB/s (792–1447)** | N/A | N/A | **1801.0 MB/s (1680–1913)** | N/A | N/A | 0.85 (1.54c) / 0.71 (1.28c) | N/A | 1.41 / N/A ms |
| `tuic`¹ | **190.0 MB/s (177–195)** | N/A | N/A | **214.2 MB/s (213–239)** | N/A | N/A | 4.27 (0.95c) / 5.15 (1.14c) | N/A | 1.48 / N/A ms |
| `http` | **2390.3 MB/s (1362–2473)** | N/A | N/A | **2800.9 MB/s (2789–3060)** | N/A | N/A | 0.34 (0.99c) / 0.24 (0.70c) | N/A | 1.46 / N/A ms |
| `socks` | **2194.8 MB/s (2115–2351)** | N/A | N/A | **2918.1 MB/s (2853–3198)** | N/A | N/A | 0.41 (1.23c) / 0.34 (1.02c) | N/A | 1.72 / N/A ms |
| `trusttunnel-h2` | **719.4 MB/s (657–947)** | N/A | N/A | **1302.5 MB/s (1147–1335)** | N/A | N/A | 1.34 (1.68c) / 1.00 (1.25c) | N/A | 1.34 / N/A ms |
| `trusttunnel-h3` | **205.4 MB/s (200–222)** | N/A | N/A | **194.2 MB/s (184–202)** | N/A | N/A | 7.20 (1.39c) / 5.15 (1.00c) | N/A | 1.69 / N/A ms |
| `vless-reality-vision` | **1225.3 MB/s (868–1315)** | N/A | N/A | **1674.9 MB/s (1518–1880)** | N/A | N/A | 0.71 (1.20c) / 0.49 (0.83c) | N/A | 2.45 / N/A ms |
| `naive` | **925.5 MB/s (870–950)** | N/A | N/A | **460.2 MB/s (368–574)** | N/A | N/A | 3.03 (1.36c) / 2.78 (1.25c) | N/A | 1.48 / N/A ms |
| `shadowtls` | **496.5 MB/s (459–515)** | N/A | N/A | **753.6 MB/s (740–756)** | N/A | N/A | 1.56 (1.17c) / 2.47 (1.85c) | N/A | 3.45 / N/A ms |
| `shadowtls-ss2022` | **536.1 MB/s (484–549)** | N/A | N/A | **743.4 MB/s (706–807)** | N/A | N/A | 1.83 (1.38c) / 2.12 (1.60c) | N/A | 3.40 / N/A ms |
| `shadowtls-snell-v6` | **440.4 MB/s (389–463)** | N/A | N/A | **702.7 MB/s (691–737)** | N/A | N/A | 1.76 (1.25c) / 2.56 (1.82c) | N/A | 3.57 / N/A ms |
| `shadowtls-vless-plain` | **339.1 MB/s (311–344)** | N/A | N/A | **468.7 MB/s (420–556)** | N/A | N/A | 2.71 (1.31c) / 2.54 (1.23c) | N/A | 3.58 / N/A ms |
| `shadowtls-vmess` | **467.1 MB/s (446–490)** | N/A | N/A | **705.8 MB/s (667–734)** | N/A | N/A | 1.81 (1.26c) / 2.69 (1.87c) | N/A | 8.23 / N/A ms |
| `shadowtls-trojan` | **502.5 MB/s (474–561)** | N/A | N/A | **733.3 MB/s (658–778)** | N/A | N/A | 1.85 (1.33c) / 2.52 (1.80c) | N/A | 4.32 / N/A ms |
