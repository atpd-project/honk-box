> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release-perf`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `54.27 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 89.4 | 44.0 | 55.96 | 134.008 | 0.1 | 189779.8 / 2.77 | 28475.6 | 395844.2 / 0.131 | 0.2 | 88151.9 (0.838) | 44.79 |
| `honk_tun_direct` | 23.3 | 40.52 | 92.32 | 54.475 | 156.2 | 124747.4 / 3.32 | 28068.5 | 143247.2 / 0.359 | 107.3 | 67619.7 (0.981) | 63.61 |
| `honk_tun_redirect_direct` | 65.6 | 41.36 | 45.55 | 63.569 | 75.7 | 125932.8 / 2.41 | 20493.0 | 138108.0 / 0.346 | 103.9 | 78938.1 (0.518) | 45.2 |
| `honk_tproxy_direct` | 24.6 | 36.85 | 42.83 | 66.009 | 73.6 | 133718.8 / 2.28 | 19961.9 | 141555.9 / 0.315 | 90.1 | 73132.1 (0.666) | 42.59 |
| `singbox_ebpf_socket_assign_direct` | 147.1 | 65.12 | 117.32 | 65.939 | 79.5 | 121045.0 / 2.87 | 7947.1 | 80880.2 / 0.842 | 157.1 | 37615.8 (1.063) | 105.01 |
| `singbox_tun_go_direct` | 161.3 | 61.54 | 84.7 | 63.143 | 81.9 | 111816.1 / 2.99 | 5937.7 | 93478.5 / 0.403 | 56.7 | 36037.6 (0.795) | 84.7 |
| `singbox_tun_go_pure_direct` | 51.4 | 60.78 | 234.64 | 19.509 | 101.3 | 75601.7 / 2.48 | 8304.7 | 109482.2 / 0.269 | 56.1 | 67209.2 (0.844) | 88.73 |
| `concord_tproxy_direct` | 23.3 | 17.8 | 27.85 | 62.331 | 77.6 | 123610.9 / 2.44 | 11549.7 | 138530.2 / 0.309 | 102.3 | 71625.4 (0.622) | 19.95 |
| `concord_tun_system_direct` | 23.6 | 19.26 | 48.18 | 53.615 | 157.2 | 122298.9 / 3.59 | 20600.1 | 139030.2 / 0.388 | 105.8 | 68471.0 (0.678) | 26.71 |
| `honk_vless_tls` | 95.3 | 49.62 | 64.25 | 28.54 | 136.3 | 89173.5 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 136.2 | 65.82 | 110.78 | 17.968 | 124.1 | 78131.9 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 147.4 | 62.98 | 104.73 | 17.491 | 125.2 | 74532.4 / 4.13 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.6 | 20.79 | 26.89 | 17.769 | 179.8 | 87535.7 / 3.17 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.7 | 22.18 | 59.44 | 12.654 | 194.4 | 80073.3 / 3.27 | - | - | - | - | - |
| `honk_vless_vision` | 90.1 | 48.73 | 61.9 | 26.972 | 135.8 | 87784.3 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 150.4 | 66.75 | 111.27 | 17.377 | 133.7 | 77075.6 / 4.06 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 136.7 | 62.58 | 101.03 | 16.697 | 136.4 | 72069.8 / 4.26 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.9 | 21.16 | 27.0 | 16.842 | 178.8 | 83399.5 / 3.27 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 25.6 | 22.66 | 60.69 | 12.311 | 194.2 | 77477.8 / 3.4 | - | - | - | - | - |
| `honk_ss_aead` | 91.7 | 46.54 | 58.87 | 26.606 | 137.7 | 84173.0 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 153.1 | 65.22 | 88.02 | 16.352 | 123.1 | 76635.0 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 136.3 | 62.69 | 80.0 | 16.436 | 121.3 | 72533.4 / 4.2 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 24.2 | 19.19 | 22.48 | 25.713 | 148.5 | 84367.9 / 3.29 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.9 | 20.79 | 58.27 | 16.623 | 183.3 | 78177.8 / 3.33 | - | - | - | - | - |
| `honk_ss_2022` | 89.9 | 46.95 | 70.09 | 26.322 | 135.4 | 85284.8 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 149.2 | 66.48 | 90.1 | 18.892 | 124.7 | 76961.6 / 3.89 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 108.5 | 62.37 | 80.47 | 18.029 | 125.4 | 72821.8 / 4.1 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.1 | 19.33 | 23.42 | 27.03 | 138.0 | 85125.0 / 3.33 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.87 | 58.39 | 17.317 | 184.8 | 78526.5 / 3.31 | - | - | - | - | - |
| `honk_snell_v6` | 105.3 | 46.29 | 61.09 | 21.454 | 147.1 | 63933.0 / 4.18 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 134.2 | 65.38 | 85.84 | 15.17 | 177.4 | 58916.4 / 5.28 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 137.3 | 63.13 | 78.05 | 14.812 | 177.5 | 56578.2 / 5.43 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.4 | 19.38 | 23.94 | 21.143 | 155.6 | 60641.2 / 4.62 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.8 | 20.69 | 58.77 | 14.093 | 181.6 | 57362.4 / 4.82 | - | - | - | - | - |
| `honk_hy2` | 88.0 | 49.37 | 87.42 | 6.038 | 118.9 | 76651.8 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 139.8 | 68.69 | 114.04 | 3.643 | 128.9 | 68139.4 / 3.83 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 137.4 | 65.89 | 102.04 | 3.503 | 128.7 | 65459.1 / 3.96 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.5 | 22.16 | 43.91 | 3.279 | 119.2 | 74747.4 / 3.25 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.9 | 23.37 | 79.29 | 2.908 | 130.1 | 66330.2 / 3.57 | - | - | - | - | - |
| `honk_trojan` | 93.2 | 48.8 | 61.25 | 25.39 | 136.0 | 87113.3 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 152.4 | 66.52 | 109.38 | 17.298 | 122.9 | 76678.8 / 4.12 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 110.1 | 62.82 | 105.65 | 17.222 | 124.7 | 73416.9 / 4.32 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.0 | 20.75 | 26.52 | 17.558 | 179.9 | 87308.1 / 3.25 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.8 | 22.26 | 59.52 | 13.018 | 193.8 | 80351.2 / 3.24 | - | - | - | - | - |
| `honk_vmess` | 87.2 | 47.54 | 62.56 | 19.845 | 142.1 | 82968.9 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.8 | 65.21 | 110.0 | 16.537 | 117.2 | 76422.4 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 120.7 | 61.38 | 96.4 | 15.812 | 119.7 | 72350.8 / 4.2 | - | - | - | - | - |
| `honk_anytls` | 93.0 | 50.05 | 71.26 | 21.15 | 157.9 | 86850.4 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 137.8 | 66.49 | 95.88 | 18.111 | 142.6 | 71560.9 / 4.29 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 137.1 | 63.43 | 86.48 | 17.111 | 145.9 | 67877.4 / 4.53 | - | - | - | - | - |
| `honk_tuic` | 90.0 | 50.2 | 88.16 | 5.336 | 112.6 | 79238.1 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 137.8 | 68.18 | 108.2 | 3.58 | 127.7 | 68217.4 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.6 | 65.19 | 102.71 | 3.575 | 128.6 | 65961.4 / 3.96 | - | - | - | - | - |
| `honk_naive` | 99.2 | 50.71 | 69.61 | 15.136 | 126.3 | 88769.7 / 2.7 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 95.8 | 49.06 | 57.88 | 14.515 | 156.2 | 86055.5 / 3.12 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 88.9 | 49.77 | 125.11 | 4.284 | 69.4 | 76016.4 / 3.5 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 134.01G / 189.8k / 56.0M | 65.94G / 121.0k / 117.3M | 63.14G / 111.8k / 84.7M | 62.33G / 123.6k / 27.9M | 53.62G / 122.3k / 48.2M |
| **VLESS+TLS** | 28.54G / 89.2k / 64.2M | 17.97G / 78.1k / 110.8M | 17.49G / 74.5k / 104.7M | 17.77G / 87.5k / 26.9M | 12.65G / 80.1k / 59.4M |
| **VLESS+Vision** | 26.97G / 87.8k / 61.9M | 17.38G / 77.1k / 111.3M | 16.70G / 72.1k / 101.0M | 16.84G / 83.4k / 27.0M | 12.31G / 77.5k / 60.7M |
| **SS AEAD** | 26.61G / 84.2k / 58.9M | 16.35G / 76.6k / 88.0M | 16.44G / 72.5k / 80.0M | 25.71G / 84.4k / 22.5M | 16.62G / 78.2k / 58.3M |
| **SS-2022** | 26.32G / 85.3k / 70.1M | 18.89G / 77.0k / 90.1M | 18.03G / 72.8k / 80.5M | 27.03G / 85.1k / 23.4M | 17.32G / 78.5k / 58.4M |
| **Snell v6** | 21.45G / 63.9k / 61.1M | 15.17G / 58.9k / 85.8M | 14.81G / 56.6k / 78.0M | 21.14G / 60.6k / 23.9M | 14.09G / 57.4k / 58.8M |
| **Hysteria2** | 6.04G / 76.7k / 87.4M | 3.64G / 68.1k / 114.0M | 3.50G / 65.5k / 102.0M | 3.28G / 74.7k / 43.9M | 2.91G / 66.3k / 79.3M |
| **Trojan+TLS** | 25.39G / 87.1k / 61.2M | 17.30G / 76.7k / 109.4M | 17.22G / 73.4k / 105.7M | 17.56G / 87.3k / 26.5M | 13.02G / 80.4k / 59.5M |
| **VMess** | 19.84G / 83.0k / 62.6M | 16.54G / 76.4k / 110.0M | 15.81G / 72.4k / 96.4M | - | - |
| **AnyTLS** | 21.15G / 86.9k / 71.3M | 18.11G / 71.6k / 95.9M | 17.11G / 67.9k / 86.5M | - | - |
| **TUIC** | 5.34G / 79.2k / 88.2M | 3.58G / 68.2k / 108.2M | 3.58G / 66.0k / 102.7M | - | - |
| **Naive** | 15.14G / 88.8k / 69.6M | - | - | - | - |
| **TrustTunnel H2** | 14.52G / 86.1k / 57.9M | - | - | - | - |
| **TrustTunnel H3** | 4.28G / 76.0k / 125.1M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +103.2% (honk better) | +56.8% (honk better) | -52.3% (honk better) |
| Direct (honk eBPF vs honk TUN) | +146.0% (honk better) | +52.1% (honk better) | -39.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +5.9% (honk better) | +8.2% (honk better) | +53.8% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -13.7% (sing-box better) | +11.6% (honk better) | +9.0% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +0.7% (honk better) | +12.6% (honk better) | -46.2% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +179.2% (honk better) | +65.0% (honk better) | -60.7% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.6% (honk better) | +2.0% (honk better) | +91.6% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +112.2% (honk better) | +69.7% (honk better) | -33.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +58.8% (honk better) | +14.1% (honk better) | -42.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +63.2% (honk better) | +19.6% (honk better) | -38.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +55.2% (honk better) | +13.9% (honk better) | -44.4% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +61.5% (honk better) | +21.8% (honk better) | -38.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +62.7% (honk better) | +9.8% (honk better) | -33.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +61.9% (honk better) | +16.0% (honk better) | -26.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +39.3% (honk better) | +10.8% (honk better) | -22.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +46.0% (honk better) | +17.1% (honk better) | -12.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +41.4% (honk better) | +8.5% (honk better) | -28.8% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +44.8% (honk better) | +13.0% (honk better) | -21.7% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +65.7% (honk better) | +12.5% (honk better) | -23.3% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +72.4% (honk better) | +17.1% (honk better) | -14.3% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +115.0% (honk better) | +53.5% (honk better) | +100.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +149.9% (honk better) | +55.2% (honk better) | +16.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +60.6% (honk better) | +1.9% (honk better) | +138.9% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +125.5% (honk better) | +11.4% (honk better) | +8.1% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +60.1% (honk better) | +5.3% (honk better) | +129.3% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +119.1% (honk better) | +13.3% (honk better) | +2.0% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +3.5% (honk better) | -0.2% (concord better) | +161.9% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +60.1% (honk better) | +7.7% (honk better) | +1.0% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -2.6% (concord better) | +0.2% (honk better) | +199.3% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +52.0% (honk better) | +8.6% (honk better) | +20.0% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +1.5% (honk better) | +5.4% (honk better) | +155.2% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +52.2% (honk better) | +11.5% (honk better) | +3.9% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +84.1% (honk better) | +2.5% (honk better) | +99.1% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +107.6% (honk better) | +15.6% (honk better) | +10.3% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 168
  bar [134.008, 54.475, 63.569, 66.009, 65.939, 63.143, 19.509, 62.331, 53.615, 28.54, 17.968, 17.491, 17.769, 12.654, 26.972, 17.377, 16.697, 16.842, 12.311, 26.606, 16.352, 16.436, 25.713, 16.623, 26.322, 18.892, 18.029, 27.03, 17.317, 21.454, 15.17, 14.812, 21.143, 14.093, 6.038, 3.643, 3.503, 3.279, 2.908, 25.39, 17.298, 17.222, 17.558, 13.018, 19.845, 16.537, 15.812, 21.15, 18.111, 17.111, 5.336, 3.58, 3.575, 15.136, 14.515, 4.284]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [55.96, 92.32, 45.55, 42.83, 117.32, 84.7, 234.64, 27.85, 48.18, 64.25, 110.78, 104.73, 26.89, 59.44, 61.9, 111.27, 101.03, 27.0, 60.69, 58.87, 88.02, 80.0, 22.48, 58.27, 70.09, 90.1, 80.47, 23.42, 58.39, 61.09, 85.84, 78.05, 23.94, 58.77, 87.42, 114.04, 102.04, 43.91, 79.29, 61.25, 109.38, 105.65, 26.52, 59.52, 62.56, 110.0, 96.4, 71.26, 95.88, 86.48, 88.16, 108.2, 102.71, 69.61, 57.88, 125.11]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227735
  bar [189779.8, 124747.4, 125932.8, 133718.8, 121045.0, 111816.1, 75601.7, 123610.9, 122298.9, 89173.5, 78131.9, 74532.4, 87535.7, 80073.3, 87784.3, 77075.6, 72069.8, 83399.5, 77477.8, 84173.0, 76635.0, 72533.4, 84367.9, 78177.8, 85284.8, 76961.6, 72821.8, 85125.0, 78526.5, 63933.0, 58916.4, 56578.2, 60641.2, 57362.4, 76651.8, 68139.4, 65459.1, 74747.4, 66330.2, 87113.3, 76678.8, 73416.9, 87308.1, 80351.2, 82968.9, 76422.4, 72350.8, 86850.4, 71560.9, 67877.4, 79238.1, 68217.4, 65961.4, 88769.7, 86055.5, 76016.4]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 22257 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1176, `ns_proxy.Tcp.RetransSegs` 27373, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 258, `ns_proxy.Tcp.RetransSegs` 228 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 813, `ns_proxy.Tcp.RetransSegs` 43084, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1633, `ns_proxy.Tcp.RetransSegs` 75 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 944, `ns_proxy.Tcp.RetransSegs` 9552 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 804, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 23613, `ns_proxy.Tcp.RetransSegs` 35748, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 135 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2917 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 44031, `ns_proxy.Tcp.RetransSegs` 38701 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 630 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6, `ns_proxy.Tcp.RetransSegs` 3 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5919, `ns_proxy.Tcp.RetransSegs` 1975, `ns_upstream.Tcp.RetransSegs` 49 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 202 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6997, `ns_proxy.Tcp.RetransSegs` 1339, `ns_upstream.Tcp.RetransSegs` 6461 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 621 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2971, `ns_proxy.Tcp.RetransSegs` 2220, `ns_upstream.Tcp.RetransSegs` 5820 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4119, `ns_proxy.Tcp.RetransSegs` 189, `ns_upstream.Tcp.RetransSegs` 49 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 598 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3071, `ns_proxy.Tcp.RetransSegs` 54, `ns_upstream.Tcp.RetransSegs` 51 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 79 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5422, `ns_proxy.Tcp.RetransSegs` 944, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 246 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6841, `ns_proxy.Tcp.RetransSegs` 1718, `ns_upstream.Tcp.RetransSegs` 3868, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 300 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3107, `ns_proxy.Tcp.RetransSegs` 1620, `ns_upstream.Tcp.RetransSegs` 4342, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3080, `ns_proxy.Tcp.RetransSegs` 178, `ns_upstream.Tcp.RetransSegs` 31 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3435, `ns_proxy.Tcp.RetransSegs` 74, `ns_upstream.Tcp.RetransSegs` 26 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5580, `ns_proxy.Tcp.RetransSegs` 1477, `ns_upstream.Tcp.RetransSegs` 42 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 190 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3126, `ns_proxy.Tcp.RetransSegs` 1228, `ns_upstream.Tcp.RetransSegs` 4024 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 12, `ns_upstream.Tcp.RetransSegs` 254 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1816, `ns_proxy.Tcp.RetransSegs` 1029, `ns_upstream.Tcp.RetransSegs` 6017 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4, `ns_upstream.Tcp.RetransSegs` 42 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4611, `ns_proxy.Tcp.RetransSegs` 915, `ns_upstream.Tcp.RetransSegs` 83 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8565, `ns_proxy.Tcp.RetransSegs` 62, `ns_upstream.Tcp.RetransSegs` 56 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5222, `ns_proxy.Tcp.RetransSegs` 530, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6860, `ns_proxy.Tcp.RetransSegs` 1549, `ns_upstream.Tcp.RetransSegs` 3207 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 123 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3376, `ns_proxy.Tcp.RetransSegs` 1163, `ns_upstream.Tcp.RetransSegs` 3188, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 28 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5879, `ns_proxy.Tcp.RetransSegs` 1057, `ns_upstream.Tcp.RetransSegs` 25 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 656, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6400, `ns_proxy.Tcp.RetransSegs` 79, `ns_upstream.Tcp.RetransSegs` 75 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 17 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4872, `ns_proxy.Tcp.RetransSegs` 779, `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6025, `ns_proxy.Tcp.RetransSegs` 327, `ns_upstream.Tcp.RetransSegs` 48 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3592, `ns_proxy.Tcp.RetransSegs` 331, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5635, `ns_proxy.Tcp.RetransSegs` 916, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4511, `ns_proxy.Tcp.RetransSegs` 185, `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 278, `ns_upstream.Tcp.RetransSegs` 26 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3561 |
| `singbox_ebpf_hy2` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 4 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 18 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 29 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 413, `ns_upstream.Tcp.RetransSegs` 33 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1438 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 140, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5195, `ns_proxy.Tcp.RetransSegs` 902, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 331 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6317, `ns_proxy.Tcp.RetransSegs` 1517, `ns_upstream.Tcp.RetransSegs` 5629, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 368 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3584, `ns_proxy.Tcp.RetransSegs` 1117, `ns_upstream.Tcp.RetransSegs` 6013 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4117, `ns_proxy.Tcp.RetransSegs` 167, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3656, `ns_proxy.Tcp.RetransSegs` 78, `ns_upstream.Tcp.RetransSegs` 51 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 516 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3031, `ns_proxy.Tcp.RetransSegs` 575, `ns_upstream.Tcp.RetransSegs` 771, `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 261 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7007, `ns_proxy.Tcp.RetransSegs` 1037, `ns_upstream.Tcp.RetransSegs` 6948 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 431 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3555, `ns_proxy.Tcp.RetransSegs` 979, `ns_upstream.Tcp.RetransSegs` 5777 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4691, `ns_proxy.Tcp.RetransSegs` 896, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6532, `ns_proxy.Tcp.RetransSegs` 1903, `ns_upstream.Tcp.RetransSegs` 209 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3436, `ns_proxy.Tcp.RetransSegs` 1529, `ns_upstream.Tcp.RetransSegs` 196 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 507, `ns_upstream.Tcp.RetransSegs` 271 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3586 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 356 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 311, `ns_upstream.Tcp.RetransSegs` 29 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 815 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3939, `ns_upstream.Tcp.RetransSegs` 27 |
