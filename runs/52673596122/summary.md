> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release-perf`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `54.27 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 87.9 | 43.73 | 50.88 | 133.451 | 0.1 | 187532.2 / 3.0 | 28124.0 | 371595.2 / 0.148 | 0.2 | 89820.4 (0.788) | 44.6 |
| `honk_tun_direct` | 23.3 | 41.11 | 95.47 | 54.264 | 155.6 | 124711.0 / 3.3 | 28495.0 | 145343.9 / 0.336 | 108.7 | 68221.2 (0.985) | 68.8 |
| `honk_tun_redirect_direct` | 64.1 | 41.63 | 45.5 | 65.186 | 75.1 | 127465.8 / 2.42 | 19647.9 | 138761.8 / 0.355 | 105.4 | 78781.5 (0.522) | 44.95 |
| `honk_tproxy_direct` | 25.8 | 37.52 | 43.5 | 65.616 | 74.2 | 130144.7 / 2.42 | 20074.0 | 136760.4 / 0.338 | 88.7 | 72339.8 (0.691) | 43.05 |
| `singbox_ebpf_socket_assign_direct` | 159.7 | 64.94 | 115.89 | 66.891 | 81.1 | 121783.7 / 2.86 | 8268.5 | 79838.5 / 0.88 | 156.7 | 37313.7 (1.069) | 112.37 |
| `singbox_tun_go_direct` | 189.6 | 62.28 | 85.7 | 62.376 | 80.4 | 111789.5 / 3.07 | 6431.5 | 93742.4 / 0.897 | 56.5 | 35943.8 (0.78) | 85.7 |
| `singbox_tun_go_pure_direct` | 50.6 | 61.42 | 235.28 | 19.414 | 101.2 | 75823.2 / 2.48 | 8463.5 | 109869.4 / 0.276 | 56.2 | 67254.5 (0.847) | 89.3 |
| `concord_tproxy_direct` | 23.1 | 17.37 | 19.37 | 61.091 | 76.1 | 123721.4 / 2.44 | 11857.6 | 138532.3 / 0.323 | 101.9 | 72422.7 (0.597) | 19.37 |
| `concord_tun_system_direct` | 23.3 | 19.01 | 48.09 | 54.401 | 158.0 | 121650.1 / 3.5 | 20579.3 | 138801.5 / 0.397 | 103.2 | 68553.6 (0.657) | 24.75 |
| `honk_vless_tls` | 90.3 | 48.91 | 61.34 | 29.526 | 136.0 | 89389.6 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 149.5 | 65.76 | 112.79 | 18.524 | 125.1 | 79096.9 / 3.94 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 132.9 | 62.99 | 101.73 | 18.181 | 125.9 | 74622.7 / 4.12 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.5 | 20.9 | 26.64 | 18.889 | 181.0 | 87896.4 / 3.2 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.3 | 22.57 | 59.65 | 13.368 | 194.9 | 80948.1 / 3.24 | - | - | - | - | - |
| `honk_vless_vision` | 93.9 | 49.42 | 62.96 | 27.988 | 136.1 | 88329.8 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 135.5 | 66.75 | 115.43 | 17.372 | 133.4 | 76867.4 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 134.5 | 62.85 | 105.32 | 16.81 | 136.6 | 73648.4 / 4.17 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.2 | 21.22 | 27.5 | 18.485 | 181.0 | 86130.7 / 3.24 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.2 | 22.29 | 60.44 | 13.201 | 193.3 | 79669.3 / 3.29 | - | - | - | - | - |
| `honk_ss_aead` | 86.7 | 47.09 | 58.6 | 30.136 | 137.5 | 86513.4 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 147.1 | 65.07 | 88.95 | 17.8 | 124.6 | 79100.4 / 3.83 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 121.1 | 61.38 | 79.39 | 17.556 | 121.3 | 74358.6 / 4.06 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.02 | 22.05 | 27.707 | 150.7 | 86728.4 / 3.29 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.1 | 20.53 | 58.11 | 18.613 | 183.9 | 80058.6 / 3.23 | - | - | - | - | - |
| `honk_ss_2022` | 88.2 | 46.42 | 69.7 | 29.134 | 135.0 | 85031.9 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 149.7 | 65.81 | 89.55 | 18.927 | 123.8 | 77025.1 / 3.9 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 120.9 | 62.72 | 81.37 | 19.205 | 124.4 | 73976.9 / 4.07 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.4 | 19.38 | 23.64 | 30.241 | 138.6 | 85913.6 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 24.2 | 20.62 | 58.2 | 17.989 | 183.3 | 79698.3 / 3.26 | - | - | - | - | - |
| `honk_snell_v6` | 101.0 | 46.43 | 63.66 | 21.591 | 147.2 | 64039.6 / 4.22 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 134.8 | 66.48 | 87.41 | 15.438 | 177.8 | 59718.6 / 5.22 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 134.6 | 62.69 | 77.82 | 15.312 | 178.1 | 57270.3 / 5.44 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.3 | 19.06 | 23.34 | 21.038 | 155.3 | 60776.1 / 4.51 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.5 | 20.63 | 58.32 | 14.508 | 182.1 | 57739.6 / 4.73 | - | - | - | - | - |
| `honk_hy2` | 88.5 | 49.87 | 85.64 | 6.135 | 118.7 | 77209.8 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 149.4 | 69.27 | 113.73 | 3.534 | 126.2 | 68314.2 / 3.8 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 139.2 | 65.67 | 100.4 | 3.569 | 128.8 | 65509.9 / 3.92 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.4 | 21.66 | 43.4 | 3.378 | 119.5 | 74794.0 / 3.26 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.5 | 22.91 | 78.79 | 3.005 | 130.4 | 67395.2 / 3.56 | - | - | - | - | - |
| `honk_trojan` | 104.7 | 49.27 | 65.37 | 29.191 | 136.3 | 88299.1 / 3.39 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 149.2 | 66.75 | 108.75 | 18.351 | 124.7 | 79579.9 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 149.5 | 62.62 | 103.58 | 17.532 | 123.4 | 74971.1 / 4.15 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.9 | 20.76 | 26.86 | 18.389 | 180.0 | 87586.6 / 3.21 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.2 | 22.21 | 59.23 | 13.799 | 194.6 | 81216.4 / 3.23 | - | - | - | - | - |
| `honk_vmess` | 84.4 | 47.94 | 61.05 | 20.151 | 140.8 | 83356.2 / 3.2 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 148.8 | 65.93 | 107.45 | 16.825 | 116.3 | 76889.1 / 3.95 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 131.9 | 62.29 | 95.02 | 16.442 | 120.4 | 73447.6 / 4.11 | - | - | - | - | - |
| `honk_anytls` | 90.4 | 49.71 | 70.09 | 23.625 | 157.0 | 87932.1 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 148.0 | 65.92 | 92.14 | 18.651 | 141.1 | 72952.1 / 4.19 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 120.6 | 63.6 | 86.84 | 17.536 | 145.1 | 68327.0 / 4.56 | - | - | - | - | - |
| `honk_tuic` | 104.7 | 48.94 | 86.05 | 5.315 | 112.6 | 79862.1 / 3.19 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 149.0 | 68.68 | 110.61 | 3.549 | 126.5 | 68245.8 / 3.79 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 136.0 | 64.66 | 100.17 | 3.649 | 128.7 | 66345.4 / 3.91 | - | - | - | - | - |
| `honk_naive` | 95.5 | 50.66 | 70.48 | 15.217 | 126.0 | 89367.3 / 2.71 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 104.6 | 50.24 | 58.76 | 14.424 | 156.1 | 86557.1 / 3.11 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 105.0 | 50.18 | 135.72 | 4.586 | 70.7 | 76681.8 / 3.5 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 133.45G / 187.5k / 50.9M | 66.89G / 121.8k / 115.9M | 62.38G / 111.8k / 85.7M | 61.09G / 123.7k / 19.4M | 54.40G / 121.7k / 48.1M |
| **VLESS+TLS** | 29.53G / 89.4k / 61.3M | 18.52G / 79.1k / 112.8M | 18.18G / 74.6k / 101.7M | 18.89G / 87.9k / 26.6M | 13.37G / 80.9k / 59.6M |
| **VLESS+Vision** | 27.99G / 88.3k / 63.0M | 17.37G / 76.9k / 115.4M | 16.81G / 73.6k / 105.3M | 18.48G / 86.1k / 27.5M | 13.20G / 79.7k / 60.4M |
| **SS AEAD** | 30.14G / 86.5k / 58.6M | 17.80G / 79.1k / 89.0M | 17.56G / 74.4k / 79.4M | 27.71G / 86.7k / 22.1M | 18.61G / 80.1k / 58.1M |
| **SS-2022** | 29.13G / 85.0k / 69.7M | 18.93G / 77.0k / 89.5M | 19.20G / 74.0k / 81.4M | 30.24G / 85.9k / 23.6M | 17.99G / 79.7k / 58.2M |
| **Snell v6** | 21.59G / 64.0k / 63.7M | 15.44G / 59.7k / 87.4M | 15.31G / 57.3k / 77.8M | 21.04G / 60.8k / 23.3M | 14.51G / 57.7k / 58.3M |
| **Hysteria2** | 6.13G / 77.2k / 85.6M | 3.53G / 68.3k / 113.7M | 3.57G / 65.5k / 100.4M | 3.38G / 74.8k / 43.4M | 3.00G / 67.4k / 78.8M |
| **Trojan+TLS** | 29.19G / 88.3k / 65.4M | 18.35G / 79.6k / 108.8M | 17.53G / 75.0k / 103.6M | 18.39G / 87.6k / 26.9M | 13.80G / 81.2k / 59.2M |
| **VMess** | 20.15G / 83.4k / 61.0M | 16.82G / 76.9k / 107.5M | 16.44G / 73.4k / 95.0M | - | - |
| **AnyTLS** | 23.62G / 87.9k / 70.1M | 18.65G / 73.0k / 92.1M | 17.54G / 68.3k / 86.8M | - | - |
| **TUIC** | 5.32G / 79.9k / 86.0M | 3.55G / 68.2k / 110.6M | 3.65G / 66.3k / 100.2M | - | - |
| **Naive** | 15.22G / 89.4k / 70.5M | - | - | - | - |
| **TrustTunnel H2** | 14.42G / 86.6k / 58.8M | - | - | - | - |
| **TrustTunnel H3** | 4.59G / 76.7k / 135.7M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +99.5% (honk better) | +54.0% (honk better) | -56.1% (honk better) |
| Direct (honk eBPF vs honk TUN) | +145.9% (honk better) | +50.4% (honk better) | -46.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +7.4% (honk better) | +5.2% (honk better) | +124.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -13.0% (sing-box better) | +11.6% (honk better) | +11.4% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +4.5% (honk better) | +14.0% (honk better) | -46.9% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +179.5% (honk better) | +64.5% (honk better) | -59.4% (honk better) |
| Direct (honk TUN vs concord TUN system) | -0.3% (concord better) | +2.5% (honk better) | +98.5% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +113.9% (honk better) | +67.8% (honk better) | -40.6% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +59.4% (honk better) | +13.0% (honk better) | -45.6% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +62.4% (honk better) | +19.8% (honk better) | -39.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +61.1% (honk better) | +14.9% (honk better) | -45.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +66.5% (honk better) | +19.9% (honk better) | -40.2% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +69.3% (honk better) | +9.4% (honk better) | -34.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +71.7% (honk better) | +16.3% (honk better) | -26.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +53.9% (honk better) | +10.4% (honk better) | -22.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +51.7% (honk better) | +14.9% (honk better) | -14.3% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +39.9% (honk better) | +7.2% (honk better) | -27.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +41.0% (honk better) | +11.8% (honk better) | -18.2% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +73.6% (honk better) | +13.0% (honk better) | -24.7% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +71.9% (honk better) | +17.9% (honk better) | -14.7% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +118.4% (honk better) | +51.6% (honk better) | +162.7% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +145.3% (honk better) | +54.2% (honk better) | +5.8% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +56.3% (honk better) | +1.7% (honk better) | +130.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +120.9% (honk better) | +10.4% (honk better) | +2.8% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +51.4% (honk better) | +2.6% (honk better) | +128.9% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +112.0% (honk better) | +10.9% (honk better) | +4.2% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +8.8% (honk better) | -0.2% (concord better) | +165.8% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +61.9% (honk better) | +8.1% (honk better) | +0.8% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -3.7% (concord better) | -1.0% (concord better) | +194.8% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +62.0% (honk better) | +6.7% (honk better) | +19.8% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +2.6% (honk better) | +5.4% (honk better) | +172.8% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +48.8% (honk better) | +10.9% (honk better) | +9.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +81.6% (honk better) | +3.2% (honk better) | +97.3% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +104.2% (honk better) | +14.6% (honk better) | +8.7% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 167
  bar [133.451, 54.264, 65.186, 65.616, 66.891, 62.376, 19.414, 61.091, 54.401, 29.526, 18.524, 18.181, 18.889, 13.368, 27.988, 17.372, 16.81, 18.485, 13.201, 30.136, 17.8, 17.556, 27.707, 18.613, 29.134, 18.927, 19.205, 30.241, 17.989, 21.591, 15.438, 15.312, 21.038, 14.508, 6.135, 3.534, 3.569, 3.378, 3.005, 29.191, 18.351, 17.532, 18.389, 13.799, 20.151, 16.825, 16.442, 23.625, 18.651, 17.536, 5.315, 3.549, 3.649, 15.217, 14.424, 4.586]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [50.88, 95.47, 45.5, 43.5, 115.89, 85.7, 235.28, 19.37, 48.09, 61.34, 112.79, 101.73, 26.64, 59.65, 62.96, 115.43, 105.32, 27.5, 60.44, 58.6, 88.95, 79.39, 22.05, 58.11, 69.7, 89.55, 81.37, 23.64, 58.2, 63.66, 87.41, 77.82, 23.34, 58.32, 85.64, 113.73, 100.4, 43.4, 78.79, 65.37, 108.75, 103.58, 26.86, 59.23, 61.05, 107.45, 95.02, 70.09, 92.14, 86.84, 86.05, 110.61, 100.17, 70.48, 58.76, 135.72]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 225038
  bar [187532.2, 124711.0, 127465.8, 130144.7, 121783.7, 111789.5, 75823.2, 123721.4, 121650.1, 89389.6, 79096.9, 74622.7, 87896.4, 80948.1, 88329.8, 76867.4, 73648.4, 86130.7, 79669.3, 86513.4, 79100.4, 74358.6, 86728.4, 80058.6, 85031.9, 77025.1, 73976.9, 85913.6, 79698.3, 64039.6, 59718.6, 57270.3, 60776.1, 57739.6, 77209.8, 68314.2, 65509.9, 74794.0, 67395.2, 88299.1, 79579.9, 74971.1, 87586.6, 81216.4, 83356.2, 76889.1, 73447.6, 87932.1, 72952.1, 68327.0, 79862.1, 68245.8, 66345.4, 89367.3, 86557.1, 76681.8]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 21964 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 312 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 934, `ns_proxy.Tcp.RetransSegs` 37269, `ns_upstream.TcpExt.PruneCalled` 6 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1217, `ns_proxy.Tcp.RetransSegs` 63 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 990, `ns_proxy.Tcp.RetransSegs` 32460 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 12384 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 741, `ns_proxy.Tcp.RetransSegs` 8106 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 945, `ns_proxy.Tcp.RetransSegs` 35819, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 288 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2598 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 230, `ns_proxy.Tcp.RetransSegs` 92 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 973, `ns_proxy.Tcp.RetransSegs` 24411, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 509, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5799, `ns_proxy.Tcp.RetransSegs` 1752, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 411 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6802, `ns_proxy.Tcp.RetransSegs` 2090, `ns_upstream.Tcp.RetransSegs` 7329, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 362 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3283, `ns_proxy.Tcp.RetransSegs` 2375, `ns_upstream.Tcp.RetransSegs` 6899 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4544, `ns_proxy.Tcp.RetransSegs` 150, `ns_upstream.Tcp.RetransSegs` 97 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5104, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5664, `ns_proxy.Tcp.RetransSegs` 1042, `ns_upstream.Tcp.RetransSegs` 12 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 294 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7201, `ns_proxy.Tcp.RetransSegs` 1430, `ns_upstream.Tcp.RetransSegs` 6517 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 264 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2694, `ns_proxy.Tcp.RetransSegs` 1649, `ns_upstream.Tcp.RetransSegs` 3089, `ns_upstream.TcpExt.PruneCalled` 28 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3660, `ns_proxy.Tcp.RetransSegs` 184, `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 979 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3176, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 89 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5356, `ns_proxy.Tcp.RetransSegs` 1306, `ns_upstream.Tcp.RetransSegs` 8 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 242 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3335, `ns_proxy.Tcp.RetransSegs` 1956, `ns_upstream.Tcp.RetransSegs` 6650, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 163 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1960, `ns_proxy.Tcp.RetransSegs` 830, `ns_upstream.Tcp.RetransSegs` 6547 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4426, `ns_proxy.Tcp.RetransSegs` 689, `ns_upstream.Tcp.RetransSegs` 63 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7201, `ns_proxy.Tcp.RetransSegs` 51, `ns_upstream.Tcp.RetransSegs` 82 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5834, `ns_proxy.Tcp.RetransSegs` 1009, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 164 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6944, `ns_proxy.Tcp.RetransSegs` 919, `ns_upstream.Tcp.RetransSegs` 3690 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 164 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3400, `ns_proxy.Tcp.RetransSegs` 1046, `ns_upstream.Tcp.RetransSegs` 3106 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6320, `ns_proxy.Tcp.RetransSegs` 1201, `ns_upstream.Tcp.RetransSegs` 32 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 47 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5626, `ns_proxy.Tcp.RetransSegs` 88, `ns_upstream.Tcp.RetransSegs` 40 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4663, `ns_proxy.Tcp.RetransSegs` 887, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6089, `ns_proxy.Tcp.RetransSegs` 353, `ns_upstream.Tcp.RetransSegs` 47 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 114 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3731, `ns_proxy.Tcp.RetransSegs` 279, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 38 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5507, `ns_proxy.Tcp.RetransSegs` 668, `ns_upstream.Tcp.RetransSegs` 33 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3861, `ns_proxy.Tcp.RetransSegs` 150, `ns_upstream.Tcp.RetransSegs` 50 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 238, `ns_upstream.Tcp.RetransSegs` 14 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4001 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 399, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1572 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 582, `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5967, `ns_proxy.Tcp.RetransSegs` 1405, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 395 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6767, `ns_proxy.Tcp.RetransSegs` 1778, `ns_upstream.Tcp.RetransSegs` 6068, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 21, `ns_upstream.Tcp.RetransSegs` 432 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2886, `ns_proxy.Tcp.RetransSegs` 1174, `ns_upstream.Tcp.RetransSegs` 4203, `ns_upstream.TcpExt.PruneCalled` 7 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 7 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4061, `ns_proxy.Tcp.RetransSegs` 161, `ns_upstream.Tcp.RetransSegs` 62 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 769 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5737, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 403 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3054, `ns_proxy.Tcp.RetransSegs` 529, `ns_upstream.Tcp.RetransSegs` 545 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 353 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7403, `ns_proxy.Tcp.RetransSegs` 866, `ns_upstream.Tcp.RetransSegs` 6963, `ns_upstream.TcpExt.PruneCalled` 9 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 361 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4070, `ns_proxy.Tcp.RetransSegs` 1139, `ns_upstream.Tcp.RetransSegs` 5760, `ns_upstream.TcpExt.PruneCalled` 7 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5148, `ns_proxy.Tcp.RetransSegs` 1164, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6553, `ns_proxy.Tcp.RetransSegs` 1275, `ns_upstream.Tcp.RetransSegs` 233, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2897, `ns_proxy.Tcp.RetransSegs` 1431, `ns_upstream.Tcp.RetransSegs` 252 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 590, `ns_upstream.Tcp.RetransSegs` 447 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3316 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 20 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `honk_naive` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 53 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 346 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 5 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 304, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 711 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4795, `ns_upstream.Tcp.RetransSegs` 39 |
