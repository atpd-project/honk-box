> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `45.22 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 107.1 | 41.69 | 47.5 | 133.468 | 0.4 | 189064.3 / 2.91 | 24629.0 | 381937.8 / 0.139 | 0.3 | 96796.6 (0.77) | 42.45 |
| `honk_tun_direct` | 35.9 | 39.6 | 84.56 | 55.117 | 156.6 | 126939.6 / 3.24 | 31323.4 | 144474.3 / 0.353 | 107.5 | 68246.0 (0.956) | 51.3 |
| `honk_tun_redirect_direct` | 64.1 | 40.47 | 44.63 | 67.823 | 74.6 | 128881.2 / 2.35 | 22815.8 | 139234.8 / 0.354 | 106.2 | 81132.8 (0.471) | 44.41 |
| `honk_tproxy_direct` | 37.4 | 36.1 | 43.27 | 69.414 | 73.7 | 134929.7 / 2.21 | 24351.2 | 142182.4 / 0.32 | 88.4 | 73294.4 (0.617) | 40.38 |
| `singbox_ebpf_socket_assign_direct` | 148.5 | 65.46 | 115.53 | 69.312 | 85.9 | 124389.5 / 2.76 | 9216.6 | 81398.2 / 0.821 | 156.4 | 38330.8 (1.055) | 106.48 |
| `singbox_tun_go_direct` | 172.8 | 62.1 | 85.71 | 66.985 | 87.8 | 115325.9 / 2.94 | 6961.6 | 95234.7 / 0.389 | 56.0 | 36782.5 (0.782) | 85.71 |
| `singbox_tun_go_pure_direct` | 50.8 | 61.04 | 234.24 | 20.28 | 101.2 | 77774.0 / 2.42 | 8899.8 | 110162.0 / 0.278 | 55.6 | 67242.8 (0.807) | 88.01 |
| `concord_tproxy_direct` | 22.6 | 17.57 | 19.57 | 65.503 | 78.8 | 125513.5 / 2.44 | 11802.0 | 140710.5 / 0.298 | 105.7 | 71362.5 (0.593) | 19.52 |
| `concord_tun_system_direct` | 23.9 | 18.92 | 47.88 | 54.991 | 157.9 | 123394.6 / 3.53 | 20620.0 | 139269.5 / 0.361 | 106.0 | 69682.3 (0.699) | 24.69 |
| `honk_vless_tls` | 113.9 | 47.8 | 62.52 | 29.871 | 136.5 | 88173.2 / 4.11 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 134.6 | 66.36 | 108.61 | 18.6 | 124.2 | 79016.0 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 146.8 | 62.68 | 103.26 | 18.138 | 125.3 | 75287.5 / 4.15 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.9 | 21.2 | 26.76 | 18.332 | 181.0 | 87483.8 / 3.16 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.2 | 22.21 | 60.8 | 13.359 | 195.0 | 81616.4 / 3.19 | - | - | - | - | - |
| `honk_vless_vision` | 106.7 | 47.16 | 61.12 | 30.497 | 137.4 | 89174.0 / 3.69 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.9 | 65.71 | 107.05 | 18.16 | 135.5 | 78700.0 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 158.9 | 63.45 | 107.12 | 17.386 | 138.7 | 73850.6 / 4.18 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.7 | 21.06 | 26.51 | 17.496 | 179.4 | 85667.3 / 3.18 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.9 | 22.43 | 60.15 | 13.299 | 195.2 | 79260.1 / 3.29 | - | - | - | - | - |
| `honk_ss_aead` | 91.7 | 45.04 | 59.09 | 29.899 | 137.3 | 85418.3 / 3.65 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 135.2 | 64.92 | 87.69 | 18.099 | 123.5 | 78913.9 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 131.6 | 61.3 | 79.88 | 18.204 | 120.3 | 75540.6 / 3.96 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.6 | 19.26 | 22.28 | 29.379 | 151.6 | 87268.3 / 3.3 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 22.7 | 20.68 | 58.83 | 19.517 | 183.1 | 80308.9 / 3.26 | - | - | - | - | - |
| `honk_ss_2022` | 101.5 | 45.8 | 72.12 | 32.844 | 138.5 | 87021.5 / 3.53 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.7 | 66.19 | 92.01 | 20.993 | 125.1 | 79322.3 / 3.7 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 146.2 | 62.48 | 80.31 | 20.814 | 126.1 | 74854.9 / 3.94 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.6 | 19.38 | 23.52 | 32.058 | 139.6 | 86833.9 / 3.39 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 24.1 | 20.68 | 58.06 | 19.026 | 184.8 | 79794.8 / 3.27 | - | - | - | - | - |
| `honk_snell_v6` | 102.1 | 45.72 | 64.9 | 23.178 | 148.2 | 65312.3 / 4.31 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 160.5 | 66.34 | 87.91 | 15.85 | 178.2 | 60690.7 / 5.16 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 131.3 | 62.43 | 77.13 | 15.595 | 178.8 | 58188.5 / 5.34 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.4 | 19.26 | 23.67 | 21.833 | 156.3 | 61418.4 / 4.51 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.4 | 20.69 | 58.04 | 14.607 | 182.0 | 57985.8 / 4.74 | - | - | - | - | - |
| `honk_hy2` | 91.4 | 47.19 | 82.58 | 6.413 | 119.0 | 76764.4 / 3.43 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 150.6 | 68.72 | 106.7 | 3.516 | 125.2 | 67818.9 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 136.4 | 64.92 | 98.69 | 3.588 | 129.5 | 65817.0 / 3.95 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.3 | 21.66 | 43.18 | 3.295 | 119.6 | 75259.3 / 3.27 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.7 | 22.78 | 78.86 | 2.965 | 130.1 | 67999.9 / 3.52 | - | - | - | - | - |
| `honk_trojan` | 101.9 | 47.92 | 59.71 | 28.706 | 136.9 | 87742.3 / 3.62 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 137.3 | 66.56 | 106.52 | 17.684 | 122.9 | 78686.4 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 133.9 | 63.27 | 101.81 | 17.382 | 125.1 | 74490.2 / 4.13 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.7 | 20.82 | 26.77 | 18.099 | 179.1 | 86956.0 / 3.3 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.9 | 22.26 | 59.7 | 13.492 | 195.2 | 80454.8 / 3.3 | - | - | - | - | - |
| `honk_vmess` | 97.4 | 46.96 | 61.82 | 20.213 | 140.8 | 82482.6 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 159.6 | 65.54 | 109.66 | 17.002 | 117.0 | 76536.3 / 3.96 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 131.1 | 62.97 | 96.05 | 16.779 | 122.2 | 73362.1 / 4.11 | - | - | - | - | - |
| `honk_anytls` | 104.7 | 47.14 | 70.2 | 24.619 | 157.7 | 87692.8 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 134.3 | 66.71 | 96.07 | 19.095 | 143.8 | 73409.0 / 4.23 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 133.3 | 63.54 | 86.15 | 18.694 | 146.2 | 69706.9 / 4.5 | - | - | - | - | - |
| `honk_tuic` | 99.7 | 47.08 | 86.2 | 5.544 | 106.2 | 80596.8 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 148.6 | 67.26 | 111.18 | 3.641 | 125.9 | 69729.8 / 3.73 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 146.5 | 65.09 | 103.57 | 3.631 | 127.1 | 67339.5 / 3.83 | - | - | - | - | - |
| `honk_naive` | 104.8 | 48.18 | 71.14 | 16.104 | 124.9 | 89660.4 / 2.76 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 107.3 | 47.49 | 57.54 | 15.732 | 159.0 | 86767.4 / 3.17 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 100.3 | 46.74 | 90.94 | 5.871 | 120.2 | 76661.7 / 3.31 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 133.47G / 189.1k / 47.5M | 69.31G / 124.4k / 115.5M | 66.98G / 115.3k / 85.7M | 65.50G / 125.5k / 19.6M | 54.99G / 123.4k / 47.9M |
| **VLESS+TLS** | 29.87G / 88.2k / 62.5M | 18.60G / 79.0k / 108.6M | 18.14G / 75.3k / 103.3M | 18.33G / 87.5k / 26.8M | 13.36G / 81.6k / 60.8M |
| **VLESS+Vision** | 30.50G / 89.2k / 61.1M | 18.16G / 78.7k / 107.0M | 17.39G / 73.9k / 107.1M | 17.50G / 85.7k / 26.5M | 13.30G / 79.3k / 60.1M |
| **SS AEAD** | 29.90G / 85.4k / 59.1M | 18.10G / 78.9k / 87.7M | 18.20G / 75.5k / 79.9M | 29.38G / 87.3k / 22.3M | 19.52G / 80.3k / 58.8M |
| **SS-2022** | 32.84G / 87.0k / 72.1M | 20.99G / 79.3k / 92.0M | 20.81G / 74.9k / 80.3M | 32.06G / 86.8k / 23.5M | 19.03G / 79.8k / 58.1M |
| **Snell v6** | 23.18G / 65.3k / 64.9M | 15.85G / 60.7k / 87.9M | 15.60G / 58.2k / 77.1M | 21.83G / 61.4k / 23.7M | 14.61G / 58.0k / 58.0M |
| **Hysteria2** | 6.41G / 76.8k / 82.6M | 3.52G / 67.8k / 106.7M | 3.59G / 65.8k / 98.7M | 3.29G / 75.3k / 43.2M | 2.96G / 68.0k / 78.9M |
| **Trojan+TLS** | 28.71G / 87.7k / 59.7M | 17.68G / 78.7k / 106.5M | 17.38G / 74.5k / 101.8M | 18.10G / 87.0k / 26.8M | 13.49G / 80.5k / 59.7M |
| **VMess** | 20.21G / 82.5k / 61.8M | 17.00G / 76.5k / 109.7M | 16.78G / 73.4k / 96.0M | - | - |
| **AnyTLS** | 24.62G / 87.7k / 70.2M | 19.09G / 73.4k / 96.1M | 18.69G / 69.7k / 86.2M | - | - |
| **TUIC** | 5.54G / 80.6k / 86.2M | 3.64G / 69.7k / 111.2M | 3.63G / 67.3k / 103.6M | - | - |
| **Naive** | 16.10G / 89.7k / 71.1M | - | - | - | - |
| **TrustTunnel H2** | 15.73G / 86.8k / 57.5M | - | - | - | - |
| **TrustTunnel H3** | 5.87G / 76.7k / 90.9M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +92.6% (honk better) | +52.0% (honk better) | -58.9% (honk better) |
| Direct (honk eBPF vs honk TUN) | +142.2% (honk better) | +48.9% (honk better) | -43.8% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +6.0% (honk better) | +7.5% (honk better) | +121.1% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -17.7% (sing-box better) | +10.1% (honk better) | -1.3% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +1.3% (honk better) | +11.8% (honk better) | -47.9% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +171.8% (honk better) | +63.2% (honk better) | -63.9% (honk better) |
| Direct (honk TUN vs concord TUN system) | +0.2% (honk better) | +2.9% (honk better) | +76.6% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +99.3% (honk better) | +63.9% (honk better) | -44.6% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +60.6% (honk better) | +11.6% (honk better) | -42.4% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +64.7% (honk better) | +17.1% (honk better) | -39.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +67.9% (honk better) | +13.3% (honk better) | -42.9% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +75.4% (honk better) | +20.7% (honk better) | -42.9% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +65.2% (honk better) | +8.2% (honk better) | -32.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +64.2% (honk better) | +13.1% (honk better) | -26.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +56.5% (honk better) | +9.7% (honk better) | -21.6% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +57.8% (honk better) | +16.3% (honk better) | -10.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +46.2% (honk better) | +7.6% (honk better) | -26.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +48.6% (honk better) | +12.2% (honk better) | -15.9% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +82.4% (honk better) | +13.2% (honk better) | -22.6% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +78.7% (honk better) | +16.6% (honk better) | -16.3% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +103.8% (honk better) | +50.6% (honk better) | +142.7% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +142.7% (honk better) | +53.2% (honk better) | -0.8% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +62.9% (honk better) | +0.8% (honk better) | +133.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +123.6% (honk better) | +8.0% (honk better) | +2.8% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +74.3% (honk better) | +4.1% (honk better) | +130.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +129.3% (honk better) | +12.5% (honk better) | +1.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +1.8% (honk better) | -2.1% (concord better) | +165.2% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +53.2% (honk better) | +6.4% (honk better) | +0.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +2.5% (honk better) | +0.2% (honk better) | +206.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +72.6% (honk better) | +9.1% (honk better) | +24.2% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +6.2% (honk better) | +6.3% (honk better) | +174.2% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +58.7% (honk better) | +12.6% (honk better) | +11.8% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +94.6% (honk better) | +2.0% (honk better) | +91.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +116.3% (honk better) | +12.9% (honk better) | +4.7% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 167
  bar [133.468, 55.117, 67.823, 69.414, 69.312, 66.985, 20.28, 65.503, 54.991, 29.871, 18.6, 18.138, 18.332, 13.359, 30.497, 18.16, 17.386, 17.496, 13.299, 29.899, 18.099, 18.204, 29.379, 19.517, 32.844, 20.993, 20.814, 32.058, 19.026, 23.178, 15.85, 15.595, 21.833, 14.607, 6.413, 3.516, 3.588, 3.295, 2.965, 28.706, 17.684, 17.382, 18.099, 13.492, 20.213, 17.002, 16.779, 24.619, 19.095, 18.694, 5.544, 3.641, 3.631, 16.104, 15.732, 5.871]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 292
  bar [47.5, 84.56, 44.63, 43.27, 115.53, 85.71, 234.24, 19.57, 47.88, 62.52, 108.61, 103.26, 26.76, 60.8, 61.12, 107.05, 107.12, 26.51, 60.15, 59.09, 87.69, 79.88, 22.28, 58.83, 72.12, 92.01, 80.31, 23.52, 58.06, 64.9, 87.91, 77.13, 23.67, 58.04, 82.58, 106.7, 98.69, 43.18, 78.86, 59.71, 106.52, 101.81, 26.77, 59.7, 61.82, 109.66, 96.05, 70.2, 96.07, 86.15, 86.2, 111.18, 103.57, 71.14, 57.54, 90.94]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 226877
  bar [189064.3, 126939.6, 128881.2, 134929.7, 124389.5, 115325.9, 77774.0, 125513.5, 123394.6, 88173.2, 79016.0, 75287.5, 87483.8, 81616.4, 89174.0, 78700.0, 73850.6, 85667.3, 79260.1, 85418.3, 78913.9, 75540.6, 87268.3, 80308.9, 87021.5, 79322.3, 74854.9, 86833.9, 79794.8, 65312.3, 60690.7, 58188.5, 61418.4, 57985.8, 76764.4, 67818.9, 65817.0, 75259.3, 67999.9, 87742.3, 78686.4, 74490.2, 86956.0, 80454.8, 82482.6, 76536.3, 73362.1, 87692.8, 73409.0, 69706.9, 80596.8, 69729.8, 67339.5, 89660.4, 86767.4, 76661.7]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 41142 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6, `ns_proxy.Tcp.RetransSegs` 131 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 946, `ns_proxy.Tcp.RetransSegs` 43345 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 47 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8617, `ns_proxy.Tcp.RetransSegs` 53264, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2122, `ns_proxy.Tcp.RetransSegs` 18 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 34551, `ns_proxy.Tcp.RetransSegs` 5097 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1186 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 22479, `ns_proxy.Tcp.RetransSegs` 17385, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 495 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2824 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1119 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1045, `ns_proxy.Tcp.RetransSegs` 22814 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 482 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 421, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6011, `ns_proxy.Tcp.RetransSegs` 751, `ns_upstream.Tcp.RetransSegs` 56 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 359 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7265, `ns_proxy.Tcp.RetransSegs` 1037, `ns_upstream.Tcp.RetransSegs` 6606, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 402 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3718, `ns_proxy.Tcp.RetransSegs` 2092, `ns_upstream.Tcp.RetransSegs` 6382 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3944, `ns_proxy.Tcp.RetransSegs` 154, `ns_upstream.Tcp.RetransSegs` 22 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 691 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3042, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 56 |
| `honk_vless_vision` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5920, `ns_proxy.Tcp.RetransSegs` 1223, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 416 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7617, `ns_proxy.Tcp.RetransSegs` 1300, `ns_upstream.Tcp.RetransSegs` 6512 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 302 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2537, `ns_proxy.Tcp.RetransSegs` 2762, `ns_upstream.Tcp.RetransSegs` 6166, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2536, `ns_proxy.Tcp.RetransSegs` 141, `ns_upstream.Tcp.RetransSegs` 105 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3443, `ns_proxy.Tcp.RetransSegs` 55, `ns_upstream.Tcp.RetransSegs` 93 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 34 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5834, `ns_proxy.Tcp.RetransSegs` 1279, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 245 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3416, `ns_proxy.Tcp.RetransSegs` 991, `ns_upstream.Tcp.RetransSegs` 6668 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 248 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1945, `ns_proxy.Tcp.RetransSegs` 947, `ns_upstream.Tcp.RetransSegs` 5224 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 57 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4605, `ns_proxy.Tcp.RetransSegs` 507, `ns_upstream.Tcp.RetransSegs` 27 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 58 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7299, `ns_proxy.Tcp.RetransSegs` 43, `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6226, `ns_proxy.Tcp.RetransSegs` 956, `ns_upstream.Tcp.RetransSegs` 15 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 134 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6428, `ns_proxy.Tcp.RetransSegs` 1579, `ns_upstream.Tcp.RetransSegs` 4555, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 181 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3184, `ns_proxy.Tcp.RetransSegs` 2514, `ns_upstream.Tcp.RetransSegs` 5614 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6441, `ns_proxy.Tcp.RetransSegs` 1145, `ns_upstream.Tcp.RetransSegs` 77 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4479, `ns_proxy.Tcp.RetransSegs` 84, `ns_upstream.Tcp.RetransSegs` 54 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4172, `ns_proxy.Tcp.RetransSegs` 790, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5791, `ns_proxy.Tcp.RetransSegs` 264, `ns_upstream.Tcp.RetransSegs` 37 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3437, `ns_proxy.Tcp.RetransSegs` 262, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5854, `ns_proxy.Tcp.RetransSegs` 690, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3383, `ns_proxy.Tcp.RetransSegs` 128, `ns_upstream.Tcp.RetransSegs` 44 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 900, `ns_upstream.Tcp.RetransSegs` 27 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4784 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 428, `ns_upstream.Tcp.RetransSegs` 21 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1609 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 299, `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 12 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5593, `ns_proxy.Tcp.RetransSegs` 1161, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 21 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6929, `ns_proxy.Tcp.RetransSegs` 1919, `ns_upstream.Tcp.RetransSegs` 4690, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 500 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3784, `ns_proxy.Tcp.RetransSegs` 1190, `ns_upstream.Tcp.RetransSegs` 4658, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3620, `ns_proxy.Tcp.RetransSegs` 202, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4079, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 50 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 59 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3093, `ns_proxy.Tcp.RetransSegs` 458, `ns_upstream.Tcp.RetransSegs` 200, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 294 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7200, `ns_proxy.Tcp.RetransSegs` 1168, `ns_upstream.Tcp.RetransSegs` 7727, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 365 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3756, `ns_proxy.Tcp.RetransSegs` 1275, `ns_upstream.Tcp.RetransSegs` 7706 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5755, `ns_proxy.Tcp.RetransSegs` 1141, `ns_upstream.Tcp.RetransSegs` 17 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 21, `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7056, `ns_proxy.Tcp.RetransSegs` 2704, `ns_upstream.Tcp.RetransSegs` 408 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3085, `ns_proxy.Tcp.RetransSegs` 1209, `ns_upstream.Tcp.RetransSegs` 329 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 115, `ns_upstream.Tcp.RetransSegs` 690 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3894 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 191 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 330 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 256 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4, `ns_upstream.Tcp.RetransSegs` 116 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 389, `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1170 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3750 |
