> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `46.65 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 87.4 | 41.47 | 51.96 | 127.324 | 0.1 | 185964.6 / 2.89 | 31959.6 | 349679.1 / 0.147 | 0.1 | 92616.8 (0.793) | 42.38 |
| `honk_tun_direct` | 36.3 | 39.38 | 84.38 | 51.783 | 156.4 | 123962.4 / 3.44 | 30589.6 | 140767.5 / 0.391 | 106.5 | 69696.4 (1.015) | 51.7 |
| `honk_tun_redirect_direct` | 64.7 | 39.73 | 43.77 | 65.701 | 76.1 | 121608.2 / 2.85 | 22264.4 | 134108.2 / 0.369 | 102.7 | 77598.2 (0.502) | 43.73 |
| `honk_tproxy_direct` | 35.8 | 35.62 | 41.53 | 67.143 | 77.6 | 131206.3 / 2.29 | 22796.9 | 139148.9 / 0.332 | 88.9 | 72982.2 (0.626) | 40.86 |
| `singbox_ebpf_socket_assign_direct` | 146.7 | 64.55 | 116.89 | 67.33 | 83.2 | 120478.9 / 2.86 | 7877.2 | 79352.2 / 0.837 | 156.5 | 37752.0 (1.046) | 103.37 |
| `singbox_tun_go_direct` | 172.1 | 61.34 | 85.0 | 65.053 | 87.3 | 111744.9 / 3.16 | 6324.0 | 93278.8 / 0.586 | 56.0 | 36382.8 (0.755) | 85.0 |
| `singbox_tun_go_pure_direct` | 50.1 | 61.47 | 233.69 | 19.552 | 101.4 | 76157.3 / 2.47 | 8827.3 | 109398.2 / 0.274 | 55.5 | 68017.1 (0.805) | 88.3 |
| `concord_tproxy_direct` | 22.4 | 17.51 | 19.68 | 66.105 | 76.6 | 123076.9 / 2.46 | 11498.6 | 136629.6 / 0.314 | 105.5 | 70637.4 (0.606) | 19.68 |
| `concord_tun_system_direct` | 25.0 | 18.9 | 47.59 | 52.841 | 158.2 | 121346.2 / 3.56 | 20008.3 | 131951.8 / 0.406 | 102.9 | 67559.5 (0.685) | 24.44 |
| `honk_vless_tls` | 100.0 | 45.92 | 59.63 | 30.966 | 136.5 | 87629.6 / 3.28 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 148.3 | 66.46 | 104.98 | 18.893 | 123.4 | 77233.8 / 4.11 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 132.4 | 62.5 | 99.39 | 18.518 | 127.0 | 73105.4 / 4.31 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.2 | 20.91 | 27.19 | 18.823 | 180.6 | 86184.7 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.2 | 22.36 | 60.21 | 13.896 | 194.4 | 79438.0 / 3.29 | - | - | - | - | - |
| `honk_vless_vision` | 104.9 | 45.95 | 60.21 | 30.917 | 137.4 | 87273.2 / 3.32 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 146.6 | 67.13 | 111.12 | 18.163 | 137.3 | 76935.5 / 3.98 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 119.7 | 63.2 | 103.26 | 18.095 | 138.1 | 72634.7 / 4.28 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.6 | 21.14 | 27.11 | 18.599 | 181.4 | 84028.8 / 3.34 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.9 | 22.33 | 59.79 | 13.751 | 193.5 | 77942.9 / 3.37 | - | - | - | - | - |
| `honk_ss_aead` | 102.0 | 44.37 | 56.7 | 31.039 | 139.2 | 84933.4 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.3 | 65.18 | 89.25 | 17.971 | 123.0 | 77730.0 / 3.88 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 119.0 | 62.75 | 80.83 | 18.299 | 120.5 | 73645.7 / 4.05 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.7 | 19.21 | 22.25 | 28.184 | 150.8 | 84877.1 / 3.38 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.3 | 20.62 | 58.13 | 19.09 | 182.7 | 78860.3 / 3.3 | - | - | - | - | - |
| `honk_ss_2022` | 91.9 | 43.57 | 66.8 | 31.179 | 137.6 | 84471.0 / 3.36 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 146.7 | 65.85 | 89.56 | 20.248 | 123.5 | 76647.7 / 3.87 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 119.0 | 62.54 | 80.93 | 19.999 | 125.8 | 72890.8 / 4.11 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.7 | 19.36 | 23.36 | 31.851 | 138.9 | 83959.2 / 3.54 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.0 | 20.73 | 58.38 | 18.665 | 183.4 | 77168.9 / 3.51 | - | - | - | - | - |
| `honk_snell_v6` | 98.3 | 44.18 | 57.62 | 22.022 | 146.7 | 63231.2 / 4.32 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 134.4 | 66.44 | 86.73 | 15.652 | 178.4 | 59012.9 / 5.2 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 105.0 | 62.43 | 76.81 | 15.413 | 178.5 | 57096.3 / 5.47 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.4 | 19.24 | 23.62 | 21.297 | 155.4 | 60671.3 / 4.45 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.2 | 20.68 | 57.95 | 14.774 | 182.1 | 57317.8 / 4.8 | - | - | - | - | - |
| `honk_hy2` | 90.1 | 49.47 | 86.39 | 6.625 | 117.5 | 76337.8 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 135.9 | 69.3 | 113.36 | 3.515 | 123.6 | 67267.4 / 3.85 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 133.9 | 65.44 | 99.38 | 3.469 | 124.5 | 65162.9 / 3.94 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.3 | 22.05 | 43.62 | 3.623 | 117.7 | 72476.1 / 3.74 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.6 | 23.17 | 78.76 | 3.487 | 127.6 | 63806.3 / 3.89 | - | - | - | - | - |
| `honk_trojan` | 100.7 | 46.0 | 60.38 | 30.8 | 136.7 | 86391.4 / 3.54 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 147.0 | 66.54 | 107.97 | 18.964 | 124.0 | 78063.7 / 4.01 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 119.1 | 62.47 | 99.28 | 18.913 | 124.9 | 74048.0 / 4.2 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.7 | 20.92 | 26.98 | 18.94 | 180.4 | 86168.8 / 3.26 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.8 | 22.02 | 59.21 | 13.538 | 193.8 | 79238.8 / 3.29 | - | - | - | - | - |
| `honk_vmess` | 88.4 | 44.4 | 58.81 | 20.74 | 143.4 | 81414.4 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 146.6 | 65.61 | 106.8 | 16.947 | 116.3 | 75235.9 / 4.0 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 146.4 | 62.47 | 98.31 | 16.2 | 122.2 | 71447.3 / 4.23 | - | - | - | - | - |
| `honk_anytls` | 104.4 | 46.96 | 68.03 | 23.172 | 158.8 | 85702.8 / 3.43 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 135.3 | 66.25 | 93.64 | 18.773 | 143.5 | 70746.6 / 4.52 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 136.0 | 63.37 | 86.66 | 18.224 | 146.2 | 67609.5 / 4.54 | - | - | - | - | - |
| `honk_tuic` | 90.5 | 46.42 | 85.39 | 5.473 | 109.0 | 78575.5 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 139.3 | 66.82 | 109.88 | 3.56 | 126.8 | 67654.1 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 134.6 | 64.97 | 102.49 | 3.618 | 127.8 | 65552.6 / 3.93 | - | - | - | - | - |
| `honk_naive` | 94.1 | 47.06 | 65.94 | 15.509 | 124.9 | 87245.4 / 2.76 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 91.9 | 46.45 | 55.7 | 14.588 | 157.1 | 84836.7 / 3.14 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 114.7 | 45.77 | 95.59 | 5.663 | 118.7 | 75207.1 / 3.3 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 127.32G / 186.0k / 52.0M | 67.33G / 120.5k / 116.9M | 65.05G / 111.7k / 85.0M | 66.11G / 123.1k / 19.7M | 52.84G / 121.3k / 47.6M |
| **VLESS+TLS** | 30.97G / 87.6k / 59.6M | 18.89G / 77.2k / 105.0M | 18.52G / 73.1k / 99.4M | 18.82G / 86.2k / 27.2M | 13.90G / 79.4k / 60.2M |
| **VLESS+Vision** | 30.92G / 87.3k / 60.2M | 18.16G / 76.9k / 111.1M | 18.09G / 72.6k / 103.3M | 18.60G / 84.0k / 27.1M | 13.75G / 77.9k / 59.8M |
| **SS AEAD** | 31.04G / 84.9k / 56.7M | 17.97G / 77.7k / 89.2M | 18.30G / 73.6k / 80.8M | 28.18G / 84.9k / 22.2M | 19.09G / 78.9k / 58.1M |
| **SS-2022** | 31.18G / 84.5k / 66.8M | 20.25G / 76.6k / 89.6M | 20.00G / 72.9k / 80.9M | 31.85G / 84.0k / 23.4M | 18.66G / 77.2k / 58.4M |
| **Snell v6** | 22.02G / 63.2k / 57.6M | 15.65G / 59.0k / 86.7M | 15.41G / 57.1k / 76.8M | 21.30G / 60.7k / 23.6M | 14.77G / 57.3k / 58.0M |
| **Hysteria2** | 6.62G / 76.3k / 86.4M | 3.52G / 67.3k / 113.4M | 3.47G / 65.2k / 99.4M | 3.62G / 72.5k / 43.6M | 3.49G / 63.8k / 78.8M |
| **Trojan+TLS** | 30.80G / 86.4k / 60.4M | 18.96G / 78.1k / 108.0M | 18.91G / 74.0k / 99.3M | 18.94G / 86.2k / 27.0M | 13.54G / 79.2k / 59.2M |
| **VMess** | 20.74G / 81.4k / 58.8M | 16.95G / 75.2k / 106.8M | 16.20G / 71.4k / 98.3M | - | - |
| **AnyTLS** | 23.17G / 85.7k / 68.0M | 18.77G / 70.7k / 93.6M | 18.22G / 67.6k / 86.7M | - | - |
| **TUIC** | 5.47G / 78.6k / 85.4M | 3.56G / 67.7k / 109.9M | 3.62G / 65.6k / 102.5M | - | - |
| **Naive** | 15.51G / 87.2k / 65.9M | - | - | - | - |
| **TrustTunnel H2** | 14.59G / 84.8k / 55.7M | - | - | - | - |
| **TrustTunnel H3** | 5.66G / 75.2k / 95.6M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +89.1% (honk better) | +54.4% (honk better) | -55.5% (honk better) |
| Direct (honk eBPF vs honk TUN) | +145.9% (honk better) | +50.0% (honk better) | -38.4% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +1.6% (honk better) | +6.6% (honk better) | +111.0% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -20.4% (sing-box better) | +10.9% (honk better) | -0.7% (honk better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +1.0% (honk better) | +8.8% (honk better) | -48.5% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +164.8% (honk better) | +62.8% (honk better) | -63.9% (honk better) |
| Direct (honk TUN vs concord TUN system) | -2.0% (concord better) | +2.2% (honk better) | +77.3% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +95.7% (honk better) | +66.4% (honk better) | -38.9% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +63.9% (honk better) | +13.5% (honk better) | -43.2% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +67.2% (honk better) | +19.9% (honk better) | -40.0% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +70.2% (honk better) | +13.4% (honk better) | -45.8% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +70.9% (honk better) | +20.2% (honk better) | -41.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +72.7% (honk better) | +9.3% (honk better) | -36.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +69.6% (honk better) | +15.3% (honk better) | -29.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +54.0% (honk better) | +10.2% (honk better) | -25.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +55.9% (honk better) | +15.9% (honk better) | -17.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +40.7% (honk better) | +7.1% (honk better) | -33.6% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +42.9% (honk better) | +10.7% (honk better) | -25.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +88.5% (honk better) | +13.5% (honk better) | -23.8% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +91.0% (honk better) | +17.1% (honk better) | -13.1% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +92.6% (honk better) | +51.1% (honk better) | +164.0% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +141.0% (honk better) | +53.3% (honk better) | +9.2% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +64.5% (honk better) | +1.7% (honk better) | +119.3% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +122.8% (honk better) | +10.3% (honk better) | -1.0% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +66.2% (honk better) | +3.9% (honk better) | +122.1% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +124.8% (honk better) | +12.0% (honk better) | +0.7% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +10.1% (honk better) | +0.1% (honk better) | +154.8% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +62.6% (honk better) | +7.7% (honk better) | -2.5% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -2.1% (concord better) | +0.6% (honk better) | +186.0% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +67.0% (honk better) | +9.5% (honk better) | +14.4% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +3.4% (honk better) | +4.2% (honk better) | +143.9% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +49.1% (honk better) | +10.3% (honk better) | -0.6% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +82.9% (honk better) | +5.3% (honk better) | +98.1% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +90.0% (honk better) | +19.6% (honk better) | +9.7% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 160
  bar [127.324, 51.783, 65.701, 67.143, 67.33, 65.053, 19.552, 66.105, 52.841, 30.966, 18.893, 18.518, 18.823, 13.896, 30.917, 18.163, 18.095, 18.599, 13.751, 31.039, 17.971, 18.299, 28.184, 19.09, 31.179, 20.248, 19.999, 31.851, 18.665, 22.022, 15.652, 15.413, 21.297, 14.774, 6.625, 3.515, 3.469, 3.623, 3.487, 30.8, 18.964, 18.913, 18.94, 13.538, 20.74, 16.947, 16.2, 23.172, 18.773, 18.224, 5.473, 3.56, 3.618, 15.509, 14.588, 5.663]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 292
  bar [51.96, 84.38, 43.77, 41.53, 116.89, 85.0, 233.69, 19.68, 47.59, 59.63, 104.98, 99.39, 27.19, 60.21, 60.21, 111.12, 103.26, 27.11, 59.79, 56.7, 89.25, 80.83, 22.25, 58.13, 66.8, 89.56, 80.93, 23.36, 58.38, 57.62, 86.73, 76.81, 23.62, 57.95, 86.39, 113.36, 99.38, 43.62, 78.76, 60.38, 107.97, 99.28, 26.98, 59.21, 58.81, 106.8, 98.31, 68.03, 93.64, 86.66, 85.39, 109.88, 102.49, 65.94, 55.7, 95.59]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 223157
  bar [185964.6, 123962.4, 121608.2, 131206.3, 120478.9, 111744.9, 76157.3, 123076.9, 121346.2, 87629.6, 77233.8, 73105.4, 86184.7, 79438.0, 87273.2, 76935.5, 72634.7, 84028.8, 77942.9, 84933.4, 77730.0, 73645.7, 84877.1, 78860.3, 84471.0, 76647.7, 72890.8, 83959.2, 77168.9, 63231.2, 59012.9, 57096.3, 60671.3, 57317.8, 76337.8, 67267.4, 65162.9, 72476.1, 63806.3, 86391.4, 78063.7, 74048.0, 86168.8, 79238.8, 81414.4, 75235.9, 71447.3, 85702.8, 70746.6, 67609.5, 78575.5, 67654.1, 65552.6, 87245.4, 84836.7, 75207.1]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 113 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 225 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 9 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1374, `ns_proxy.Tcp.RetransSegs` 28050, `ns_upstream.TcpExt.PruneCalled` 4 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 371 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 814, `ns_proxy.Tcp.RetransSegs` 7922 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 751 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11969, `ns_proxy.Tcp.RetransSegs` 7279 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 282, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1202, `ns_proxy.Tcp.RetransSegs` 8915, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2403 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11531, `ns_proxy.Tcp.RetransSegs` 23613, `ns_upstream.TcpExt.PruneCalled` 6 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6503, `ns_proxy.Tcp.RetransSegs` 1615, `ns_upstream.Tcp.RetransSegs` 30 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 438 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7260, `ns_proxy.Tcp.RetransSegs` 2031, `ns_upstream.Tcp.RetransSegs` 7524 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 545 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2874, `ns_proxy.Tcp.RetransSegs` 3033, `ns_upstream.Tcp.RetransSegs` 6198, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3394, `ns_proxy.Tcp.RetransSegs` 173, `ns_upstream.Tcp.RetransSegs` 47 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5432, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 49 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5884, `ns_proxy.Tcp.RetransSegs` 1050, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 606 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6803, `ns_proxy.Tcp.RetransSegs` 2849, `ns_upstream.Tcp.RetransSegs` 4757, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 265 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2569, `ns_proxy.Tcp.RetransSegs` 1418, `ns_upstream.Tcp.RetransSegs` 5500, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 10 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3795, `ns_proxy.Tcp.RetransSegs` 158, `ns_upstream.Tcp.RetransSegs` 45 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4577, `ns_proxy.Tcp.RetransSegs` 63, `ns_upstream.Tcp.RetransSegs` 32 |
| `honk_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5456, `ns_proxy.Tcp.RetransSegs` 1294, `ns_upstream.Tcp.RetransSegs` 31 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 214 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3408, `ns_proxy.Tcp.RetransSegs` 2356, `ns_upstream.Tcp.RetransSegs` 6668, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 247 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1938, `ns_proxy.Tcp.RetransSegs` 1505, `ns_upstream.Tcp.RetransSegs` 6204 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 63 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4822, `ns_proxy.Tcp.RetransSegs` 727, `ns_upstream.Tcp.RetransSegs` 58 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 706, `ns_upstream.Tcp.RetransSegs` 93 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 14285, `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 67 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5995, `ns_proxy.Tcp.RetransSegs` 985, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 176 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7084, `ns_proxy.Tcp.RetransSegs` 2107, `ns_upstream.Tcp.RetransSegs` 3308, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 238 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3713, `ns_proxy.Tcp.RetransSegs` 1643, `ns_upstream.Tcp.RetransSegs` 3820, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5920, `ns_proxy.Tcp.RetransSegs` 908, `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4691, `ns_proxy.Tcp.RetransSegs` 99, `ns_upstream.Tcp.RetransSegs` 43 |
| `honk_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 202 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3201, `ns_proxy.Tcp.RetransSegs` 636, `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5800, `ns_proxy.Tcp.RetransSegs` 240, `ns_upstream.Tcp.RetransSegs` 37 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3597, `ns_proxy.Tcp.RetransSegs` 302, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 6 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4040, `ns_proxy.Tcp.RetransSegs` 777, `ns_upstream.Tcp.RetransSegs` 32 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 194 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3652, `ns_proxy.Tcp.RetransSegs` 163, `ns_upstream.Tcp.RetransSegs` 35 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 922, `ns_upstream.Tcp.RetransSegs` 61 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4217 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 457 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1915 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1038, `ns_upstream.Tcp.RetransSegs` 4 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 35 |
| `honk_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 96 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5771, `ns_proxy.Tcp.RetransSegs` 963, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 8, `ns_upstream.Tcp.RetransSegs` 523 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7425, `ns_proxy.Tcp.RetransSegs` 1836, `ns_upstream.Tcp.RetransSegs` 6484, `ns_upstream.TcpExt.PruneCalled` 11 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 620 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3176, `ns_proxy.Tcp.RetransSegs` 941, `ns_upstream.Tcp.RetransSegs` 7657, `ns_upstream.TcpExt.PruneCalled` 16 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3970, `ns_proxy.Tcp.RetransSegs` 192, `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 788 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1922, `ns_proxy.Tcp.RetransSegs` 55, `ns_upstream.Tcp.RetransSegs` 65 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1233 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3594, `ns_proxy.Tcp.RetransSegs` 622, `ns_upstream.Tcp.RetransSegs` 1084 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 390 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7033, `ns_proxy.Tcp.RetransSegs` 1035, `ns_upstream.Tcp.RetransSegs` 6912, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 422 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3833, `ns_proxy.Tcp.RetransSegs` 1416, `ns_upstream.Tcp.RetransSegs` 6849, `ns_upstream.TcpExt.PruneCalled` 3 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5033, `ns_proxy.Tcp.RetransSegs` 972, `ns_upstream.Tcp.RetransSegs` 14 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 46 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7397, `ns_proxy.Tcp.RetransSegs` 1674, `ns_upstream.Tcp.RetransSegs` 443 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 44 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2638, `ns_proxy.Tcp.RetransSegs` 2948, `ns_upstream.Tcp.RetransSegs` 383 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 601, `ns_upstream.Tcp.RetransSegs` 415 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3452 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6 |
| `singbox_tun_go_tuic` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16, `ns_upstream.Tcp.RetransSegs` 1 |
| `honk_naive` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 123 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 288 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2, `ns_upstream.Tcp.RetransSegs` 55 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 577, `ns_upstream.Tcp.RetransSegs` 25 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1074, `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3560 |
