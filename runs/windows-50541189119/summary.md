## Windows `honk.exe` Functional E2E & Speed Comparison

- **honk.exe**: `22.94 MiB` | **sing-box.exe**: `73.02 MiB` (`sing-box version 1.15.0-beta.2-reF1nd`) | **concord.exe**: `43.03 MiB`
- **Runner**: `Intel(R) Xeon(R) Platinum 8370C CPU @ 2.80GHz` (4 vCPU, 16.0 GiB RAM, Windows/AMD64) | **Tier**: `slow`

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
| `ss-aes256` | **532.5 MB/s (377–698)** | 255.0 MB/s (231–360) | +108.8% | **717.4 MB/s (656–731)** | 409.1 MB/s (400–444) | +75.3% | 1.64 / 3.05 ms |
| `ss-chacha20` | **449.7 MB/s (440–491)** | 229.6 MB/s (186–283) | +95.9% | **602.0 MB/s (540–616)** | 378.2 MB/s (326–388) | +59.2% | 1.64 / 2.52 ms |
| `ss-2022` | **651.9 MB/s (569–800)** | 417.1 MB/s (389–561) | +56.3% | **1189.8 MB/s (1068–1209)** | 845.2 MB/s (773–921) | +40.8% | 1.75 / 2.23 ms |
| `vless-plain` | **1025.2 MB/s (843–1458)** | 509.8 MB/s (355–996) | +101.1% | **1750.2 MB/s (1679–1884)** | 1246.6 MB/s (1204–1334) | +40.4% | 1.60 / 2.19 ms |
| `vless-tls-vision` | **551.9 MB/s (483–682)** | 412.0 MB/s (334–439) | +33.9% | **758.6 MB/s (727–791)** | 452.5 MB/s (428–497) | +67.6% | 4.68 / 15.19 ms |
| `trojan-tls` | **717.2 MB/s (683–768)** | 364.4 MB/s (302–455) | +96.8% | **765.2 MB/s (676–837)** | 472.2 MB/s (458–493) | +62.1% | 4.78 / 4.31 ms |
| `hysteria2` | **100.4 MB/s (80–119)** | 115.0 MB/s (114–121) | -12.7% | **105.3 MB/s (79–112)** | 105.3 MB/s (103–107) | -0.1% | 2.25 / 2.12 ms |
| `snell-v6` | **521.4 MB/s (501–622)** | 285.7 MB/s (206–320) | +82.5% | **685.8 MB/s (663–785)** | 405.0 MB/s (393–416) | +69.3% | 2.16 / 2.69 ms |
| `vmess` | **344.0 MB/s (236–471)** | 327.6 MB/s (220–384) | +5.0% | **357.7 MB/s (258–394)** | 455.6 MB/s (403–480) | -21.5% | 2.44 / 3.73 ms |
| `anytls` | **329.4 MB/s (218–389)** | 465.0 MB/s (375–551) | -29.2% | **266.2 MB/s (243–294)** | 711.7 MB/s (672–975) | -62.6% | 1.64 / 1.73 ms |
| `tuic` | **41.8 MB/s (40–47)** | 95.6 MB/s (91–103) | -56.3% | **41.8 MB/s (38–83)** | 108.5 MB/s (91–109) | -61.5% | 7.25 / 1.96 ms |
| `http` | **1009.5 MB/s (798–1108)** | 609.8 MB/s (477–1313) | +65.6% | **1354.7 MB/s (1167–1497)** | 1633.3 MB/s (1459–1738) | -17.1% | 1.95 / 7.92 ms |
| `socks` | **1078.3 MB/s (812–1093)** | 1023.8 MB/s (570–1758) | +5.3% | **1455.9 MB/s (1166–1509)** | 1763.2 MB/s (1490–1902) | -17.4% | 2.10 / 1.90 ms |

### 3. Client Latency Breakdown (`shared sing-box backend`, sequential p50)

`connect` = SOCKS5 CONNECT to reply; `total` = SOCKS5 request end-to-end latency.

| Protocol | connect (`honk` / `sb`) | total (`honk` / `sb`) |
| :--- | ---: | ---: |
| `ss-aes256` | 0.63 / 1.17 ms | 1.64 / 3.05 ms |
| `ss-chacha20` | 0.62 / 0.94 ms | 1.64 / 2.52 ms |
| `ss-2022` | 0.68 / 0.91 ms | 1.75 / 2.23 ms |
| `vless-plain` | 0.63 / 0.89 ms | 1.60 / 2.19 ms |
| `vless-tls-vision` | 3.64 / 13.64 ms | 4.68 / 15.19 ms |
| `trojan-tls` | 3.73 / 2.87 ms | 4.78 / 4.31 ms |
| `hysteria2` | 0.54 / 0.55 ms | 2.25 / 2.12 ms |
| `snell-v6` | 0.78 / 0.93 ms | 2.16 / 2.69 ms |
| `vmess` | 0.76 / 1.03 ms | 2.44 / 3.73 ms |
| `anytls` | 0.47 / 0.53 ms | 1.64 / 1.73 ms |
| `tuic` | 5.62 / 0.54 ms | 7.25 / 1.96 ms |
| `http` | 0.96 / 6.92 ms | 1.95 / 7.92 ms |
| `socks` | 1.35 / 1.29 ms | 2.10 / 1.90 ms |

### 4. Windows Client Speed Comparison (`honk.exe` vs `concord.exe` client, `shared sing-box backend`)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `cc`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-aes256` | **532.5 MB/s (377–698)** | 582.9 MB/s (475–693) | -8.7% | **717.4 MB/s (656–731)** | 751.7 MB/s (679–756) | -4.6% | 1.64 / 1.66 ms |
| `ss-chacha20` | **449.7 MB/s (440–491)** | 499.4 MB/s (482–558) | -9.9% | **602.0 MB/s (540–616)** | 582.5 MB/s (545–623) | +3.3% | 1.64 / 7.13 ms |
| `ss-2022` | **651.9 MB/s (569–800)** | 622.3 MB/s (521–702) | +4.8% | **1189.8 MB/s (1068–1209)** | 1031.5 MB/s (959–1152) | +15.3% | 1.75 / 1.87 ms |
| `vless-plain` | **1025.2 MB/s (843–1458)** | 854.3 MB/s (759–1846) | +20.0% | **1750.2 MB/s (1679–1884)** | 1541.4 MB/s (1343–1727) | +13.5% | 1.60 / 1.61 ms |
| `vless-tls-vision` | **551.9 MB/s (483–682)** | 525.9 MB/s (405–739) | +4.9% | **758.6 MB/s (727–791)** | 735.4 MB/s (690–765) | +3.2% | 4.68 / 2.54 ms |
| `trojan-tls` | **717.2 MB/s (683–768)** | 735.2 MB/s (595–831) | -2.4% | **765.2 MB/s (676–837)** | 683.6 MB/s (531–793) | +11.9% | 4.78 / 2.53 ms |
| `hysteria2` | **100.4 MB/s (80–119)** | 88.5 MB/s (73–96) | +13.4% | **105.3 MB/s (79–112)** | 60.1 MB/s (55–61) | +75.3% | 2.25 / 1.49 ms |
| `snell-v6` | **521.4 MB/s (501–622)** | 549.0 MB/s (494–790) | -5.0% | **685.8 MB/s (663–785)** | 977.0 MB/s (917–1042) | -29.8% | 2.16 / 1.98 ms |
| `vmess` | **344.0 MB/s (236–471)** | - | - | **357.7 MB/s (258–394)** | - | - | 2.44 / - ms |
| `anytls` | **329.4 MB/s (218–389)** | - | - | **266.2 MB/s (243–294)** | - | - | 1.64 / - ms |
| `tuic` | **41.8 MB/s (40–47)** | - | - | **41.8 MB/s (38–83)** | - | - | 7.25 / - ms |
| `http` | **1009.5 MB/s (798–1108)** | - | - | **1354.7 MB/s (1167–1497)** | - | - | 1.95 / - ms |
| `socks` | **1078.3 MB/s (812–1093)** | - | - | **1455.9 MB/s (1166–1509)** | - | - | 2.10 / - ms |
