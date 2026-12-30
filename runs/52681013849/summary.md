> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release-perf`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `54.27 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 88.2 | 44.11 | 54.11 | 128.761 | 0.1 | 188199.7 / 2.91 | 31259.7 | 425801.8 / 0.084 | 0.1 | 93571.7 (0.754) | 44.88 |
| `honk_tun_direct` | 36.8 | 41.12 | 95.25 | 52.178 | 156.2 | 124132.8 / 3.33 | 28242.8 | 142531.0 / 0.376 | 106.3 | 68648.4 (1.039) | 65.57 |
| `honk_tun_redirect_direct` | 77.7 | 41.06 | 44.87 | 66.875 | 75.5 | 127193.2 / 2.42 | 20338.7 | 138880.2 / 0.372 | 104.9 | 79375.8 (0.513) | 44.76 |
| `honk_tproxy_direct` | 24.0 | 36.91 | 43.28 | 65.241 | 72.4 | 133314.4 / 2.25 | 20413.3 | 138251.8 / 0.317 | 89.3 | 74699.0 (0.519) | 42.92 |
| `singbox_ebpf_socket_assign_direct` | 146.6 | 64.74 | 117.84 | 65.843 | 81.3 | 121820.1 / 2.84 | 8564.0 | 79345.8 / 0.895 | 157.3 | 36877.7 (1.078) | 103.25 |
| `singbox_tun_go_direct` | 176.4 | 61.88 | 84.38 | 63.494 | 84.2 | 112729.7 / 3.07 | 6002.2 | 94551.4 / 0.406 | 56.5 | 36205.2 (0.8) | 84.38 |
| `singbox_tun_go_pure_direct` | 51.1 | 61.03 | 234.48 | 19.326 | 101.3 | 76074.7 / 2.48 | 8605.9 | 108313.4 / 0.351 | 56.0 | 68440.8 (0.806) | 88.05 |
| `concord_tproxy_direct` | 22.5 | 17.8 | 27.99 | 63.63 | 77.0 | 123911.0 / 2.49 | 11751.4 | 138294.2 / 0.318 | 103.7 | 71886.2 (0.591) | 20.09 |
| `concord_tun_system_direct` | 23.2 | 18.8 | 47.78 | 52.37 | 157.6 | 121494.1 / 3.36 | 20468.8 | 135746.2 / 0.399 | 105.9 | 68452.8 (0.662) | 24.52 |
| `honk_vless_tls` | 90.3 | 49.32 | 63.68 | 27.841 | 135.2 | 88078.4 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 136.7 | 66.92 | 115.61 | 17.966 | 123.8 | 78146.5 / 4.0 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 134.7 | 62.59 | 101.48 | 17.034 | 125.7 | 73084.3 / 4.23 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 24.0 | 20.82 | 26.84 | 17.347 | 179.5 | 86231.3 / 3.25 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 27.0 | 22.28 | 60.32 | 12.746 | 193.8 | 79782.1 / 3.28 | - | - | - | - | - |
| `honk_vless_vision` | 93.0 | 48.83 | 65.93 | 28.222 | 136.1 | 88109.1 / 3.38 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 149.6 | 66.18 | 107.51 | 16.896 | 136.1 | 76214.6 / 4.04 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 136.5 | 62.86 | 101.7 | 16.464 | 139.6 | 73226.0 / 4.17 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.9 | 21.08 | 27.33 | 16.677 | 179.6 | 84316.9 / 3.28 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.3 | 22.23 | 59.69 | 13.228 | 193.5 | 78909.4 / 3.28 | - | - | - | - | - |
| `honk_ss_aead` | 89.1 | 47.03 | 58.34 | 28.118 | 136.5 | 85983.8 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 147.0 | 65.71 | 88.74 | 17.58 | 123.4 | 78465.8 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.4 | 61.76 | 79.69 | 17.157 | 119.9 | 73885.1 / 4.04 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 23.2 | 19.11 | 22.46 | 26.976 | 150.0 | 86407.6 / 3.29 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.0 | 20.7 | 58.39 | 18.703 | 182.6 | 79495.3 / 3.26 | - | - | - | - | - |
| `honk_ss_2022` | 88.7 | 46.84 | 69.23 | 30.125 | 135.3 | 85250.9 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 148.6 | 65.68 | 89.86 | 19.648 | 123.6 | 77570.0 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 132.9 | 61.96 | 80.38 | 19.395 | 125.5 | 73306.8 / 4.1 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 23.3 | 19.32 | 23.38 | 31.426 | 139.2 | 85811.5 / 3.28 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.5 | 20.68 | 58.32 | 17.187 | 183.4 | 78616.4 / 3.34 | - | - | - | - | - |
| `honk_snell_v6` | 102.0 | 46.83 | 63.71 | 21.491 | 146.9 | 63838.1 / 4.2 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 136.7 | 65.63 | 87.25 | 15.383 | 177.4 | 59482.9 / 5.16 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 119.4 | 63.41 | 78.49 | 15.231 | 177.9 | 57687.5 / 5.39 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.0 | 19.11 | 23.6 | 21.422 | 155.6 | 61324.3 / 4.53 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.3 | 20.76 | 58.16 | 14.691 | 182.1 | 58107.2 / 4.73 | - | - | - | - | - |
| `honk_hy2` | 85.6 | 52.75 | 89.08 | 6.429 | 117.4 | 78283.8 / 3.16 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 135.2 | 68.66 | 113.48 | 3.591 | 125.1 | 69037.5 / 3.78 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 121.1 | 65.43 | 101.71 | 3.539 | 126.8 | 66292.3 / 3.93 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.7 | 21.93 | 43.62 | 3.496 | 119.3 | 75842.6 / 3.23 | - | - | - | - | - |
| `concord_tun_system_hy2` | 26.0 | 22.88 | 78.48 | 3.025 | 130.5 | 68082.6 / 3.48 | - | - | - | - | - |
| `honk_trojan` | 94.8 | 49.07 | 60.33 | 26.613 | 136.7 | 87270.0 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 148.8 | 66.98 | 117.16 | 17.558 | 124.1 | 77292.1 / 4.02 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 122.9 | 63.01 | 105.72 | 17.19 | 124.2 | 73460.7 / 4.15 | - | - | - | - | - |
| `concord_tproxy_trojan` | 24.4 | 20.66 | 26.5 | 16.755 | 179.5 | 85284.0 / 3.29 | - | - | - | - | - |
| `concord_tun_system_trojan` | 24.5 | 22.2 | 59.5 | 12.83 | 193.9 | 79440.3 / 3.28 | - | - | - | - | - |
| `honk_vmess` | 88.4 | 48.01 | 62.92 | 19.308 | 143.3 | 80895.6 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 152.2 | 64.96 | 105.35 | 16.029 | 117.1 | 74105.1 / 4.08 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 135.3 | 63.08 | 94.29 | 15.321 | 118.0 | 70972.0 / 4.25 | - | - | - | - | - |
| `honk_anytls` | 97.5 | 50.66 | 72.34 | 21.373 | 157.2 | 85448.3 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 149.1 | 66.53 | 93.68 | 18.184 | 143.1 | 70799.0 / 4.38 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 149.1 | 62.69 | 85.18 | 16.886 | 144.2 | 67513.1 / 4.59 | - | - | - | - | - |
| `honk_tuic` | 88.2 | 49.73 | 87.98 | 5.138 | 109.1 | 79149.3 / 3.13 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 153.2 | 68.13 | 112.61 | 3.612 | 128.2 | 67547.6 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 122.5 | 64.89 | 97.88 | 3.511 | 129.6 | 64992.0 / 3.99 | - | - | - | - | - |
| `honk_naive` | 92.2 | 49.54 | 69.91 | 14.305 | 126.2 | 87988.6 / 2.71 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 92.0 | 49.07 | 63.68 | 13.692 | 156.6 | 85194.5 / 3.13 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 90.9 | 49.97 | 140.71 | 4.458 | 71.5 | 75062.2 / 3.55 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 128.76G / 188.2k / 54.1M | 65.84G / 121.8k / 117.8M | 63.49G / 112.7k / 84.4M | 63.63G / 123.9k / 28.0M | 52.37G / 121.5k / 47.8M |
| **VLESS+TLS** | 27.84G / 88.1k / 63.7M | 17.97G / 78.1k / 115.6M | 17.03G / 73.1k / 101.5M | 17.35G / 86.2k / 26.8M | 12.75G / 79.8k / 60.3M |
| **VLESS+Vision** | 28.22G / 88.1k / 65.9M | 16.90G / 76.2k / 107.5M | 16.46G / 73.2k / 101.7M | 16.68G / 84.3k / 27.3M | 13.23G / 78.9k / 59.7M |
| **SS AEAD** | 28.12G / 86.0k / 58.3M | 17.58G / 78.5k / 88.7M | 17.16G / 73.9k / 79.7M | 26.98G / 86.4k / 22.5M | 18.70G / 79.5k / 58.4M |
| **SS-2022** | 30.12G / 85.3k / 69.2M | 19.65G / 77.6k / 89.9M | 19.39G / 73.3k / 80.4M | 31.43G / 85.8k / 23.4M | 17.19G / 78.6k / 58.3M |
| **Snell v6** | 21.49G / 63.8k / 63.7M | 15.38G / 59.5k / 87.2M | 15.23G / 57.7k / 78.5M | 21.42G / 61.3k / 23.6M | 14.69G / 58.1k / 58.2M |
| **Hysteria2** | 6.43G / 78.3k / 89.1M | 3.59G / 69.0k / 113.5M | 3.54G / 66.3k / 101.7M | 3.50G / 75.8k / 43.6M | 3.02G / 68.1k / 78.5M |
| **Trojan+TLS** | 26.61G / 87.3k / 60.3M | 17.56G / 77.3k / 117.2M | 17.19G / 73.5k / 105.7M | 16.75G / 85.3k / 26.5M | 12.83G / 79.4k / 59.5M |
| **VMess** | 19.31G / 80.9k / 62.9M | 16.03G / 74.1k / 105.3M | 15.32G / 71.0k / 94.3M | - | - |
| **AnyTLS** | 21.37G / 85.4k / 72.3M | 18.18G / 70.8k / 93.7M | 16.89G / 67.5k / 85.2M | - | - |
| **TUIC** | 5.14G / 79.1k / 88.0M | 3.61G / 67.5k / 112.6M | 3.51G / 65.0k / 97.9M | - | - |
| **Naive** | 14.30G / 88.0k / 69.9M | - | - | - | - |
| **TrustTunnel H2** | 13.69G / 85.2k / 63.7M | - | - | - | - |
| **TrustTunnel H3** | 4.46G / 75.1k / 140.7M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +95.6% (honk better) | +54.5% (honk better) | -54.1% (honk better) |
| Direct (honk eBPF vs honk TUN) | +146.8% (honk better) | +51.6% (honk better) | -43.2% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +2.5% (honk better) | +7.6% (honk better) | +54.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -17.8% (sing-box better) | +10.1% (honk better) | +12.9% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +5.3% (honk better) | +12.8% (honk better) | -46.8% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +170.0% (honk better) | +63.2% (honk better) | -59.4% (honk better) |
| Direct (honk TUN vs concord TUN system) | -0.4% (concord better) | +2.2% (honk better) | +99.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +102.8% (honk better) | +66.9% (honk better) | -35.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +55.0% (honk better) | +12.7% (honk better) | -44.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +63.4% (honk better) | +20.5% (honk better) | -37.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +67.0% (honk better) | +15.6% (honk better) | -38.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +71.4% (honk better) | +20.3% (honk better) | -35.2% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +59.9% (honk better) | +9.6% (honk better) | -34.3% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +63.9% (honk better) | +16.4% (honk better) | -26.8% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +53.3% (honk better) | +9.9% (honk better) | -23.0% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +55.3% (honk better) | +16.3% (honk better) | -13.9% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +39.7% (honk better) | +7.3% (honk better) | -27.0% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +41.1% (honk better) | +10.7% (honk better) | -18.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +79.0% (honk better) | +13.4% (honk better) | -21.5% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +81.7% (honk better) | +18.1% (honk better) | -12.4% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +102.4% (honk better) | +51.9% (honk better) | +93.3% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +145.9% (honk better) | +54.9% (honk better) | +13.2% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +60.5% (honk better) | +2.1% (honk better) | +137.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +118.4% (honk better) | +10.4% (honk better) | +5.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +69.2% (honk better) | +4.5% (honk better) | +141.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +113.4% (honk better) | +11.7% (honk better) | +10.5% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +4.2% (honk better) | -0.5% (concord better) | +159.8% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +50.3% (honk better) | +8.2% (honk better) | -0.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -4.1% (concord better) | -0.7% (concord better) | +196.1% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +75.3% (honk better) | +8.4% (honk better) | +18.7% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +0.3% (honk better) | +4.1% (honk better) | +170.0% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +46.3% (honk better) | +9.9% (honk better) | +9.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +83.9% (honk better) | +3.2% (honk better) | +104.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +112.5% (honk better) | +15.0% (honk better) | +13.5% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 161
  bar [128.761, 52.178, 66.875, 65.241, 65.843, 63.494, 19.326, 63.63, 52.37, 27.841, 17.966, 17.034, 17.347, 12.746, 28.222, 16.896, 16.464, 16.677, 13.228, 28.118, 17.58, 17.157, 26.976, 18.703, 30.125, 19.648, 19.395, 31.426, 17.187, 21.491, 15.383, 15.231, 21.422, 14.691, 6.429, 3.591, 3.539, 3.496, 3.025, 26.613, 17.558, 17.19, 16.755, 12.83, 19.308, 16.029, 15.321, 21.373, 18.184, 16.886, 5.138, 3.612, 3.511, 14.305, 13.692, 4.458]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 293
  bar [54.11, 95.25, 44.87, 43.28, 117.84, 84.38, 234.48, 27.99, 47.78, 63.68, 115.61, 101.48, 26.84, 60.32, 65.93, 107.51, 101.7, 27.33, 59.69, 58.34, 88.74, 79.69, 22.46, 58.39, 69.23, 89.86, 80.38, 23.38, 58.32, 63.71, 87.25, 78.49, 23.6, 58.16, 89.08, 113.48, 101.71, 43.62, 78.48, 60.33, 117.16, 105.72, 26.5, 59.5, 62.92, 105.35, 94.29, 72.34, 93.68, 85.18, 87.98, 112.61, 97.88, 69.91, 63.68, 140.71]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 225839
  bar [188199.7, 124132.8, 127193.2, 133314.4, 121820.1, 112729.7, 76074.7, 123911.0, 121494.1, 88078.4, 78146.5, 73084.3, 86231.3, 79782.1, 88109.1, 76214.6, 73226.0, 84316.9, 78909.4, 85983.8, 78465.8, 73885.1, 86407.6, 79495.3, 85250.9, 77570.0, 73306.8, 85811.5, 78616.4, 63838.1, 59482.9, 57687.5, 61324.3, 58107.2, 78283.8, 69037.5, 66292.3, 75842.6, 68082.6, 87270.0, 77292.1, 73460.7, 85284.0, 79440.3, 80895.6, 74105.1, 70972.0, 85448.3, 70799.0, 67513.1, 79149.3, 67547.6, 64992.0, 87988.6, 85194.5, 75062.2]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 21 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 492 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 673, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 35 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 585, `ns_proxy.Tcp.RetransSegs` 28746 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 26242, `ns_proxy.Tcp.RetransSegs` 31427, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2323, `ns_proxy.Tcp.RetransSegs` 47 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 741, `ns_proxy.Tcp.RetransSegs` 4597 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 435 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14342, `ns_proxy.Tcp.RetransSegs` 22206, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 90 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1267 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 281 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 28249, `ns_proxy.Tcp.RetransSegs` 18191, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 5 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5662, `ns_proxy.Tcp.RetransSegs` 1349, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 365 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7069, `ns_proxy.Tcp.RetransSegs` 1139, `ns_upstream.Tcp.RetransSegs` 5754 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 516 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3128, `ns_proxy.Tcp.RetransSegs` 1314, `ns_upstream.Tcp.RetransSegs` 4918, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3209, `ns_proxy.Tcp.RetransSegs` 185, `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2603, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 44 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 55 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5572, `ns_proxy.Tcp.RetransSegs` 1107, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 579 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7208, `ns_proxy.Tcp.RetransSegs` 1816, `ns_upstream.Tcp.RetransSegs` 4441 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 266 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2276, `ns_proxy.Tcp.RetransSegs` 1602, `ns_upstream.Tcp.RetransSegs` 5295 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2887, `ns_proxy.Tcp.RetransSegs` 174, `ns_upstream.Tcp.RetransSegs` 63 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 175 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3358, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 44 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5444, `ns_proxy.Tcp.RetransSegs` 1120, `ns_upstream.Tcp.RetransSegs` 27 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 221 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3094, `ns_proxy.Tcp.RetransSegs` 1816, `ns_upstream.Tcp.RetransSegs` 5945 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 249 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1957, `ns_proxy.Tcp.RetransSegs` 1889, `ns_upstream.Tcp.RetransSegs` 5774 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 74 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4895, `ns_proxy.Tcp.RetransSegs` 851, `ns_upstream.Tcp.RetransSegs` 58 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 46 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6791, `ns_proxy.Tcp.RetransSegs` 83, `ns_upstream.Tcp.RetransSegs` 54 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6008, `ns_proxy.Tcp.RetransSegs` 1087, `ns_upstream.Tcp.RetransSegs` 19 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 116 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6700, `ns_proxy.Tcp.RetransSegs` 1367, `ns_upstream.Tcp.RetransSegs` 4292 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 134 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3603, `ns_proxy.Tcp.RetransSegs` 2859, `ns_upstream.Tcp.RetransSegs` 3890 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6503, `ns_proxy.Tcp.RetransSegs` 1036, `ns_upstream.Tcp.RetransSegs` 28 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4871, `ns_proxy.Tcp.RetransSegs` 97, `ns_upstream.Tcp.RetransSegs` 40 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5112, `ns_proxy.Tcp.RetransSegs` 758, `ns_upstream.Tcp.RetransSegs` 7 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5956, `ns_proxy.Tcp.RetransSegs` 316, `ns_upstream.Tcp.RetransSegs` 39 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3329, `ns_proxy.Tcp.RetransSegs` 1078, `ns_upstream.Tcp.RetransSegs` 34 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5477, `ns_proxy.Tcp.RetransSegs` 686, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 152, `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4672, `ns_proxy.Tcp.RetransSegs` 114, `ns_upstream.Tcp.RetransSegs` 48 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 255 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3610 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 377, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1510 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 145, `ns_upstream.Tcp.RetransSegs` 29 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 46 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4981, `ns_proxy.Tcp.RetransSegs` 1157, `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 467 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6840, `ns_proxy.Tcp.RetransSegs` 2461, `ns_upstream.Tcp.RetransSegs` 7184 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 105, `ns_upstream.Tcp.RetransSegs` 387 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3089, `ns_proxy.Tcp.RetransSegs` 2409, `ns_upstream.Tcp.RetransSegs` 5432 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 35 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4108, `ns_proxy.Tcp.RetransSegs` 154, `ns_upstream.Tcp.RetransSegs` 39 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 745 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2422, `ns_proxy.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 53 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 249 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3446, `ns_proxy.Tcp.RetransSegs` 493, `ns_upstream.Tcp.RetransSegs` 80, `ns_upstream.TcpExt.PruneCalled` 15 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 398 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6984, `ns_proxy.Tcp.RetransSegs` 892, `ns_upstream.Tcp.RetransSegs` 6652, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 380 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2079, `ns_proxy.Tcp.RetransSegs` 927, `ns_upstream.Tcp.RetransSegs` 4845 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4934, `ns_proxy.Tcp.RetransSegs` 825, `ns_upstream.Tcp.RetransSegs` 23 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 110 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6254, `ns_proxy.Tcp.RetransSegs` 1830, `ns_upstream.Tcp.RetransSegs` 422 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2575, `ns_proxy.Tcp.RetransSegs` 1423, `ns_upstream.Tcp.RetransSegs` 283 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 99, `ns_upstream.Tcp.RetransSegs` 131 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3745 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 31 |
| `honk_naive` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 415 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 41 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 358, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 41 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 589 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4728, `ns_upstream.Tcp.RetransSegs` 44 |
