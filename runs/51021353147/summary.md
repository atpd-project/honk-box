# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.47 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 96.3 | 43.76 | 48.07 | 126.382 | 0.1 | 189909.3 / 2.85 | 31054.3 | 362207.9 / 0.156 | 0.1 | 81284.2 (0.775) | 39.53 |
| `honk_tun_direct` | 36.2 | 35.88 | 107.84 | 37.983 | 210.2 | 122697.4 / 2.7 | 31394.4 | 147174.5 / 0.331 | 105.3 | 68746.8 (0.992) | 53.46 |
| `honk_tun_redirect_direct` | 64.7 | 35.67 | 39.33 | 64.445 | 77.5 | 123405.7 / 2.53 | 20007.8 | 141466.8 / 0.341 | 103.0 | 76970.9 (0.531) | 39.2 |
| `honk_tproxy_direct` | 38.8 | 33.16 | 43.23 | 66.461 | 73.2 | 131388.2 / 2.28 | 20757.7 | 138870.6 / 0.321 | 88.1 | 71300.8 (0.672) | 43.0 |
| `singbox_ebpf_socket_assign_direct` | 146.2 | 64.69 | 115.53 | 66.713 | 82.3 | 121750.7 / 2.89 | 9225.4 | 79521.2 / 0.828 | 156.8 | 37145.2 (1.086) | 104.43 |
| `singbox_tun_go_direct` | 178.1 | 62.35 | 88.29 | 65.721 | 83.3 | 113648.9 / 3.05 | 6175.1 | 94322.6 / 0.358 | 56.1 | 36462.3 (0.779) | 88.29 |
| `singbox_tun_go_pure_direct` | 50.5 | 62.0 | 235.72 | 19.857 | 101.2 | 76900.6 / 2.46 | 8813.7 | 109950.8 / 0.272 | 55.7 | 67362.3 (0.782) | 89.41 |
| `concord_tproxy_direct` | 22.3 | 17.86 | 27.97 | 64.644 | 75.0 | 123896.7 / 2.48 | 11429.9 | 137153.5 / 0.324 | 102.8 | 70734.2 (0.588) | 20.07 |
| `concord_tun_system_direct` | 23.2 | 19.04 | 48.1 | 54.85 | 158.7 | 121622.4 / 3.56 | 20443.0 | 135304.2 / 0.388 | 103.0 | 68310.2 (0.663) | 25.15 |
| `honk_vless_tls` | 85.3 | 52.79 | 59.3 | 30.348 | 137.1 | 86486.9 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 134.0 | 65.65 | 105.85 | 18.77 | 123.4 | 78300.5 / 4.05 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 134.0 | 63.18 | 101.42 | 18.051 | 124.0 | 73071.8 / 4.34 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.8 | 20.96 | 26.92 | 17.793 | 179.5 | 85307.6 / 3.52 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.0 | 22.62 | 59.9 | 13.558 | 193.2 | 78583.2 / 3.48 | - | - | - | - | - |
| `honk_vless_vision` | 85.5 | 56.28 | 59.43 | 24.806 | 152.0 | 82146.8 / 3.39 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 133.9 | 66.76 | 116.19 | 18.041 | 138.2 | 77177.4 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 119.9 | 63.3 | 102.3 | 17.913 | 138.2 | 73101.3 / 4.22 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.4 | 20.45 | 26.77 | 18.1 | 181.0 | 84450.7 / 3.35 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.3 | 22.34 | 60.2 | 12.911 | 194.0 | 77907.6 / 3.37 | - | - | - | - | - |
| `honk_ss_aead` | 85.0 | 49.35 | 53.18 | 29.371 | 138.1 | 83196.9 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 160.9 | 66.19 | 89.54 | 17.988 | 123.8 | 77934.6 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.1 | 62.5 | 81.49 | 17.701 | 122.4 | 74132.8 / 4.08 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.6 | 19.36 | 22.5 | 27.243 | 150.1 | 84029.4 / 3.32 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.5 | 20.92 | 58.41 | 17.521 | 182.8 | 77858.1 / 3.38 | - | - | - | - | - |
| `honk_ss_2022` | 88.9 | 58.76 | 59.84 | 29.199 | 136.9 | 82636.5 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 135.9 | 65.62 | 89.89 | 20.119 | 124.6 | 77744.1 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 118.7 | 61.96 | 80.35 | 19.895 | 127.5 | 73369.2 / 4.09 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.9 | 18.89 | 22.97 | 31.164 | 139.3 | 83789.4 / 3.35 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.8 | 20.89 | 58.4 | 18.425 | 184.6 | 78203.2 / 3.36 | - | - | - | - | - |
| `honk_snell_v6` | 98.6 | 45.87 | 49.41 | 22.832 | 148.8 | 64166.0 / 4.18 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 146.5 | 65.3 | 86.48 | 15.742 | 179.3 | 60214.2 / 5.09 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 117.6 | 62.93 | 78.17 | 15.541 | 178.6 | 57051.6 / 5.44 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.7 | 19.38 | 24.14 | 21.093 | 155.4 | 60640.6 / 4.56 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.8 | 20.66 | 58.11 | 14.38 | 181.3 | 57474.2 / 4.75 | - | - | - | - | - |
| `honk_hy2` | 83.7 | 47.17 | 80.24 | 6.62 | 117.4 | 77099.4 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 148.7 | 69.25 | 110.56 | 3.584 | 127.1 | 68528.6 / 3.76 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 134.8 | 65.18 | 100.73 | 3.56 | 128.4 | 66201.0 / 3.89 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.5 | 21.8 | 43.75 | 3.583 | 118.4 | 76381.8 / 3.25 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.7 | 23.04 | 79.31 | 3.188 | 128.6 | 67343.8 / 3.49 | - | - | - | - | - |
| `honk_trojan` | 85.5 | 61.74 | 61.79 | 29.324 | 136.0 | 86382.9 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 148.6 | 66.11 | 111.87 | 18.494 | 122.9 | 78074.5 / 4.04 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 146.2 | 62.79 | 100.8 | 17.794 | 125.9 | 73918.5 / 4.24 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.2 | 20.76 | 26.69 | 16.72 | 179.0 | 85496.1 / 3.37 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.1 | 22.13 | 59.47 | 12.929 | 194.7 | 79029.4 / 3.34 | - | - | - | - | - |
| `honk_vmess` | 87.2 | 43.72 | 57.34 | 19.111 | 136.2 | 79484.0 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 149.0 | 64.89 | 107.3 | 16.158 | 116.7 | 74599.5 / 4.1 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 121.4 | 62.42 | 100.14 | 15.605 | 121.1 | 71155.3 / 4.25 | - | - | - | - | - |
| `honk_anytls` | 86.5 | 54.48 | 66.27 | 19.996 | 140.5 | 83806.3 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 135.3 | 66.07 | 94.11 | 18.465 | 143.1 | 70907.1 / 4.3 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 122.2 | 63.22 | 84.57 | 17.745 | 146.5 | 67155.2 / 4.64 | - | - | - | - | - |
| `honk_tuic` | 87.0 | 50.3 | 81.66 | 5.227 | 112.8 | 77721.7 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 148.4 | 67.29 | 107.54 | 3.512 | 126.5 | 67370.9 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 148.5 | 64.31 | 98.9 | 3.418 | 124.9 | 64142.9 / 4.11 | - | - | - | - | - |
| `honk_naive` | 88.0 | 53.3 | 58.73 | 13.245 | 134.0 | 84218.2 / 2.89 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 89.7 | 51.82 | 52.84 | 13.897 | 158.4 | 82232.1 / 3.28 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 101.0 | 53.89 | 125.09 | 4.394 | 71.2 | 72234.8 / 3.68 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 126.38G / 189.9k / 48.1M | 66.71G / 121.8k / 115.5M | 65.72G / 113.6k / 88.3M | 64.64G / 123.9k / 28.0M | 54.85G / 121.6k / 48.1M |
| **VLESS+TLS** | 30.35G / 86.5k / 59.3M | 18.77G / 78.3k / 105.8M | 18.05G / 73.1k / 101.4M | 17.79G / 85.3k / 26.9M | 13.56G / 78.6k / 59.9M |
| **VLESS+Vision** | 24.81G / 82.1k / 59.4M | 18.04G / 77.2k / 116.2M | 17.91G / 73.1k / 102.3M | 18.10G / 84.5k / 26.8M | 12.91G / 77.9k / 60.2M |
| **SS AEAD** | 29.37G / 83.2k / 53.2M | 17.99G / 77.9k / 89.5M | 17.70G / 74.1k / 81.5M | 27.24G / 84.0k / 22.5M | 17.52G / 77.9k / 58.4M |
| **SS-2022** | 29.20G / 82.6k / 59.8M | 20.12G / 77.7k / 89.9M | 19.89G / 73.4k / 80.3M | 31.16G / 83.8k / 23.0M | 18.43G / 78.2k / 58.4M |
| **Snell v6** | 22.83G / 64.2k / 49.4M | 15.74G / 60.2k / 86.5M | 15.54G / 57.1k / 78.2M | 21.09G / 60.6k / 24.1M | 14.38G / 57.5k / 58.1M |
| **Hysteria2** | 6.62G / 77.1k / 80.2M | 3.58G / 68.5k / 110.6M | 3.56G / 66.2k / 100.7M | 3.58G / 76.4k / 43.8M | 3.19G / 67.3k / 79.3M |
| **Trojan+TLS** | 29.32G / 86.4k / 61.8M | 18.49G / 78.1k / 111.9M | 17.79G / 73.9k / 100.8M | 16.72G / 85.5k / 26.7M | 12.93G / 79.0k / 59.5M |
| **VMess** | 19.11G / 79.5k / 57.3M | 16.16G / 74.6k / 107.3M | 15.61G / 71.2k / 100.1M | - | - |
| **AnyTLS** | 20.00G / 83.8k / 66.3M | 18.46G / 70.9k / 94.1M | 17.75G / 67.2k / 84.6M | - | - |
| **TUIC** | 5.23G / 77.7k / 81.7M | 3.51G / 67.4k / 107.5M | 3.42G / 64.1k / 98.9M | - | - |
| **Naive** | 13.24G / 84.2k / 58.7M | - | - | - | - |
| **TrustTunnel H2** | 13.90G / 82.2k / 52.8M | - | - | - | - |
| **TrustTunnel H3** | 4.39G / 72.2k / 125.1M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +89.4% (honk better) | +56.0% (honk better) | -58.4% (honk better) |
| Direct (honk eBPF vs honk TUN) | +232.7% (honk better) | +54.8% (honk better) | -55.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +2.8% (honk better) | +6.0% (honk better) | +54.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -42.2% (sing-box better) | +8.0% (honk better) | +22.1% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | -1.9% (sing-box better) | +8.6% (honk better) | -55.5% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +91.3% (honk better) | +59.6% (honk better) | -54.3% (honk better) |
| Direct (honk TUN vs concord TUN system) | -30.8% (concord better) | +0.9% (honk better) | +124.2% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +92.3% (honk better) | +67.1% (honk better) | -45.6% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +61.7% (honk better) | +10.5% (honk better) | -44.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +68.1% (honk better) | +18.4% (honk better) | -41.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +37.5% (honk better) | +6.4% (honk better) | -48.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +38.5% (honk better) | +12.4% (honk better) | -41.9% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +63.3% (honk better) | +6.8% (honk better) | -40.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +65.9% (honk better) | +12.2% (honk better) | -34.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +45.1% (honk better) | +6.3% (honk better) | -33.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +46.8% (honk better) | +12.6% (honk better) | -25.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +45.0% (honk better) | +6.6% (honk better) | -42.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +46.9% (honk better) | +12.5% (honk better) | -36.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +84.7% (honk better) | +12.5% (honk better) | -27.4% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +86.0% (honk better) | +16.5% (honk better) | -20.3% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +95.5% (honk better) | +53.3% (honk better) | +71.9% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +130.4% (honk better) | +56.1% (honk better) | -0.1% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +70.6% (honk better) | +1.4% (honk better) | +120.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +123.8% (honk better) | +10.1% (honk better) | -1.0% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +37.0% (honk better) | -2.7% (concord better) | +122.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +92.1% (honk better) | +5.4% (honk better) | -1.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +7.8% (honk better) | -1.0% (concord better) | +136.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +67.6% (honk better) | +6.9% (honk better) | -9.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -6.3% (concord better) | -1.4% (concord better) | +160.5% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +58.5% (honk better) | +5.7% (honk better) | +2.5% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +8.2% (honk better) | +5.8% (honk better) | +104.7% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +58.8% (honk better) | +11.6% (honk better) | -15.0% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +84.8% (honk better) | +0.9% (honk better) | +83.4% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +107.7% (honk better) | +14.5% (honk better) | +1.2% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 158
  bar [126.382, 37.983, 64.445, 66.461, 66.713, 65.721, 19.857, 64.644, 54.85, 30.348, 18.77, 18.051, 17.793, 13.558, 24.806, 18.041, 17.913, 18.1, 12.911, 29.371, 17.988, 17.701, 27.243, 17.521, 29.199, 20.119, 19.895, 31.164, 18.425, 22.832, 15.742, 15.541, 21.093, 14.38, 6.62, 3.584, 3.56, 3.583, 3.188, 29.324, 18.494, 17.794, 16.72, 12.929, 19.111, 16.158, 15.605, 19.996, 18.465, 17.745, 5.227, 3.512, 3.418, 13.245, 13.897, 4.394]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 294
  bar [48.07, 107.84, 39.33, 43.23, 115.53, 88.29, 235.72, 27.97, 48.1, 59.3, 105.85, 101.42, 26.92, 59.9, 59.43, 116.19, 102.3, 26.77, 60.2, 53.18, 89.54, 81.49, 22.5, 58.41, 59.84, 89.89, 80.35, 22.97, 58.4, 49.41, 86.48, 78.17, 24.14, 58.11, 80.24, 110.56, 100.73, 43.75, 79.31, 61.79, 111.87, 100.8, 26.69, 59.47, 57.34, 107.3, 100.14, 66.27, 94.11, 84.57, 81.66, 107.54, 98.9, 58.73, 52.84, 125.09]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 227891
  bar [189909.3, 122697.4, 123405.7, 131388.2, 121750.7, 113648.9, 76900.6, 123896.7, 121622.4, 86486.9, 78300.5, 73071.8, 85307.6, 78583.2, 82146.8, 77177.4, 73101.3, 84450.7, 77907.6, 83196.9, 77934.6, 74132.8, 84029.4, 77858.1, 82636.5, 77744.1, 73369.2, 83789.4, 78203.2, 64166.0, 60214.2, 57051.6, 60640.6, 57474.2, 77099.4, 68528.6, 66201.0, 76381.8, 67343.8, 86382.9, 78074.5, 73918.5, 85496.1, 79029.4, 79484.0, 74599.5, 71155.3, 83806.3, 70907.1, 67155.2, 77721.7, 67370.9, 64142.9, 84218.2, 82232.1, 72234.8]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2327 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 28 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3892, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4120, `ns_proxy.Tcp.RetransSegs` 37347, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1194, `ns_proxy.Tcp.RetransSegs` 45350, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 83, `ns_proxy.Tcp.RetransSegs` 1033 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 876, `ns_proxy.Tcp.RetransSegs` 2504 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2262, `ns_proxy.Tcp.RetransSegs` 38533, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 93 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2538 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2274 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 923, `ns_proxy.Tcp.RetransSegs` 34158 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 395 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_proxy.Tcp.RetransSegs` 160 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5812, `ns_proxy.Tcp.RetransSegs` 1082, `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 445 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7205, `ns_proxy.Tcp.RetransSegs` 1040, `ns_upstream.Tcp.RetransSegs` 7077, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 629 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3104, `ns_proxy.Tcp.RetransSegs` 1614, `ns_upstream.Tcp.RetransSegs` 5727, `ns_upstream.TcpExt.PruneCalled` 4 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3255, `ns_proxy.Tcp.RetransSegs` 159, `ns_upstream.Tcp.RetransSegs` 107 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 769 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5276, `ns_proxy.Tcp.RetransSegs` 71, `ns_upstream.Tcp.RetransSegs` 81 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 34 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5734, `ns_proxy.Tcp.RetransSegs` 365, `ns_upstream.Tcp.RetransSegs` 98 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 491 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7427, `ns_proxy.Tcp.RetransSegs` 2030, `ns_upstream.Tcp.RetransSegs` 6406 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 345 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3186, `ns_proxy.Tcp.RetransSegs` 1241, `ns_upstream.Tcp.RetransSegs` 5705, `ns_upstream.TcpExt.PruneCalled` 16 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3967, `ns_proxy.Tcp.RetransSegs` 168, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1736, `ns_proxy.Tcp.RetransSegs` 81, `ns_upstream.Tcp.RetransSegs` 40 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5576, `ns_proxy.Tcp.RetransSegs` 982, `ns_upstream.Tcp.RetransSegs` 21 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 128 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3430, `ns_proxy.Tcp.RetransSegs` 1047, `ns_upstream.Tcp.RetransSegs` 7218 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 228 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1890, `ns_proxy.Tcp.RetransSegs` 985, `ns_upstream.Tcp.RetransSegs` 6369 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 82 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5026, `ns_proxy.Tcp.RetransSegs` 1115, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9525, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 75 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5657, `ns_proxy.Tcp.RetransSegs` 1061, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 108, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6594, `ns_proxy.Tcp.RetransSegs` 2240, `ns_upstream.Tcp.RetransSegs` 4059, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 12, `ns_upstream.Tcp.RetransSegs` 197 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3412, `ns_proxy.Tcp.RetransSegs` 1106, `ns_upstream.Tcp.RetransSegs` 5357 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6435, `ns_proxy.Tcp.RetransSegs` 1213, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9860, `ns_proxy.Tcp.RetransSegs` 83, `ns_upstream.Tcp.RetransSegs` 100 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4645, `ns_proxy.Tcp.RetransSegs` 838, `ns_upstream.Tcp.RetransSegs` 9 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5929, `ns_proxy.Tcp.RetransSegs` 310, `ns_upstream.Tcp.RetransSegs` 34 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 12 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3511, `ns_proxy.Tcp.RetransSegs` 278, `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5686, `ns_proxy.Tcp.RetransSegs` 902, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3450, `ns_proxy.Tcp.RetransSegs` 139, `ns_upstream.Tcp.RetransSegs` 35 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 265, `ns_upstream.Tcp.RetransSegs` 2 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4056 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 23 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 458, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1616 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1358 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6030, `ns_proxy.Tcp.RetransSegs` 1802, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 446 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6702, `ns_proxy.Tcp.RetransSegs` 2432, `ns_upstream.Tcp.RetransSegs` 5210, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 81, `ns_upstream.Tcp.RetransSegs` 553 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2883, `ns_proxy.Tcp.RetransSegs` 1367, `ns_upstream.Tcp.RetransSegs` 5981 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 27, `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3080, `ns_proxy.Tcp.RetransSegs` 211, `ns_upstream.Tcp.RetransSegs` 33 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5980, `ns_proxy.Tcp.RetransSegs` 53, `ns_upstream.Tcp.RetransSegs` 41 |
| `honk_vmess` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 709 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3633, `ns_proxy.Tcp.RetransSegs` 700, `ns_upstream.Tcp.RetransSegs` 250, `ns_upstream.TcpExt.PruneCalled` 12 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 464 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6674, `ns_proxy.Tcp.RetransSegs` 1037, `ns_upstream.Tcp.RetransSegs` 5773, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 444 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3369, `ns_proxy.Tcp.RetransSegs` 1033, `ns_upstream.Tcp.RetransSegs` 6995 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4102, `ns_proxy.Tcp.RetransSegs` 1449, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 61, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7046, `ns_proxy.Tcp.RetransSegs` 1435, `ns_upstream.Tcp.RetransSegs` 401 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 66 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3591, `ns_proxy.Tcp.RetransSegs` 1278, `ns_upstream.Tcp.RetransSegs` 601 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 437, `ns_upstream.Tcp.RetransSegs` 387 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3524 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 20 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 446, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 686, `ns_upstream.Tcp.RetransSegs` 6 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4360, `ns_upstream.Tcp.RetransSegs` 42 |
