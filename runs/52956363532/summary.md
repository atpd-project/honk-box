> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `45.20 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 99.2 | 41.72 | 53.1 | 132.246 | 0.3 | 185906.7 / 2.69 | 26682.8 | 362658.6 / 0.122 | 0.3 | 92285.6 (0.804) | 42.25 |
| `honk_tun_direct` | 37.4 | 38.92 | 84.04 | 54.225 | 157.3 | 123704.1 / 3.3 | 29895.1 | 143316.8 / 0.336 | 106.7 | 67343.3 (1.011) | 49.39 |
| `honk_tun_redirect_direct` | 63.8 | 39.54 | 43.05 | 65.793 | 74.4 | 126972.3 / 2.46 | 22358.6 | 138383.3 / 0.373 | 104.6 | 80470.3 (0.491) | 42.74 |
| `honk_tproxy_direct` | 36.9 | 35.07 | 41.39 | 64.959 | 73.2 | 131299.4 / 2.34 | 23168.5 | 141400.9 / 0.311 | 88.3 | 74527.3 (0.651) | 37.57 |
| `singbox_ebpf_socket_assign_direct` | 147.9 | 65.76 | 114.57 | 66.19 | 80.6 | 120815.9 / 2.85 | 7902.2 | 78910.2 / 0.889 | 157.6 | 37098.8 (1.082) | 104.16 |
| `singbox_tun_go_direct` | 175.4 | 62.38 | 89.66 | 63.527 | 86.3 | 112146.4 / 3.06 | 6487.0 | 93906.8 / 0.323 | 56.8 | 35990.9 (0.805) | 89.66 |
| `singbox_tun_go_pure_direct` | 51.7 | 62.33 | 236.55 | 19.47 | 101.2 | 75392.0 / 2.51 | 8692.3 | 108690.0 / 0.282 | 56.0 | 67151.2 (0.828) | 90.36 |
| `concord_tproxy_direct` | 22.7 | 17.55 | 27.62 | 62.171 | 75.1 | 122522.7 / 2.45 | 11445.2 | 136044.8 / 0.329 | 100.4 | 71370.1 (0.605) | 19.72 |
| `concord_tun_system_direct` | 23.5 | 19.03 | 48.16 | 53.48 | 157.6 | 121114.4 / 3.48 | 20328.0 | 136421.4 / 0.391 | 104.5 | 67651.2 (0.681) | 24.88 |
| `honk_vless_tls` | 100.4 | 46.95 | 61.14 | 28.548 | 136.6 | 86953.9 / 3.63 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 135.7 | 65.9 | 112.68 | 17.776 | 123.7 | 77070.2 / 4.11 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 133.5 | 62.68 | 99.36 | 17.537 | 124.3 | 73974.3 / 4.13 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 25.3 | 20.75 | 26.83 | 18.288 | 179.7 | 85920.5 / 3.23 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.9 | 22.52 | 61.17 | 13.101 | 194.8 | 80422.5 / 3.22 | - | - | - | - | - |
| `honk_vless_vision` | 108.5 | 46.8 | 60.89 | 29.124 | 135.4 | 87879.3 / 3.7 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.1 | 66.74 | 117.44 | 17.61 | 135.3 | 77360.7 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.0 | 62.9 | 100.3 | 17.208 | 139.4 | 73546.8 / 4.2 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.7 | 20.86 | 26.52 | 18.32 | 179.6 | 85180.9 / 3.22 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.2 | 22.35 | 59.91 | 13.399 | 194.7 | 78897.9 / 3.32 | - | - | - | - | - |
| `honk_ss_aead` | 90.5 | 44.54 | 58.43 | 28.516 | 138.2 | 84607.4 / 3.57 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 147.4 | 65.55 | 89.36 | 17.329 | 124.8 | 77533.1 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 135.4 | 62.22 | 79.73 | 16.819 | 122.7 | 73400.1 / 4.1 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.4 | 19.28 | 22.49 | 27.6 | 149.7 | 85083.2 / 3.36 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 24.3 | 20.63 | 58.1 | 18.022 | 183.3 | 79356.9 / 3.26 | - | - | - | - | - |
| `honk_ss_2022` | 108.9 | 44.59 | 71.28 | 30.39 | 137.4 | 84765.0 / 3.51 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.1 | 65.02 | 90.16 | 19.728 | 124.5 | 77352.6 / 3.82 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 133.0 | 62.95 | 79.98 | 19.419 | 126.6 | 73100.1 / 4.06 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.5 | 19.2 | 23.18 | 29.359 | 139.0 | 84963.6 / 3.29 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.5 | 20.61 | 58.2 | 18.206 | 184.3 | 78760.5 / 3.32 | - | - | - | - | - |
| `honk_snell_v6` | 116.2 | 43.73 | 61.28 | 21.928 | 147.0 | 64216.6 / 4.38 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 135.9 | 65.84 | 87.05 | 15.552 | 178.5 | 59642.1 / 5.22 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 145.9 | 62.7 | 78.63 | 15.281 | 177.7 | 57291.8 / 5.35 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.2 | 19.36 | 23.77 | 20.795 | 155.3 | 60203.9 / 4.6 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.9 | 20.81 | 57.89 | 13.965 | 182.0 | 56837.1 / 4.83 | - | - | - | - | - |
| `honk_hy2` | 99.4 | 46.81 | 82.66 | 6.055 | 119.0 | 75419.1 / 3.53 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 150.2 | 68.29 | 114.87 | 3.558 | 125.8 | 67085.3 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 124.1 | 65.52 | 100.03 | 3.515 | 128.3 | 64821.4 / 4.06 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.1 | 22.11 | 43.86 | 3.38 | 118.4 | 73557.1 / 3.51 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.6 | 23.27 | 79.49 | 3.05 | 128.8 | 62555.3 / 4.02 | - | - | - | - | - |
| `honk_trojan` | 104.7 | 46.82 | 61.05 | 27.739 | 136.5 | 85016.4 / 4.11 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 139.3 | 66.72 | 105.89 | 18.741 | 124.0 | 78547.0 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 133.3 | 63.6 | 102.77 | 18.371 | 125.6 | 74499.0 / 4.17 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.4 | 21.11 | 27.11 | 18.913 | 181.0 | 87232.0 / 3.21 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.9 | 22.11 | 59.48 | 13.679 | 194.4 | 80051.7 / 3.29 | - | - | - | - | - |
| `honk_vmess` | 101.4 | 45.24 | 63.51 | 20.29 | 143.4 | 81812.0 / 3.48 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 147.3 | 65.95 | 106.33 | 16.772 | 117.2 | 75544.2 / 4.03 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 146.1 | 61.92 | 96.23 | 16.691 | 120.4 | 72571.6 / 4.15 | - | - | - | - | - |
| `honk_anytls` | 101.7 | 46.73 | 69.47 | 22.782 | 160.1 | 85995.1 / 3.44 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.5 | 66.42 | 95.16 | 18.828 | 142.9 | 72625.9 / 4.22 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 134.2 | 64.05 | 86.12 | 17.928 | 146.3 | 68428.7 / 4.54 | - | - | - | - | - |
| `honk_tuic` | 104.0 | 49.65 | 87.61 | 5.365 | 111.7 | 78419.4 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 150.3 | 67.65 | 113.53 | 3.513 | 126.5 | 67243.0 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.4 | 65.28 | 98.85 | 3.49 | 126.5 | 65458.6 / 3.96 | - | - | - | - | - |
| `honk_naive` | 119.5 | 47.19 | 66.24 | 15.184 | 125.8 | 87369.8 / 2.88 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 103.5 | 46.25 | 56.27 | 14.989 | 158.8 | 85179.2 / 3.26 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 96.8 | 46.0 | 96.38 | 5.468 | 119.8 | 75020.4 / 3.41 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.25G / 185.9k / 53.1M | 66.19G / 120.8k / 114.6M | 63.53G / 112.1k / 89.7M | 62.17G / 122.5k / 27.6M | 53.48G / 121.1k / 48.2M |
| **VLESS+TLS** | 28.55G / 87.0k / 61.1M | 17.78G / 77.1k / 112.7M | 17.54G / 74.0k / 99.4M | 18.29G / 85.9k / 26.8M | 13.10G / 80.4k / 61.2M |
| **VLESS+Vision** | 29.12G / 87.9k / 60.9M | 17.61G / 77.4k / 117.4M | 17.21G / 73.5k / 100.3M | 18.32G / 85.2k / 26.5M | 13.40G / 78.9k / 59.9M |
| **SS AEAD** | 28.52G / 84.6k / 58.4M | 17.33G / 77.5k / 89.4M | 16.82G / 73.4k / 79.7M | 27.60G / 85.1k / 22.5M | 18.02G / 79.4k / 58.1M |
| **SS-2022** | 30.39G / 84.8k / 71.3M | 19.73G / 77.4k / 90.2M | 19.42G / 73.1k / 80.0M | 29.36G / 85.0k / 23.2M | 18.21G / 78.8k / 58.2M |
| **Snell v6** | 21.93G / 64.2k / 61.3M | 15.55G / 59.6k / 87.0M | 15.28G / 57.3k / 78.6M | 20.80G / 60.2k / 23.8M | 13.96G / 56.8k / 57.9M |
| **Hysteria2** | 6.05G / 75.4k / 82.7M | 3.56G / 67.1k / 114.9M | 3.52G / 64.8k / 100.0M | 3.38G / 73.6k / 43.9M | 3.05G / 62.6k / 79.5M |
| **Trojan+TLS** | 27.74G / 85.0k / 61.0M | 18.74G / 78.5k / 105.9M | 18.37G / 74.5k / 102.8M | 18.91G / 87.2k / 27.1M | 13.68G / 80.1k / 59.5M |
| **VMess** | 20.29G / 81.8k / 63.5M | 16.77G / 75.5k / 106.3M | 16.69G / 72.6k / 96.2M | - | - |
| **AnyTLS** | 22.78G / 86.0k / 69.5M | 18.83G / 72.6k / 95.2M | 17.93G / 68.4k / 86.1M | - | - |
| **TUIC** | 5.37G / 78.4k / 87.6M | 3.51G / 67.2k / 113.5M | 3.49G / 65.5k / 98.8M | - | - |
| **Naive** | 15.18G / 87.4k / 66.2M | - | - | - | - |
| **TrustTunnel H2** | 14.99G / 85.2k / 56.3M | - | - | - | - |
| **TrustTunnel H3** | 5.47G / 75.0k / 96.4M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +99.8% (honk better) | +53.9% (honk better) | -53.7% (honk better) |
| Direct (honk eBPF vs honk TUN) | +143.9% (honk better) | +50.3% (honk better) | -36.8% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +4.5% (honk better) | +7.2% (honk better) | +49.9% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -14.6% (sing-box better) | +10.3% (honk better) | -6.3% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +3.6% (honk better) | +13.2% (honk better) | -52.0% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +178.5% (honk better) | +64.1% (honk better) | -64.5% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.4% (honk better) | +2.1% (honk better) | +74.5% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +108.2% (honk better) | +65.8% (honk better) | -40.8% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +60.6% (honk better) | +12.8% (honk better) | -45.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +62.8% (honk better) | +17.5% (honk better) | -38.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +65.4% (honk better) | +13.6% (honk better) | -48.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +69.2% (honk better) | +19.5% (honk better) | -39.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +64.6% (honk better) | +9.1% (honk better) | -34.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +69.5% (honk better) | +15.3% (honk better) | -26.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +54.0% (honk better) | +9.6% (honk better) | -20.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +56.5% (honk better) | +16.0% (honk better) | -10.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +41.0% (honk better) | +7.7% (honk better) | -29.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +43.5% (honk better) | +12.1% (honk better) | -22.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +70.2% (honk better) | +12.4% (honk better) | -28.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +72.3% (honk better) | +16.3% (honk better) | -17.4% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +112.7% (honk better) | +51.7% (honk better) | +92.3% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +147.3% (honk better) | +53.5% (honk better) | +10.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +56.1% (honk better) | +1.2% (honk better) | +127.9% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +117.9% (honk better) | +8.1% (honk better) | -0.0% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +59.0% (honk better) | +3.2% (honk better) | +129.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +117.4% (honk better) | +11.4% (honk better) | +1.6% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +3.3% (honk better) | -0.6% (concord better) | +159.8% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +58.2% (honk better) | +6.6% (honk better) | +0.6% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | +3.5% (honk better) | -0.2% (concord better) | +207.5% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +66.9% (honk better) | +7.6% (honk better) | +22.5% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +5.4% (honk better) | +6.7% (honk better) | +157.8% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +57.0% (honk better) | +13.0% (honk better) | +5.9% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +79.1% (honk better) | +2.5% (honk better) | +88.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +98.5% (honk better) | +20.6% (honk better) | +4.0% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 166
  bar [132.246, 54.225, 65.793, 64.959, 66.19, 63.527, 19.47, 62.171, 53.48, 28.548, 17.776, 17.537, 18.288, 13.101, 29.124, 17.61, 17.208, 18.32, 13.399, 28.516, 17.329, 16.819, 27.6, 18.022, 30.39, 19.728, 19.419, 29.359, 18.206, 21.928, 15.552, 15.281, 20.795, 13.965, 6.055, 3.558, 3.515, 3.38, 3.05, 27.739, 18.741, 18.371, 18.913, 13.679, 20.29, 16.772, 16.691, 22.782, 18.828, 17.928, 5.365, 3.513, 3.49, 15.184, 14.989, 5.468]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 295
  bar [53.1, 84.04, 43.05, 41.39, 114.57, 89.66, 236.55, 27.62, 48.16, 61.14, 112.68, 99.36, 26.83, 61.17, 60.89, 117.44, 100.3, 26.52, 59.91, 58.43, 89.36, 79.73, 22.49, 58.1, 71.28, 90.16, 79.98, 23.18, 58.2, 61.28, 87.05, 78.63, 23.77, 57.89, 82.66, 114.87, 100.03, 43.86, 79.49, 61.05, 105.89, 102.77, 27.11, 59.48, 63.51, 106.33, 96.23, 69.47, 95.16, 86.12, 87.61, 113.53, 98.85, 66.24, 56.27, 96.38]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 223088
  bar [185906.7, 123704.1, 126972.3, 131299.4, 120815.9, 112146.4, 75392.0, 122522.7, 121114.4, 86953.9, 77070.2, 73974.3, 85920.5, 80422.5, 87879.3, 77360.7, 73546.8, 85180.9, 78897.9, 84607.4, 77533.1, 73400.1, 85083.2, 79356.9, 84765.0, 77352.6, 73100.1, 84963.6, 78760.5, 64216.6, 59642.1, 57291.8, 60203.9, 56837.1, 75419.1, 67085.3, 64821.4, 73557.1, 62555.3, 85016.4, 78547.0, 74499.0, 87232.0, 80051.7, 81812.0, 75544.2, 72571.6, 85995.1, 72625.9, 68428.7, 78419.4, 67243.0, 65458.6, 87369.8, 85179.2, 75020.4]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 43683 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 180 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 149 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 47 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1037, `ns_proxy.Tcp.RetransSegs` 45002, `ns_upstream.TcpExt.PruneCalled` 8 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 99 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 809, `ns_proxy.Tcp.RetransSegs` 37354, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 46 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 823, `ns_proxy.Tcp.RetransSegs` 8037 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 32967, `ns_proxy.Tcp.RetransSegs` 18888, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1052 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2465 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 364 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16523, `ns_proxy.Tcp.RetransSegs` 43103, `ns_upstream.TcpExt.PruneCalled` 8 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 928 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4, `ns_proxy.Tcp.RetransSegs` 4 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5663, `ns_proxy.Tcp.RetransSegs` 1453, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 408 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6232, `ns_proxy.Tcp.RetransSegs` 2873, `ns_upstream.Tcp.RetransSegs` 5247, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 494 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2960, `ns_proxy.Tcp.RetransSegs` 1054, `ns_upstream.Tcp.RetransSegs` 4420 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3933, `ns_proxy.Tcp.RetransSegs` 178, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4847, `ns_proxy.Tcp.RetransSegs` 61, `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5862, `ns_proxy.Tcp.RetransSegs` 1388, `ns_upstream.Tcp.RetransSegs` 33 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 398 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7201, `ns_proxy.Tcp.RetransSegs` 2229, `ns_upstream.Tcp.RetransSegs` 5471, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 258 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2970, `ns_proxy.Tcp.RetransSegs` 1504, `ns_upstream.Tcp.RetransSegs` 4173, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3373, `ns_proxy.Tcp.RetransSegs` 156, `ns_upstream.Tcp.RetransSegs` 46 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2799, `ns_proxy.Tcp.RetransSegs` 72, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6313, `ns_proxy.Tcp.RetransSegs` 1342, `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 196 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3422, `ns_proxy.Tcp.RetransSegs` 1138, `ns_upstream.Tcp.RetransSegs` 5751 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 99, `ns_upstream.Tcp.RetransSegs` 275 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1939, `ns_proxy.Tcp.RetransSegs` 1732, `ns_upstream.Tcp.RetransSegs` 5419 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 33, `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4656, `ns_proxy.Tcp.RetransSegs` 676, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 44 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6410, `ns_proxy.Tcp.RetransSegs` 74, `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6438, `ns_proxy.Tcp.RetransSegs` 1614, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 249 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7008, `ns_proxy.Tcp.RetransSegs` 1734, `ns_upstream.Tcp.RetransSegs` 3379 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 230 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3595, `ns_proxy.Tcp.RetransSegs` 1619, `ns_upstream.Tcp.RetransSegs` 2910, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5852, `ns_proxy.Tcp.RetransSegs` 1107, `ns_upstream.Tcp.RetransSegs` 50 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 16 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9026, `ns_proxy.Tcp.RetransSegs` 91, `ns_upstream.Tcp.RetransSegs` 32 |
| `honk_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 60 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3497, `ns_proxy.Tcp.RetransSegs` 806, `ns_upstream.Tcp.RetransSegs` 10 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5891, `ns_proxy.Tcp.RetransSegs` 312, `ns_upstream.Tcp.RetransSegs` 55 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 27 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2519, `ns_proxy.Tcp.RetransSegs` 363, `ns_upstream.Tcp.RetransSegs` 36 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 9, `ns_upstream.Tcp.RetransSegs` 9 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4560, `ns_proxy.Tcp.RetransSegs` 887, `ns_upstream.Tcp.RetransSegs` 28 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 597 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5181, `ns_proxy.Tcp.RetransSegs` 160, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 882, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3778 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 353, `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1779 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 647, `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 22 |
| `honk_trojan` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6049, `ns_proxy.Tcp.RetransSegs` 973, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 277 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7314, `ns_proxy.Tcp.RetransSegs` 1136, `ns_upstream.Tcp.RetransSegs` 5582 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 87, `ns_upstream.TcpExt.PruneCalled` 83 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3277, `ns_proxy.Tcp.RetransSegs` 1835, `ns_upstream.Tcp.RetransSegs` 7585, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 29, `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4405, `ns_proxy.Tcp.RetransSegs` 141, `ns_upstream.Tcp.RetransSegs` 87 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2285, `ns_proxy.Tcp.RetransSegs` 65, `ns_upstream.Tcp.RetransSegs` 14 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 79 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3171, `ns_proxy.Tcp.RetransSegs` 392, `ns_upstream.Tcp.RetransSegs` 791, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 414 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7135, `ns_proxy.Tcp.RetransSegs` 867, `ns_upstream.Tcp.RetransSegs` 6470 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 518 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2976, `ns_proxy.Tcp.RetransSegs` 1084, `ns_upstream.Tcp.RetransSegs` 7298, `ns_upstream.TcpExt.PruneCalled` 20 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5317, `ns_proxy.Tcp.RetransSegs` 908, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6689, `ns_proxy.Tcp.RetransSegs` 1454, `ns_upstream.Tcp.RetransSegs` 626 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3794, `ns_proxy.Tcp.RetransSegs` 1355, `ns_upstream.Tcp.RetransSegs` 305 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 924, `ns_upstream.Tcp.RetransSegs` 550 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3592 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_tuic` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 25 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 83 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 381, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 3 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 361, `ns_upstream.Tcp.RetransSegs` 49 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1019, `ns_upstream.Tcp.RetransSegs` 18 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3404 |
