> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `46.64 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 100.9 | 41.12 | 51.03 | 126.587 | 0.1 | 186077.8 / 2.92 | 30805.2 | 399679.8 / 0.104 | 0.2 | 91709.7 (0.848) | 41.8 |
| `honk_tun_direct` | 37.0 | 39.25 | 84.35 | 49.97 | 158.5 | 121912.1 / 3.4 | 29482.7 | 139528.3 / 0.338 | 106.2 | 65770.4 (1.088) | 52.32 |
| `honk_tun_redirect_direct` | 66.4 | 39.55 | 43.3 | 62.648 | 77.2 | 122290.9 / 2.51 | 22522.3 | 134452.0 / 0.376 | 107.2 | 78478.0 (0.498) | 43.28 |
| `honk_tproxy_direct` | 38.1 | 35.54 | 41.34 | 62.876 | 75.6 | 130052.9 / 2.36 | 23205.0 | 138700.8 / 0.333 | 88.9 | 73170.9 (0.682) | 40.9 |
| `singbox_ebpf_socket_assign_direct` | 134.2 | 65.68 | 117.02 | 63.303 | 82.4 | 118979.1 / 2.93 | 7836.6 | 77848.4 / 0.908 | 158.5 | 36294.1 (1.094) | 105.25 |
| `singbox_tun_go_direct` | 190.1 | 61.65 | 86.16 | 61.299 | 87.8 | 112095.3 / 3.09 | 6206.1 | 93193.2 / 0.766 | 56.4 | 35868.5 (0.818) | 86.16 |
| `singbox_tun_go_pure_direct` | 50.5 | 61.23 | 235.05 | 19.454 | 101.3 | 75697.9 / 2.5 | 8570.5 | 107313.2 / 0.295 | 56.1 | 66395.5 (0.834) | 88.7 |
| `concord_tproxy_direct` | 22.7 | 17.6 | 27.52 | 62.779 | 76.1 | 123187.9 / 2.53 | 11371.7 | 137414.1 / 0.325 | 103.5 | 71298.9 (0.584) | 19.62 |
| `concord_tun_system_direct` | 23.7 | 18.87 | 48.02 | 50.181 | 158.8 | 121221.7 / 3.55 | 20244.7 | 137746.2 / 0.389 | 105.8 | 69066.9 (0.649) | 24.77 |
| `honk_vless_tls` | 94.2 | 46.39 | 59.71 | 30.219 | 137.5 | 88437.8 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 149.1 | 66.3 | 110.03 | 18.482 | 122.6 | 78081.6 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 134.6 | 62.66 | 105.93 | 17.48 | 122.8 | 73232.7 / 4.29 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.0 | 20.95 | 27.36 | 18.219 | 179.4 | 85994.6 / 3.34 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.4 | 22.27 | 59.48 | 13.174 | 194.4 | 79954.1 / 3.3 | - | - | - | - | - |
| `honk_vless_vision` | 98.1 | 46.61 | 59.95 | 29.704 | 135.7 | 87375.5 / 3.41 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.0 | 66.36 | 111.49 | 17.311 | 135.0 | 76242.9 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.9 | 62.97 | 99.38 | 16.487 | 138.9 | 72975.1 / 4.22 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.3 | 20.79 | 26.7 | 17.893 | 178.3 | 84425.5 / 3.29 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.5 | 22.52 | 60.23 | 13.218 | 194.0 | 78294.8 / 3.34 | - | - | - | - | - |
| `honk_ss_aead` | 116.7 | 44.13 | 56.58 | 29.433 | 137.6 | 85295.5 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 147.9 | 65.29 | 88.34 | 17.666 | 122.9 | 77912.4 / 3.81 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.8 | 62.13 | 81.08 | 17.734 | 121.8 | 74261.7 / 4.02 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.3 | 19.23 | 22.25 | 27.321 | 149.8 | 84892.8 / 3.35 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.4 | 20.77 | 58.46 | 18.136 | 183.4 | 78370.1 / 3.31 | - | - | - | - | - |
| `honk_ss_2022` | 93.6 | 43.4 | 66.8 | 29.159 | 136.2 | 85043.4 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.5 | 65.21 | 88.98 | 20.068 | 124.2 | 77615.1 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 131.4 | 61.38 | 79.55 | 19.263 | 126.8 | 73036.2 / 4.1 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.0 | 18.91 | 22.98 | 29.641 | 139.4 | 85054.3 / 3.37 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.1 | 20.81 | 58.2 | 17.041 | 183.8 | 78549.0 / 3.3 | - | - | - | - | - |
| `honk_snell_v6` | 98.5 | 43.77 | 58.94 | 21.413 | 146.2 | 64184.1 / 4.17 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 150.6 | 65.81 | 86.57 | 15.219 | 177.7 | 59481.1 / 5.11 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 134.3 | 63.2 | 77.61 | 14.902 | 176.6 | 57143.8 / 5.38 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.7 | 19.35 | 23.76 | 20.926 | 155.0 | 61125.7 / 4.57 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 24.2 | 20.52 | 57.95 | 14.309 | 181.7 | 57663.4 / 4.73 | - | - | - | - | - |
| `honk_hy2` | 95.1 | 46.16 | 84.02 | 6.419 | 118.3 | 76590.1 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 149.2 | 68.67 | 110.74 | 3.473 | 126.4 | 67484.0 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 135.1 | 65.57 | 103.28 | 3.482 | 127.9 | 66406.1 / 3.87 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.9 | 22.17 | 43.62 | 3.637 | 118.5 | 75845.6 / 3.24 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.2 | 23.34 | 79.39 | 3.361 | 130.0 | 67584.6 / 3.51 | - | - | - | - | - |
| `honk_trojan` | 100.8 | 45.91 | 58.38 | 30.241 | 135.6 | 88401.5 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 132.8 | 65.9 | 111.34 | 19.059 | 124.5 | 79082.4 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 132.1 | 63.49 | 105.91 | 18.309 | 125.9 | 74147.5 / 4.22 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.3 | 20.89 | 26.84 | 18.066 | 179.6 | 86172.4 / 3.24 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.7 | 22.07 | 59.36 | 14.018 | 194.1 | 80128.2 / 3.27 | - | - | - | - | - |
| `honk_vmess` | 102.2 | 44.27 | 57.52 | 20.289 | 144.7 | 81922.0 / 3.25 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.5 | 65.04 | 110.75 | 16.511 | 117.7 | 75466.9 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.3 | 62.25 | 94.02 | 16.056 | 120.3 | 71503.3 / 4.25 | - | - | - | - | - |
| `honk_anytls` | 96.3 | 46.97 | 70.25 | 21.687 | 160.0 | 86200.1 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 135.6 | 66.34 | 93.65 | 18.21 | 144.1 | 71169.0 / 4.35 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 122.1 | 63.15 | 83.84 | 17.922 | 145.8 | 68412.3 / 4.56 | - | - | - | - | - |
| `honk_tuic` | 92.7 | 45.16 | 84.07 | 5.671 | 112.1 | 79134.6 / 3.17 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 162.3 | 67.95 | 111.96 | 3.616 | 127.6 | 68363.6 / 3.77 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.8 | 64.96 | 101.5 | 3.567 | 129.3 | 65589.8 / 3.95 | - | - | - | - | - |
| `honk_naive` | 99.5 | 47.98 | 66.38 | 15.342 | 125.0 | 88267.6 / 2.7 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 104.9 | 45.82 | 59.23 | 14.805 | 158.1 | 84905.2 / 3.14 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 105.1 | 46.04 | 87.87 | 3.779 | 67.8 | 76291.2 / 3.22 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 126.59G / 186.1k / 51.0M | 63.30G / 119.0k / 117.0M | 61.30G / 112.1k / 86.2M | 62.78G / 123.2k / 27.5M | 50.18G / 121.2k / 48.0M |
| **VLESS+TLS** | 30.22G / 88.4k / 59.7M | 18.48G / 78.1k / 110.0M | 17.48G / 73.2k / 105.9M | 18.22G / 86.0k / 27.4M | 13.17G / 80.0k / 59.5M |
| **VLESS+Vision** | 29.70G / 87.4k / 60.0M | 17.31G / 76.2k / 111.5M | 16.49G / 73.0k / 99.4M | 17.89G / 84.4k / 26.7M | 13.22G / 78.3k / 60.2M |
| **SS AEAD** | 29.43G / 85.3k / 56.6M | 17.67G / 77.9k / 88.3M | 17.73G / 74.3k / 81.1M | 27.32G / 84.9k / 22.2M | 18.14G / 78.4k / 58.5M |
| **SS-2022** | 29.16G / 85.0k / 66.8M | 20.07G / 77.6k / 89.0M | 19.26G / 73.0k / 79.5M | 29.64G / 85.1k / 23.0M | 17.04G / 78.5k / 58.2M |
| **Snell v6** | 21.41G / 64.2k / 58.9M | 15.22G / 59.5k / 86.6M | 14.90G / 57.1k / 77.6M | 20.93G / 61.1k / 23.8M | 14.31G / 57.7k / 58.0M |
| **Hysteria2** | 6.42G / 76.6k / 84.0M | 3.47G / 67.5k / 110.7M | 3.48G / 66.4k / 103.3M | 3.64G / 75.8k / 43.6M | 3.36G / 67.6k / 79.4M |
| **Trojan+TLS** | 30.24G / 88.4k / 58.4M | 19.06G / 79.1k / 111.3M | 18.31G / 74.1k / 105.9M | 18.07G / 86.2k / 26.8M | 14.02G / 80.1k / 59.4M |
| **VMess** | 20.29G / 81.9k / 57.5M | 16.51G / 75.5k / 110.8M | 16.06G / 71.5k / 94.0M | - | - |
| **AnyTLS** | 21.69G / 86.2k / 70.2M | 18.21G / 71.2k / 93.7M | 17.92G / 68.4k / 83.8M | - | - |
| **TUIC** | 5.67G / 79.1k / 84.1M | 3.62G / 68.4k / 112.0M | 3.57G / 65.6k / 101.5M | - | - |
| **Naive** | 15.34G / 88.3k / 66.4M | - | - | - | - |
| **TrustTunnel H2** | 14.80G / 84.9k / 59.2M | - | - | - | - |
| **TrustTunnel H3** | 3.78G / 76.3k / 87.9M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +100.0% (honk better) | +56.4% (honk better) | -56.4% (honk better) |
| Direct (honk eBPF vs honk TUN) | +153.3% (honk better) | +52.6% (honk better) | -39.5% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +0.2% (honk better) | +5.6% (honk better) | +50.2% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -18.5% (sing-box better) | +8.8% (honk better) | -2.1% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +2.2% (honk better) | +9.1% (honk better) | -49.7% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +156.9% (honk better) | +61.1% (honk better) | -64.1% (honk better) |
| Direct (honk TUN vs concord TUN system) | -0.4% (concord better) | +0.6% (honk better) | +75.7% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +106.5% (honk better) | +66.0% (honk better) | -40.8% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +63.5% (honk better) | +13.3% (honk better) | -45.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +72.9% (honk better) | +20.8% (honk better) | -43.6% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +71.6% (honk better) | +14.6% (honk better) | -46.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +80.2% (honk better) | +19.7% (honk better) | -39.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +66.6% (honk better) | +9.5% (honk better) | -36.0% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +66.0% (honk better) | +14.9% (honk better) | -30.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +45.3% (honk better) | +9.6% (honk better) | -24.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +51.4% (honk better) | +16.4% (honk better) | -16.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +40.7% (honk better) | +7.9% (honk better) | -31.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +43.7% (honk better) | +12.3% (honk better) | -24.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +84.8% (honk better) | +13.5% (honk better) | -24.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +84.3% (honk better) | +15.3% (honk better) | -18.6% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +101.6% (honk better) | +51.1% (honk better) | +85.4% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +152.3% (honk better) | +53.5% (honk better) | +6.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +65.9% (honk better) | +2.8% (honk better) | +118.2% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +129.4% (honk better) | +10.6% (honk better) | +0.4% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +66.0% (honk better) | +3.5% (honk better) | +124.5% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +124.7% (honk better) | +11.6% (honk better) | -0.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +7.7% (honk better) | +0.5% (honk better) | +154.3% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +62.3% (honk better) | +8.8% (honk better) | -3.2% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -1.6% (concord better) | -0.0% (concord better) | +190.7% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +71.1% (honk better) | +8.3% (honk better) | +14.8% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +2.3% (honk better) | +5.0% (honk better) | +148.1% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +49.6% (honk better) | +11.3% (honk better) | +1.7% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +76.5% (honk better) | +1.0% (honk better) | +92.6% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +91.0% (honk better) | +13.3% (honk better) | +5.8% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 159
  bar [126.587, 49.97, 62.648, 62.876, 63.303, 61.299, 19.454, 62.779, 50.181, 30.219, 18.482, 17.48, 18.219, 13.174, 29.704, 17.311, 16.487, 17.893, 13.218, 29.433, 17.666, 17.734, 27.321, 18.136, 29.159, 20.068, 19.263, 29.641, 17.041, 21.413, 15.219, 14.902, 20.926, 14.309, 6.419, 3.473, 3.482, 3.637, 3.361, 30.241, 19.059, 18.309, 18.066, 14.018, 20.289, 16.511, 16.056, 21.687, 18.21, 17.922, 5.671, 3.616, 3.567, 15.342, 14.805, 3.779]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [51.03, 84.35, 43.3, 41.34, 117.02, 86.16, 235.05, 27.52, 48.02, 59.71, 110.03, 105.93, 27.36, 59.48, 59.95, 111.49, 99.38, 26.7, 60.23, 56.58, 88.34, 81.08, 22.25, 58.46, 66.8, 88.98, 79.55, 22.98, 58.2, 58.94, 86.57, 77.61, 23.76, 57.95, 84.02, 110.74, 103.28, 43.62, 79.39, 58.38, 111.34, 105.91, 26.84, 59.36, 57.52, 110.75, 94.02, 70.25, 93.65, 83.84, 84.07, 111.96, 101.5, 66.38, 59.23, 87.87]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 223293
  bar [186077.8, 121912.1, 122290.9, 130052.9, 118979.1, 112095.3, 75697.9, 123187.9, 121221.7, 88437.8, 78081.6, 73232.7, 85994.6, 79954.1, 87375.5, 76242.9, 72975.1, 84425.5, 78294.8, 85295.5, 77912.4, 74261.7, 84892.8, 78370.1, 85043.4, 77615.1, 73036.2, 85054.3, 78549.0, 64184.1, 59481.1, 57143.8, 61125.7, 57663.4, 76590.1, 67484.0, 66406.1, 75845.6, 67584.6, 88401.5, 79082.4, 74147.5, 86172.4, 80128.2, 81922.0, 75466.9, 71503.3, 86200.1, 71169.0, 68412.3, 79134.6, 68363.6, 65589.8, 88267.6, 84905.2, 76291.2]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 68 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 6 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1125, `ns_proxy.Tcp.RetransSegs` 34876, `ns_upstream.TcpExt.PruneCalled` 1 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 47, `ns_proxy.Tcp.RetransSegs` 1059 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1100, `ns_proxy.Tcp.RetransSegs` 26517, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3198 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 18338, `ns_proxy.Tcp.RetransSegs` 5616 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 261 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 993, `ns_proxy.Tcp.RetransSegs` 6555, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 180 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5041 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1566 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 982, `ns_proxy.Tcp.RetransSegs` 21697, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2670 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 408, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5832, `ns_proxy.Tcp.RetransSegs` 1239, `ns_upstream.Tcp.RetransSegs` 46 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 176, `ns_upstream.TcpExt.PruneCalled` 33 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6888, `ns_proxy.Tcp.RetransSegs` 1079, `ns_upstream.Tcp.RetransSegs` 6764 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 54, `ns_upstream.TcpExt.PruneCalled` 85 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3081, `ns_proxy.Tcp.RetransSegs` 1418, `ns_upstream.Tcp.RetransSegs` 7079, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 18 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4169, `ns_proxy.Tcp.RetransSegs` 127, `ns_upstream.Tcp.RetransSegs` 63 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2669, `ns_proxy.Tcp.RetransSegs` 74, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 102 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5919, `ns_proxy.Tcp.RetransSegs` 1277, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 332 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7083, `ns_proxy.Tcp.RetransSegs` 1282, `ns_upstream.Tcp.RetransSegs` 3027 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 371 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2617, `ns_proxy.Tcp.RetransSegs` 1732, `ns_upstream.Tcp.RetransSegs` 4910 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3284, `ns_proxy.Tcp.RetransSegs` 208, `ns_upstream.Tcp.RetransSegs` 27 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4330, `ns_proxy.Tcp.RetransSegs` 83, `ns_upstream.Tcp.RetransSegs` 73 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 39 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5538, `ns_proxy.Tcp.RetransSegs` 1286, `ns_upstream.Tcp.RetransSegs` 36 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 192 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3423, `ns_proxy.Tcp.RetransSegs` 1672, `ns_upstream.Tcp.RetransSegs` 5791, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 338 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1910, `ns_proxy.Tcp.RetransSegs` 1461, `ns_upstream.Tcp.RetransSegs` 6653 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 24 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4168, `ns_proxy.Tcp.RetransSegs` 705, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1411, `ns_upstream.Tcp.RetransSegs` 78 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8080, `ns_proxy.Tcp.RetransSegs` 61, `ns_upstream.Tcp.RetransSegs` 58 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5892, `ns_proxy.Tcp.RetransSegs` 1281, `ns_upstream.Tcp.RetransSegs` 46 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 306 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5845, `ns_proxy.Tcp.RetransSegs` 3367, `ns_upstream.Tcp.RetransSegs` 4101, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 190 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3411, `ns_proxy.Tcp.RetransSegs` 3707, `ns_upstream.Tcp.RetransSegs` 2634, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6387, `ns_proxy.Tcp.RetransSegs` 1452, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4358, `ns_proxy.Tcp.RetransSegs` 97, `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3815, `ns_proxy.Tcp.RetransSegs` 788, `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6224, `ns_proxy.Tcp.RetransSegs` 340, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3586, `ns_proxy.Tcp.RetransSegs` 248, `ns_upstream.Tcp.RetransSegs` 33 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 11 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4984, `ns_proxy.Tcp.RetransSegs` 690, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2609, `ns_proxy.Tcp.RetransSegs` 139, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 872, `ns_upstream.Tcp.RetransSegs` 30 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4054 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 27 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 493, `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1608 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 419, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6111, `ns_proxy.Tcp.RetransSegs` 1731, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 435 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6904, `ns_proxy.Tcp.RetransSegs` 2349, `ns_upstream.Tcp.RetransSegs` 7012, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 736 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3205, `ns_proxy.Tcp.RetransSegs` 1666, `ns_upstream.Tcp.RetransSegs` 6119, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2913, `ns_proxy.Tcp.RetransSegs` 158, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1051 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6217, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 21 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 344 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2981, `ns_proxy.Tcp.RetransSegs` 405, `ns_upstream.Tcp.RetransSegs` 645, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 374 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6851, `ns_proxy.Tcp.RetransSegs` 1060, `ns_upstream.Tcp.RetransSegs` 7836, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 314 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3546, `ns_proxy.Tcp.RetransSegs` 1979, `ns_upstream.Tcp.RetransSegs` 6947 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5547, `ns_proxy.Tcp.RetransSegs` 1184, `ns_upstream.Tcp.RetransSegs` 24 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7587, `ns_proxy.Tcp.RetransSegs` 1427, `ns_upstream.Tcp.RetransSegs` 378 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2949, `ns_proxy.Tcp.RetransSegs` 2077, `ns_upstream.Tcp.RetransSegs` 655 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 953, `ns_upstream.Tcp.RetransSegs` 676 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3838 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 279 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 68 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 307, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1225, `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2857 |
