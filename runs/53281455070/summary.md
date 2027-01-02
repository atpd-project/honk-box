> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `44.91 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 92.0 | 41.75 | 56.33 | 131.896 | 0.3 | 187467.7 / 2.88 | 30716.1 | 385776.8 / 0.105 | 0.3 | 84621.2 (0.807) | 42.18 |
| `honk_tun_direct` | 36.2 | 39.66 | 84.75 | 54.239 | 157.2 | 124124.5 / 3.44 | 30246.8 | 143261.3 / 0.329 | 107.2 | 68645.8 (0.992) | 52.61 |
| `honk_tun_redirect_direct` | 65.7 | 40.0 | 43.72 | 65.526 | 75.3 | 126117.7 / 2.45 | 22631.5 | 137320.6 / 0.379 | 104.6 | 80114.9 (0.496) | 43.33 |
| `honk_tproxy_direct` | 29.2 | 34.96 | 42.02 | 66.852 | 75.1 | 132932.6 / 2.33 | 22830.5 | 141111.2 / 0.317 | 88.4 | 74108.8 (0.619) | 38.66 |
| `singbox_ebpf_socket_assign_direct` | 146.1 | 65.55 | 115.29 | 67.783 | 82.1 | 123851.0 / 2.82 | 8008.1 | 80277.3 / 0.854 | 155.8 | 38000.6 (1.054) | 105.23 |
| `singbox_tun_go_direct` | 175.8 | 62.24 | 86.39 | 63.757 | 79.8 | 112659.8 / 3.11 | 7094.0 | 94433.6 / 0.369 | 56.3 | 36247.1 (0.807) | 86.39 |
| `singbox_tun_go_pure_direct` | 51.9 | 61.1 | 235.4 | 19.842 | 101.3 | 77057.2 / 2.46 | 8678.2 | 109506.4 / 0.308 | 55.8 | 67508.5 (0.817) | 88.63 |
| `concord_tproxy_direct` | 22.4 | 17.7 | 27.89 | 64.265 | 77.5 | 124613.5 / 2.46 | 11803.2 | 138873.8 / 0.307 | 103.6 | 72081.0 (0.589) | 19.99 |
| `concord_tun_system_direct` | 23.2 | 19.06 | 48.09 | 54.502 | 157.6 | 122674.3 / 3.39 | 20744.8 | 136841.9 / 0.359 | 106.5 | 66494.4 (0.706) | 24.99 |
| `honk_vless_tls` | 107.7 | 46.15 | 61.93 | 28.876 | 136.8 | 87373.4 / 3.95 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 149.0 | 67.16 | 113.14 | 17.88 | 124.2 | 77915.1 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 133.7 | 63.38 | 101.18 | 17.104 | 124.6 | 73915.9 / 4.21 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.6 | 21.02 | 26.73 | 17.985 | 179.2 | 86016.6 / 3.24 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 25.0 | 22.19 | 59.61 | 12.977 | 194.5 | 79958.5 / 3.26 | - | - | - | - | - |
| `honk_vless_vision` | 112.0 | 47.2 | 60.02 | 29.035 | 136.2 | 87599.0 / 3.61 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 136.7 | 66.4 | 116.57 | 17.265 | 136.4 | 76989.8 / 4.02 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 121.3 | 63.56 | 98.89 | 16.814 | 136.2 | 72684.4 / 4.19 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.8 | 20.94 | 27.18 | 17.039 | 178.2 | 83697.5 / 3.35 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.6 | 22.31 | 60.09 | 12.68 | 193.9 | 77314.9 / 3.36 | - | - | - | - | - |
| `honk_ss_aead` | 92.7 | 44.22 | 57.86 | 27.204 | 136.8 | 83882.3 / 3.5 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 136.3 | 65.78 | 87.95 | 16.477 | 124.7 | 76014.0 / 3.96 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 136.8 | 62.55 | 80.36 | 16.487 | 120.2 | 72672.6 / 4.11 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.18 | 22.54 | 26.045 | 149.2 | 83378.6 / 3.39 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.8 | 20.8 | 58.42 | 17.061 | 181.7 | 77426.2 / 3.36 | - | - | - | - | - |
| `honk_ss_2022` | 93.4 | 44.01 | 69.57 | 29.207 | 135.9 | 84543.3 / 3.59 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 147.5 | 65.56 | 89.8 | 19.465 | 124.2 | 77093.4 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 133.4 | 62.26 | 81.15 | 18.668 | 126.7 | 73005.1 / 4.1 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.1 | 19.39 | 23.78 | 30.857 | 138.9 | 85629.9 / 3.4 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.62 | 58.14 | 18.444 | 183.7 | 79166.6 / 3.29 | - | - | - | - | - |
| `honk_snell_v6` | 102.7 | 44.52 | 64.0 | 22.206 | 147.7 | 64530.7 / 4.39 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 146.9 | 66.45 | 87.93 | 15.302 | 177.5 | 59613.0 / 5.18 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 120.9 | 62.8 | 77.2 | 14.848 | 177.1 | 57270.8 / 5.42 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.3 | 19.11 | 23.47 | 20.803 | 155.7 | 60694.4 / 4.55 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.6 | 20.71 | 59.08 | 13.704 | 181.3 | 56849.6 / 4.87 | - | - | - | - | - |
| `honk_hy2` | 92.1 | 46.22 | 84.21 | 5.989 | 118.8 | 74171.8 / 3.54 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 152.1 | 69.07 | 115.21 | 3.544 | 128.0 | 66706.2 / 3.9 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 138.1 | 66.05 | 104.96 | 3.614 | 130.6 | 65138.1 / 3.95 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.3 | 22.07 | 44.01 | 3.426 | 119.9 | 75183.4 / 3.27 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.6 | 23.09 | 78.87 | 3.046 | 129.8 | 67037.4 / 3.58 | - | - | - | - | - |
| `honk_trojan` | 104.1 | 45.81 | 58.7 | 28.79 | 136.1 | 87394.2 / 3.71 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 134.7 | 67.28 | 104.18 | 18.026 | 123.0 | 78457.5 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 134.2 | 62.8 | 102.92 | 17.505 | 124.7 | 74225.3 / 4.14 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.7 | 20.8 | 26.79 | 18.509 | 179.3 | 86152.5 / 3.26 | - | - | - | - | - |
| `concord_tun_system_trojan` | 25.6 | 22.05 | 59.44 | 13.261 | 194.6 | 79808.6 / 3.3 | - | - | - | - | - |
| `honk_vmess` | 92.9 | 45.25 | 61.29 | 19.627 | 142.1 | 81014.3 / 3.52 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 148.5 | 65.43 | 103.45 | 16.33 | 116.9 | 75670.1 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 119.0 | 61.01 | 96.94 | 15.874 | 118.9 | 71881.0 / 4.23 | - | - | - | - | - |
| `honk_anytls` | 103.5 | 46.64 | 69.15 | 22.239 | 158.1 | 86135.5 / 3.42 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 149.3 | 65.73 | 93.66 | 18.577 | 142.7 | 71798.2 / 4.3 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 121.1 | 62.79 | 85.43 | 17.678 | 146.8 | 68373.5 / 4.52 | - | - | - | - | - |
| `honk_tuic` | 91.3 | 49.32 | 86.08 | 5.364 | 107.1 | 78777.9 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 150.9 | 67.86 | 112.64 | 3.54 | 126.4 | 68217.9 / 3.8 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 135.5 | 64.97 | 99.35 | 3.49 | 126.0 | 64961.5 / 4.0 | - | - | - | - | - |
| `honk_naive` | 104.8 | 47.08 | 65.52 | 15.153 | 124.9 | 87011.6 / 2.9 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 106.3 | 45.63 | 56.46 | 14.505 | 157.1 | 84609.7 / 3.24 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 105.5 | 45.66 | 97.52 | 5.269 | 119.1 | 75167.1 / 3.5 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 131.90G / 187.5k / 56.3M | 67.78G / 123.9k / 115.3M | 63.76G / 112.7k / 86.4M | 64.27G / 124.6k / 27.9M | 54.50G / 122.7k / 48.1M |
| **VLESS+TLS** | 28.88G / 87.4k / 61.9M | 17.88G / 77.9k / 113.1M | 17.10G / 73.9k / 101.2M | 17.98G / 86.0k / 26.7M | 12.98G / 80.0k / 59.6M |
| **VLESS+Vision** | 29.04G / 87.6k / 60.0M | 17.27G / 77.0k / 116.6M | 16.81G / 72.7k / 98.9M | 17.04G / 83.7k / 27.2M | 12.68G / 77.3k / 60.1M |
| **SS AEAD** | 27.20G / 83.9k / 57.9M | 16.48G / 76.0k / 88.0M | 16.49G / 72.7k / 80.4M | 26.05G / 83.4k / 22.5M | 17.06G / 77.4k / 58.4M |
| **SS-2022** | 29.21G / 84.5k / 69.6M | 19.46G / 77.1k / 89.8M | 18.67G / 73.0k / 81.2M | 30.86G / 85.6k / 23.8M | 18.44G / 79.2k / 58.1M |
| **Snell v6** | 22.21G / 64.5k / 64.0M | 15.30G / 59.6k / 87.9M | 14.85G / 57.3k / 77.2M | 20.80G / 60.7k / 23.5M | 13.70G / 56.8k / 59.1M |
| **Hysteria2** | 5.99G / 74.2k / 84.2M | 3.54G / 66.7k / 115.2M | 3.61G / 65.1k / 105.0M | 3.43G / 75.2k / 44.0M | 3.05G / 67.0k / 78.9M |
| **Trojan+TLS** | 28.79G / 87.4k / 58.7M | 18.03G / 78.5k / 104.2M | 17.50G / 74.2k / 102.9M | 18.51G / 86.2k / 26.8M | 13.26G / 79.8k / 59.4M |
| **VMess** | 19.63G / 81.0k / 61.3M | 16.33G / 75.7k / 103.5M | 15.87G / 71.9k / 96.9M | - | - |
| **AnyTLS** | 22.24G / 86.1k / 69.2M | 18.58G / 71.8k / 93.7M | 17.68G / 68.4k / 85.4M | - | - |
| **TUIC** | 5.36G / 78.8k / 86.1M | 3.54G / 68.2k / 112.6M | 3.49G / 65.0k / 99.3M | - | - |
| **Naive** | 15.15G / 87.0k / 65.5M | - | - | - | - |
| **TrustTunnel H2** | 14.51G / 84.6k / 56.5M | - | - | - | - |
| **TrustTunnel H3** | 5.27G / 75.2k / 97.5M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +94.6% (honk better) | +51.4% (honk better) | -51.1% (honk better) |
| Direct (honk eBPF vs honk TUN) | +143.2% (honk better) | +51.0% (honk better) | -33.5% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +4.0% (honk better) | +6.7% (honk better) | +50.7% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -14.9% (sing-box better) | +10.2% (honk better) | -1.9% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +2.8% (honk better) | +11.9% (honk better) | -49.4% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +173.4% (honk better) | +61.1% (honk better) | -64.0% (honk better) |
| Direct (honk TUN vs concord TUN system) | -0.5% (concord better) | +1.2% (honk better) | +76.2% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +106.9% (honk better) | +66.4% (honk better) | -34.8% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +61.5% (honk better) | +12.1% (honk better) | -45.3% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +68.8% (honk better) | +18.2% (honk better) | -38.8% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +68.2% (honk better) | +13.8% (honk better) | -48.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +72.7% (honk better) | +20.5% (honk better) | -39.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +65.1% (honk better) | +10.4% (honk better) | -34.2% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +65.0% (honk better) | +15.4% (honk better) | -28.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +50.0% (honk better) | +9.7% (honk better) | -22.5% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +56.5% (honk better) | +15.8% (honk better) | -14.3% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +45.1% (honk better) | +8.2% (honk better) | -27.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +49.6% (honk better) | +12.7% (honk better) | -17.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +69.0% (honk better) | +11.2% (honk better) | -26.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +65.7% (honk better) | +13.9% (honk better) | -19.8% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +105.2% (honk better) | +50.4% (honk better) | +102.0% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +142.0% (honk better) | +52.8% (honk better) | +17.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +60.6% (honk better) | +1.6% (honk better) | +131.7% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +122.5% (honk better) | +9.3% (honk better) | +3.9% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +70.4% (honk better) | +4.7% (honk better) | +120.8% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +129.0% (honk better) | +13.3% (honk better) | -0.1% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +4.4% (honk better) | +0.6% (honk better) | +156.7% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +59.5% (honk better) | +8.3% (honk better) | -1.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -5.3% (concord better) | -1.3% (concord better) | +192.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +58.4% (honk better) | +6.8% (honk better) | +19.7% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +6.7% (honk better) | +6.3% (honk better) | +172.7% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +62.0% (honk better) | +13.5% (honk better) | +8.3% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +74.8% (honk better) | -1.3% (concord better) | +91.3% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +96.6% (honk better) | +10.6% (honk better) | +6.8% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 165
  bar [131.896, 54.239, 65.526, 66.852, 67.783, 63.757, 19.842, 64.265, 54.502, 28.876, 17.88, 17.104, 17.985, 12.977, 29.035, 17.265, 16.814, 17.039, 12.68, 27.204, 16.477, 16.487, 26.045, 17.061, 29.207, 19.465, 18.668, 30.857, 18.444, 22.206, 15.302, 14.848, 20.803, 13.704, 5.989, 3.544, 3.614, 3.426, 3.046, 28.79, 18.026, 17.505, 18.509, 13.261, 19.627, 16.33, 15.874, 22.239, 18.577, 17.678, 5.364, 3.54, 3.49, 15.153, 14.505, 5.269]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [56.33, 84.75, 43.72, 42.02, 115.29, 86.39, 235.4, 27.89, 48.09, 61.93, 113.14, 101.18, 26.73, 59.61, 60.02, 116.57, 98.89, 27.18, 60.09, 57.86, 87.95, 80.36, 22.54, 58.42, 69.57, 89.8, 81.15, 23.78, 58.14, 64.0, 87.93, 77.2, 23.47, 59.08, 84.21, 115.21, 104.96, 44.01, 78.87, 58.7, 104.18, 102.92, 26.79, 59.44, 61.29, 103.45, 96.94, 69.15, 93.66, 85.43, 86.08, 112.64, 99.35, 65.52, 56.46, 97.52]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 224961
  bar [187467.7, 124124.5, 126117.7, 132932.6, 123851.0, 112659.8, 77057.2, 124613.5, 122674.3, 87373.4, 77915.1, 73915.9, 86016.6, 79958.5, 87599.0, 76989.8, 72684.4, 83697.5, 77314.9, 83882.3, 76014.0, 72672.6, 83378.6, 77426.2, 84543.3, 77093.4, 73005.1, 85629.9, 79166.6, 64530.7, 59613.0, 57270.8, 60694.4, 56849.6, 74171.8, 66706.2, 65138.1, 75183.4, 67037.4, 87394.2, 78457.5, 74225.3, 86152.5, 79808.6, 81014.3, 75670.1, 71881.0, 86135.5, 71798.2, 68373.5, 78777.9, 68217.9, 64961.5, 87011.6, 84609.7, 75167.1]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7901 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 866 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5, `ns_proxy.Tcp.RetransSegs` 9 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9595, `ns_proxy.Tcp.RetransSegs` 36232, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 405 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 67139, `ns_proxy.Tcp.RetransSegs` 31958, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 810, `ns_proxy.Tcp.RetransSegs` 3908, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2254, `ns_proxy.Tcp.RetransSegs` 37820, `ns_upstream.TcpExt.PruneCalled` 8 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 180 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2511 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 232 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1355, `ns_proxy.Tcp.RetransSegs` 22440 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 935 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5977, `ns_proxy.Tcp.RetransSegs` 1584, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 378 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7140, `ns_proxy.Tcp.RetransSegs` 1448, `ns_upstream.Tcp.RetransSegs` 5094, `ns_upstream.TcpExt.PruneCalled` 19 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 509 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2711, `ns_proxy.Tcp.RetransSegs` 2469, `ns_upstream.Tcp.RetransSegs` 5495, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4437, `ns_proxy.Tcp.RetransSegs` 166, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3700, `ns_proxy.Tcp.RetransSegs` 66, `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6116, `ns_proxy.Tcp.RetransSegs` 887, `ns_upstream.Tcp.RetransSegs` 40 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 413 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7615, `ns_proxy.Tcp.RetransSegs` 2276, `ns_upstream.Tcp.RetransSegs` 4359 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 371 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3146, `ns_proxy.Tcp.RetransSegs` 1768, `ns_upstream.Tcp.RetransSegs` 5445 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3217, `ns_proxy.Tcp.RetransSegs` 192, `ns_upstream.Tcp.RetransSegs` 93 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 664 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3928, `ns_proxy.Tcp.RetransSegs` 77, `ns_upstream.Tcp.RetransSegs` 27 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 54 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5521, `ns_proxy.Tcp.RetransSegs` 700, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 183 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3234, `ns_proxy.Tcp.RetransSegs` 1533, `ns_upstream.Tcp.RetransSegs` 5583 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 208 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1742, `ns_proxy.Tcp.RetransSegs` 826, `ns_upstream.Tcp.RetransSegs` 4244, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 35 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4399, `ns_proxy.Tcp.RetransSegs` 681, `ns_upstream.Tcp.RetransSegs` 36 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 681, `ns_upstream.Tcp.RetransSegs` 50 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8653, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5615, `ns_proxy.Tcp.RetransSegs` 1106, `ns_upstream.Tcp.RetransSegs` 12 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 252 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6281, `ns_proxy.Tcp.RetransSegs` 2915, `ns_upstream.Tcp.RetransSegs` 3497, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 47 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3530, `ns_proxy.Tcp.RetransSegs` 1758, `ns_upstream.Tcp.RetransSegs` 4133 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6363, `ns_proxy.Tcp.RetransSegs` 853, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 135 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3437, `ns_proxy.Tcp.RetransSegs` 85, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3807, `ns_proxy.Tcp.RetransSegs` 793, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6002, `ns_proxy.Tcp.RetransSegs` 321, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2291, `ns_proxy.Tcp.RetransSegs` 296, `ns_upstream.Tcp.RetransSegs` 44 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5269, `ns_proxy.Tcp.RetransSegs` 811, `ns_upstream.Tcp.RetransSegs` 46 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3336, `ns_proxy.Tcp.RetransSegs` 149, `ns_upstream.Tcp.RetransSegs` 51 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 931, `ns_upstream.Tcp.RetransSegs` 13 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4024 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 474, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1478 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 851, `ns_upstream.Tcp.RetransSegs` 33 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `honk_trojan` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 82 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6217, `ns_proxy.Tcp.RetransSegs` 1389, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 317 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6727, `ns_proxy.Tcp.RetransSegs` 2014, `ns_upstream.Tcp.RetransSegs` 4692, `ns_upstream.TcpExt.PruneCalled` 19 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 578 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2784, `ns_proxy.Tcp.RetransSegs` 963, `ns_upstream.Tcp.RetransSegs` 6386 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4691, `ns_proxy.Tcp.RetransSegs` 135, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 725, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5670, `ns_proxy.Tcp.RetransSegs` 56, `ns_upstream.Tcp.RetransSegs` 40 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1059 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3413, `ns_proxy.Tcp.RetransSegs` 447, `ns_upstream.Tcp.RetransSegs` 515, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 335 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7524, `ns_proxy.Tcp.RetransSegs` 1005, `ns_upstream.Tcp.RetransSegs` 7866 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 454 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3301, `ns_proxy.Tcp.RetransSegs` 888, `ns_upstream.Tcp.RetransSegs` 6082 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5280, `ns_proxy.Tcp.RetransSegs` 579, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 39 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7854, `ns_proxy.Tcp.RetransSegs` 2025, `ns_upstream.Tcp.RetransSegs` 483 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3445, `ns_proxy.Tcp.RetransSegs` 1511, `ns_upstream.Tcp.RetransSegs` 257, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 120, `ns_upstream.Tcp.RetransSegs` 223 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3605 |
| `singbox_ebpf_tuic` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_naive` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 19, `ns_upstream.Tcp.RetransSegs` 89 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 384, `ns_upstream.Tcp.RetransSegs` 5 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 89 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 345, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 17 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1004 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3187 |
