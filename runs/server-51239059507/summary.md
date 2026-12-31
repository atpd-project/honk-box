## Unified `honk` Functional E2E & Stress Benchmark

- **Runner**: `Intel(R) Xeon(R) 6973P-C` (4 vCPU, 15.6 GiB RAM, Linux/x86_64)

### 1. Functional Interop & Fallback Matrix

| Test Case | Status | Details |
| :--- | :---: | :--- |
| `mixed-http` | **PASS** | 64 KiB SHA-256 verified |
| `mixed-socks5` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022` | **PASS** | 64 KiB SHA-256 verified |
| `ss-2022-multi` | **PASS** | 64 KiB SHA-256 verified |
| `mixed-udp` | **PASS** | SOCKS5 UDP echo verified |
| `ss-2022-udp` | **PASS** | SOCKS5 UDP echo verified |
| `routing-block` | **PASS** | domain(suffix: blocked.invalid) rejected |
| `vless-reality-fallback` | **PASS** | unauthorized TLS spliced to fallback_dest |
| `shadowtls-v3-fallback` | **PASS** | unauthorized TLS spliced to handshake_dest |

### 2. End-to-End Speed Comparison (`honk↔honk` vs `sing-box↔sing-box`)

1-Stream and 4-Stream are each the median of 5 runs, with their min–max in parentheses.

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sb`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-2022` | **2371.3 MB/s (2265–2441)** | 1625.3 MB/s (1480–1702) | +45.9% | **2884.5 MB/s (2253–3069)** | 2149.3 MB/s (2039–2322) | +34.2% | 3.04 / 4.00 ms |
| `ss-2022-multi` | **2332.4 MB/s (2172–2409)** | 1643.2 MB/s (1503–1742) | +41.9% | **2850.4 MB/s (2722–3025)** | 2248.9 MB/s (2065–2421) | +26.7% | 2.93 / 3.58 ms |

### 4. Client Swap (`honk` client → `honk` server vs `concord` client → `honk` server)

| Protocol | `honk` 1-Stream | `concord` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `concord` 4-Stream | 4-Stream Δ | p50 (`honk` / `concord`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-2022` | 2371.3 MB/s (2265–2441) | 2203.7 MB/s (2077–2443) | +7.6% | 2884.5 MB/s (2253–3069) | 2679.3 MB/s (2540–2799) | +7.7% | 3.04 / 2.82 ms |
| `ss-2022-multi` | 2332.4 MB/s (2172–2409) | 2114.2 MB/s (1929–2283) | +10.3% | 2850.4 MB/s (2722–3025) | 2842.7 MB/s (2452–2969) | +0.3% | 2.93 / 3.00 ms |

### 5. Client Swap (`honk` client → `honk` server vs `sing-box` client → `honk` server)

| Protocol | `honk` 1-Stream | `sing-box` 1-Stream | 1-Stream Δ | `honk` 4-Stream | `sing-box` 4-Stream | 4-Stream Δ | p50 (`honk` / `sing-box`) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `ss-2022` | 2371.3 MB/s (2265–2441) | 1820.9 MB/s (1459–1926) | +30.2% | 2884.5 MB/s (2253–3069) | 2424.2 MB/s (2369–2659) | +19.0% | 3.04 / 3.36 ms |
| `ss-2022-multi` | 2332.4 MB/s (2172–2409) | 1531.8 MB/s (1436–1620) | +52.3% | 2850.4 MB/s (2722–3025) | 2363.9 MB/s (2192–2371) | +20.6% | 2.93 / 3.65 ms |
