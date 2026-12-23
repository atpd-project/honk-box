## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `23.38 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `45.13 MiB`
- **Runner**: `Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `mid`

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
| `ss-aes256` | **560.9 MB/s (438–719)** | 332.9 MB/s (293–375) | +68.5% | **667.0 MB/s (648–707)** | 633.0 MB/s (596–645) | +5.4% | 2.32 (1.55c) / 2.34 (1.57c) | 3.08 (1.91c) / 1.90 (1.18c) | 1.71 / 2.02 ms |
| `ss-chacha20` | **475.5 MB/s (432–562)** | 232.5 MB/s (220–366) | +104.5% | **598.1 MB/s (521–606)** | 504.8 MB/s (452–536) | +18.5% | 2.83 (1.63c) / 2.56 (1.47c) | 3.47 (1.73c) / 2.47 (1.23c) | 1.71 / 13.54 ms |
| `ss-2022` | **820.2 MB/s (422–963)** | 353.2 MB/s (293–658) | +132.2% | **1202.4 MB/s (1036–1229)** | 1182.8 MB/s (1067–1232) | +1.7% | 1.07 (1.25c) / 1.44 (1.68c) | 1.32 (1.52c) / 1.32 (1.52c) | 1.61 / 7.53 ms |
| `ss-2022-multi` | **774.0 MB/s (520–1061)** | 535.1 MB/s (351–766) | +44.6% | **1111.1 MB/s (1088–1221)** | 1114.5 MB/s (1042–1201) | -0.3% | 1.29 (1.47c) / 1.42 (1.61c) | 1.25 (1.39c) / 1.32 (1.47c) | 1.97 / 2.06 ms |
| `vless-plain` | **1240.1 MB/s (881–1773)** | 904.2 MB/s (547–1562) | +37.1% | **1909.9 MB/s (1795–2098)** | 1831.4 MB/s (1348–1865) | +4.3% | 0.56 (1.09c) / 0.59 (1.13c) | 0.76 (1.30c) / 0.81 (1.38c) | 1.64 / 7.85 ms |
| `vless-tls-vision` | **554.2 MB/s (543–723)** | 483.9 MB/s (355–499) | +14.5% | **775.8 MB/s (726–800)** | 698.5 MB/s (651–731) | +11.1% | 1.93 (1.47c) / 2.22 (1.70c) | 2.39 (1.65c) / 1.93 (1.33c) | 4.89 / 4.19 ms |
| `trojan-tls` | **586.0 MB/s (376–683)** | 437.8 MB/s (322–495) | +33.9% | **802.5 MB/s (768–811)** | 648.9 MB/s (623–707) | +23.7% | 1.73 (1.38c) / 2.10 (1.68c) | 2.69 (1.78c) / 1.93 (1.28c) | 5.39 / 3.55 ms |
| `hysteria2`¹ | **105.3 MB/s (101–114)** | 90.0 MB/s (83–96) | +16.9% | **119.3 MB/s (109–120)** | 107.5 MB/s (107–108) | +11.0% | 8.25 (0.96c) / 14.26 (1.66c) | 18.43 (1.98c) / 12.01 (1.29c) | 1.88 / 2.10 ms |
| `snell-v6` | **794.7 MB/s (618–823)** | 320.8 MB/s (257–351) | +147.7% | **1024.5 MB/s (950–1051)** | 533.5 MB/s (503–547) | +92.0% | 1.42 (1.44c) / 1.85 (1.88c) | 3.78 (2.01c) / 1.76 (0.93c) | 2.10 / 2.47 ms |
| `vmess` | **604.0 MB/s (501–675)** | 286.5 MB/s (219–337) | +110.8% | **609.8 MB/s (593–664)** | 613.7 MB/s (556–627) | -0.6% | 2.44 (1.52c) / 2.56 (1.59c) | 2.76 (1.65c) / 2.10 (1.26c) | 1.71 / 13.87 ms |
| `anytls`¹ | **696.9 MB/s (534–727)** | 515.5 MB/s (468–624) | +35.2% | **715.6 MB/s (688–750)** | 909.6 MB/s (852–985) | -21.3% | 1.95 (1.40c) / 2.66 (1.90c) | 1.64 (1.49c) / 1.83 (1.67c) | 1.39 / 13.35 ms |
| `tuic`¹ | **108.6 MB/s (103–112)** | 95.9 MB/s (91–97) | +13.2% | **100.7 MB/s (71–118)** | 107.1 MB/s (106–111) | -6.0% ⚠️ | 10.03 (0.92c) / 14.75 (1.34c) | 18.60 (2.01c) / 11.45 (1.24c) | 2.24 / 2.22 ms |
| `http` | **1006.5 MB/s (891–1244)** | 721.3 MB/s (557–1775) | +39.5% | **1853.7 MB/s (1793–2016)** | 1717.3 MB/s (1511–1771) | +7.9% | 0.59 (1.10c) / 0.66 (1.24c) | 0.56 (0.93c) / 1.07 (1.78c) | 1.54 / 13.70 ms |
| `socks` | **1582.5 MB/s (1102–1697)** | 1185.1 MB/s (552–1685) | +33.5% | **2006.6 MB/s (1689–2056)** | 1732.5 MB/s (1271–1812) | +15.8% | 0.39 (0.76c) / 0.93 (1.80c) | 0.59 (0.93c) / 1.05 (1.67c) | 1.62 / 14.62 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50 / p95)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency (after 2 warmup probes, >=15 samples).

| Protocol | connect p50 (`honk` / `sb`) | total p50 (`honk` / `sb`) | total p95 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: |
| `ss-aes256` | 0.66 / 0.75 ms | 1.71 / 2.02 ms | 12.81 / 23.22 ms |
| `ss-chacha20` | 0.66 / 12.17 ms | 1.71 / 13.54 ms | 12.41 / 16.42 ms |
| `ss-2022` | 0.61 / 6.22 ms | 1.61 / 7.53 ms | 12.10 / 22.40 ms |
| `ss-2022-multi` | 0.75 / 0.95 ms | 1.97 / 2.06 ms | 12.83 / 27.35 ms |
| `vless-plain` | 0.62 / 6.44 ms | 1.64 / 7.85 ms | 12.53 / 23.00 ms |
| `vless-tls-vision` | 3.76 / 2.51 ms | 4.89 / 4.19 ms | 15.61 / 24.25 ms |
| `trojan-tls` | 4.14 / 2.20 ms | 5.39 / 3.55 ms | 16.54 / 28.57 ms |
| `hysteria2` | 0.49 / 0.57 ms | 1.88 / 2.10 ms | 12.75 / 22.55 ms |
| `snell-v6` | 0.77 / 0.83 ms | 2.10 / 2.47 ms | 13.36 / 24.36 ms |
| `vmess` | 0.65 / 12.14 ms | 1.71 / 13.87 ms | 12.69 / 17.14 ms |
| `anytls` | 0.40 / 11.66 ms | 1.39 / 13.35 ms | 1.44 / 22.77 ms |
| `tuic` | 0.61 / 0.64 ms | 2.24 / 2.22 ms | 13.01 / 27.59 ms |
| `http` | 0.71 / 12.49 ms | 1.54 / 13.70 ms | 1.61 / 25.65 ms |
| `socks` | 1.10 / 13.76 ms | 1.62 / 14.62 ms | 12.30 / 16.00 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | `honk` cli / srv ms/MB | `cc` cli / srv ms/MB | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **560.9 MB/s (438–719)** | 558.1 MB/s (259–782) | +0.5% | **667.0 MB/s (648–707)** | 718.0 MB/s (668–728) | -7.1% | 2.32 (1.55c) / 2.34 (1.57c) | 2.17 (1.52c) / 2.27 (1.59c) | 1.71 / 1.79 ms |
| `ss-chacha20` | **475.5 MB/s (432–562)** | 492.3 MB/s (423–577) | -3.4% | **598.1 MB/s (521–606)** | 599.0 MB/s (563–619) | -0.2% | 2.83 (1.63c) / 2.56 (1.47c) | 2.27 (1.35c) / 3.35 (1.99c) | 1.71 / 1.75 ms |
| `ss-2022` | **820.2 MB/s (422–963)** | 572.9 MB/s (496–729) | +43.2% | **1202.4 MB/s (1036–1229)** | 1196.1 MB/s (1042–1238) | +0.5% | 1.07 (1.25c) / 1.44 (1.68c) | 1.15 (1.33c) / 1.54 (1.78c) | 1.61 / 1.77 ms |
| `ss-2022-multi` | **774.0 MB/s (520–1061)** | 615.8 MB/s (468–1094) | +25.7% | **1111.1 MB/s (1088–1221)** | 1233.1 MB/s (1113–1253) | -9.9% | 1.29 (1.47c) / 1.42 (1.61c) | 1.05 (1.27c) / 1.20 (1.45c) | 1.97 / 2.24 ms |
| `vless-plain` | **1240.1 MB/s (881–1773)** | 944.6 MB/s (722–1167) | +31.3% | **1909.9 MB/s (1795–2098)** | 1677.6 MB/s (1591–1895) | +13.9% | 0.56 (1.09c) / 0.59 (1.13c) | 0.51 (0.88c) / 0.95 (1.63c) | 1.64 / 1.52 ms |
| `vless-tls-vision` | **554.2 MB/s (543–723)** | 605.0 MB/s (351–726) | -8.4% | **775.8 MB/s (726–800)** | 763.6 MB/s (717–766) | +1.6% | 1.93 (1.47c) / 2.22 (1.70c) | 1.51 (1.14c) / 2.12 (1.60c) | 4.89 / 2.65 ms |
| `trojan-tls` | **586.0 MB/s (376–683)** | 527.9 MB/s (280–692) | +11.0% | **802.5 MB/s (768–811)** | 752.1 MB/s (708–781) | +6.7% | 1.73 (1.38c) / 2.10 (1.68c) | 1.85 (1.39c) / 2.32 (1.73c) | 5.39 / 2.55 ms |
| `hysteria2`¹ | **105.3 MB/s (101–114)** | 93.7 MB/s (76–96) | +12.3% | **119.3 MB/s (109–120)** | 60.3 MB/s (47–61) | +97.9% | 8.25 (0.96c) / 14.26 (1.66c) | 23.44 (1.32c) / 19.31 (1.09c) | 1.88 / 1.81 ms |
| `snell-v6` | **794.7 MB/s (618–823)** | 721.0 MB/s (395–761) | +10.2% | **1024.5 MB/s (950–1051)** | 975.4 MB/s (887–984) | +5.0% | 1.42 (1.44c) / 1.85 (1.88c) | 1.51 (1.44c) / 1.98 (1.88c) | 2.10 / 1.95 ms |
| `vmess` | **604.0 MB/s (501–675)** | N/A | N/A | **609.8 MB/s (593–664)** | N/A | N/A | 2.44 (1.52c) / 2.56 (1.59c) | N/A | 1.71 / N/A ms |
| `anytls`¹ | **696.9 MB/s (534–727)** | N/A | N/A | **715.6 MB/s (688–750)** | N/A | N/A | 1.95 (1.40c) / 2.66 (1.90c) | N/A | 1.39 / N/A ms |
| `tuic`¹ | **108.6 MB/s (103–112)** | N/A | N/A | **100.7 MB/s (71–118)** | N/A | N/A | 10.03 (0.92c) / 14.75 (1.34c) | N/A | 2.24 / N/A ms |
| `http` | **1006.5 MB/s (891–1244)** | N/A | N/A | **1853.7 MB/s (1793–2016)** | N/A | N/A | 0.59 (1.10c) / 0.66 (1.24c) | N/A | 1.54 / N/A ms |
| `socks` | **1582.5 MB/s (1102–1697)** | N/A | N/A | **2006.6 MB/s (1689–2056)** | N/A | N/A | 0.39 (0.76c) / 0.93 (1.80c) | N/A | 1.62 / N/A ms |
