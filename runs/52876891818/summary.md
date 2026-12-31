> **Honk recipe:** `--no-default-features --features ebpf,jemalloc,clash_api,tailscale,quic,naive_outbound,wireguard,cloudflared,grpc,reality,mcp,acme` (`profile=release`, single-package `honk-box` on both ends)

# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `45.81 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 105.9 | 40.67 | 49.7 | 126.127 | 0.1 | 188960.7 / 2.72 | 29077.2 | 359908.0 / 0.127 | 0.1 | 87000.0 (0.763) | 41.62 |
| `honk_tun_direct` | 37.3 | 39.01 | 93.86 | 50.694 | 156.4 | 125051.4 / 3.45 | 30965.7 | 143672.5 / 0.334 | 107.4 | 66429.4 (0.994) | 65.01 |
| `honk_tun_redirect_direct` | 63.5 | 39.4 | 43.04 | 68.399 | 78.8 | 126888.8 / 2.39 | 22441.8 | 138815.2 / 0.375 | 104.6 | 80070.0 (0.492) | 42.97 |
| `honk_tproxy_direct` | 35.9 | 35.46 | 41.53 | 66.505 | 73.7 | 133420.6 / 2.26 | 23076.8 | 139175.5 / 0.327 | 87.3 | 73364.1 (0.655) | 41.25 |
| `singbox_ebpf_socket_assign_direct` | 146.6 | 65.28 | 114.5 | 68.996 | 81.6 | 122451.9 / 2.8 | 8654.4 | 80186.2 / 0.862 | 156.1 | 37738.6 (1.03) | 104.43 |
| `singbox_tun_go_direct` | 174.2 | 62.22 | 84.38 | 66.006 | 86.8 | 114060.7 / 3.03 | 6621.9 | 94885.7 / 0.725 | 55.9 | 36550.2 (0.763) | 84.38 |
| `singbox_tun_go_pure_direct` | 49.8 | 61.61 | 233.64 | 19.798 | 101.2 | 76696.2 / 2.45 | 8261.8 | 109019.4 / 0.287 | 55.7 | 66836.5 (0.813) | 90.14 |
| `concord_tproxy_direct` | 22.7 | 17.79 | 28.13 | 64.265 | 77.2 | 124036.7 / 2.48 | 11680.2 | 138310.5 / 0.323 | 103.4 | 71100.6 (0.595) | 20.23 |
| `concord_tun_system_direct` | 24.0 | 18.9 | 48.0 | 50.133 | 157.8 | 122243.5 / 3.48 | 20513.7 | 134786.3 / 0.395 | 103.4 | 68310.8 (0.688) | 24.69 |
| `honk_vless_tls` | 105.4 | 45.37 | 61.2 | 29.476 | 135.5 | 88339.3 / 3.35 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 147.3 | 67.17 | 108.33 | 18.506 | 122.6 | 78529.2 / 3.97 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 147.0 | 63.11 | 99.0 | 18.32 | 126.8 | 74394.4 / 4.12 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.8 | 20.89 | 27.13 | 18.408 | 180.3 | 86760.5 / 3.25 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 23.9 | 22.61 | 62.03 | 13.506 | 194.3 | 80332.9 / 3.25 | - | - | - | - | - |
| `honk_vless_vision` | 105.0 | 45.46 | 58.4 | 29.311 | 136.8 | 88099.1 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 148.0 | 66.41 | 113.94 | 17.406 | 136.1 | 76204.0 / 4.06 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 120.5 | 62.69 | 96.94 | 16.65 | 137.0 | 72606.4 / 4.28 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 24.0 | 21.0 | 26.98 | 17.67 | 179.8 | 84487.0 / 3.18 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 24.2 | 22.34 | 60.04 | 13.694 | 195.0 | 78744.9 / 3.35 | - | - | - | - | - |
| `honk_ss_aead` | 88.2 | 43.84 | 54.16 | 29.629 | 137.1 | 85847.8 / 3.3 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 146.2 | 65.67 | 89.34 | 17.789 | 125.9 | 78583.6 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 118.8 | 61.73 | 79.82 | 17.829 | 122.3 | 74677.6 / 4.02 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.8 | 19.03 | 22.25 | 28.0 | 149.3 | 86066.0 / 3.27 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 23.1 | 20.71 | 58.2 | 18.744 | 182.6 | 79414.0 / 3.27 | - | - | - | - | - |
| `honk_ss_2022` | 90.3 | 44.08 | 67.61 | 30.351 | 136.0 | 86112.9 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 132.2 | 66.13 | 89.59 | 20.406 | 125.2 | 78308.0 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 118.4 | 62.18 | 81.15 | 20.183 | 127.2 | 74254.7 / 3.97 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.4 | 19.61 | 23.68 | 32.118 | 140.1 | 86233.8 / 3.27 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 22.9 | 20.8 | 58.26 | 19.196 | 183.4 | 79432.8 / 3.24 | - | - | - | - | - |
| `honk_snell_v6` | 90.6 | 43.51 | 58.68 | 22.838 | 148.4 | 65657.2 / 4.05 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 132.5 | 66.29 | 86.54 | 15.822 | 179.8 | 60508.7 / 5.1 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 132.1 | 62.72 | 77.62 | 15.805 | 179.7 | 58083.8 / 5.31 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.5 | 19.35 | 23.81 | 21.728 | 156.5 | 61510.2 / 4.44 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.3 | 20.6 | 58.88 | 14.961 | 182.3 | 57974.1 / 4.73 | - | - | - | - | - |
| `honk_hy2` | 89.4 | 45.8 | 83.73 | 6.682 | 117.4 | 77463.0 / 3.18 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 135.5 | 69.14 | 112.55 | 3.602 | 127.2 | 69411.6 / 3.65 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 121.4 | 65.38 | 101.8 | 3.71 | 129.9 | 66458.7 / 3.89 | - | - | - | - | - |
| `concord_tproxy_hy2` | 24.7 | 22.07 | 44.25 | 3.629 | 119.1 | 75575.3 / 3.22 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.1 | 22.87 | 78.8 | 3.099 | 129.8 | 67220.8 / 3.51 | - | - | - | - | - |
| `honk_trojan` | 94.6 | 45.82 | 57.18 | 30.0 | 137.1 | 88469.6 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 147.0 | 65.94 | 107.43 | 18.453 | 125.2 | 79110.2 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 120.6 | 62.77 | 104.59 | 18.645 | 126.0 | 74703.5 / 4.11 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.7 | 20.78 | 26.53 | 18.397 | 179.9 | 86911.2 / 3.24 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.9 | 22.05 | 59.27 | 13.541 | 194.5 | 79920.3 / 3.28 | - | - | - | - | - |
| `honk_vmess` | 100.9 | 44.43 | 61.79 | 20.255 | 141.8 | 82387.3 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 134.2 | 65.45 | 108.79 | 16.927 | 116.5 | 76589.4 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 132.4 | 62.2 | 97.21 | 16.506 | 120.3 | 72310.7 / 4.16 | - | - | - | - | - |
| `honk_anytls` | 102.4 | 46.12 | 67.68 | 23.052 | 160.9 | 87425.6 / 3.22 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 147.4 | 65.82 | 94.43 | 18.774 | 143.1 | 72537.3 / 4.23 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 134.3 | 63.22 | 86.58 | 17.966 | 147.0 | 68769.6 / 4.52 | - | - | - | - | - |
| `honk_tuic` | 92.7 | 48.73 | 87.28 | 5.277 | 106.9 | 79585.4 / 3.12 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 134.5 | 68.21 | 109.63 | 3.591 | 127.1 | 68865.1 / 3.72 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 133.9 | 65.58 | 104.05 | 3.594 | 127.8 | 66204.0 / 3.88 | - | - | - | - | - |
| `honk_naive` | 98.1 | 47.23 | 66.05 | 15.571 | 125.9 | 88766.5 / 2.68 | - | - | - | - | - |
| `honk_trusttunnel_h2` | 90.0 | 45.3 | 56.34 | 14.352 | 156.4 | 85294.8 / 3.16 | - | - | - | - | - |
| `honk_trusttunnel_h3` | 91.8 | 47.98 | 129.39 | 4.555 | 69.9 | 75837.9 / 3.52 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 126.13G / 189.0k / 49.7M | 69.00G / 122.5k / 114.5M | 66.01G / 114.1k / 84.4M | 64.27G / 124.0k / 28.1M | 50.13G / 122.2k / 48.0M |
| **VLESS+TLS** | 29.48G / 88.3k / 61.2M | 18.51G / 78.5k / 108.3M | 18.32G / 74.4k / 99.0M | 18.41G / 86.8k / 27.1M | 13.51G / 80.3k / 62.0M |
| **VLESS+Vision** | 29.31G / 88.1k / 58.4M | 17.41G / 76.2k / 113.9M | 16.65G / 72.6k / 96.9M | 17.67G / 84.5k / 27.0M | 13.69G / 78.7k / 60.0M |
| **SS AEAD** | 29.63G / 85.8k / 54.2M | 17.79G / 78.6k / 89.3M | 17.83G / 74.7k / 79.8M | 28.00G / 86.1k / 22.2M | 18.74G / 79.4k / 58.2M |
| **SS-2022** | 30.35G / 86.1k / 67.6M | 20.41G / 78.3k / 89.6M | 20.18G / 74.3k / 81.2M | 32.12G / 86.2k / 23.7M | 19.20G / 79.4k / 58.3M |
| **Snell v6** | 22.84G / 65.7k / 58.7M | 15.82G / 60.5k / 86.5M | 15.80G / 58.1k / 77.6M | 21.73G / 61.5k / 23.8M | 14.96G / 58.0k / 58.9M |
| **Hysteria2** | 6.68G / 77.5k / 83.7M | 3.60G / 69.4k / 112.5M | 3.71G / 66.5k / 101.8M | 3.63G / 75.6k / 44.2M | 3.10G / 67.2k / 78.8M |
| **Trojan+TLS** | 30.00G / 88.5k / 57.2M | 18.45G / 79.1k / 107.4M | 18.64G / 74.7k / 104.6M | 18.40G / 86.9k / 26.5M | 13.54G / 79.9k / 59.3M |
| **VMess** | 20.25G / 82.4k / 61.8M | 16.93G / 76.6k / 108.8M | 16.51G / 72.3k / 97.2M | - | - |
| **AnyTLS** | 23.05G / 87.4k / 67.7M | 18.77G / 72.5k / 94.4M | 17.97G / 68.8k / 86.6M | - | - |
| **TUIC** | 5.28G / 79.6k / 87.3M | 3.59G / 68.9k / 109.6M | 3.59G / 66.2k / 104.0M | - | - |
| **Naive** | 15.57G / 88.8k / 66.0M | - | - | - | - |
| **TrustTunnel H2** | 14.35G / 85.3k / 56.3M | - | - | - | - |
| **TrustTunnel H3** | 4.55G / 75.8k / 129.4M | - | - | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +82.8% (honk better) | +54.3% (honk better) | -56.6% (honk better) |
| Direct (honk eBPF vs honk TUN) | +148.8% (honk better) | +51.1% (honk better) | -47.0% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +3.5% (honk better) | +7.6% (honk better) | +47.6% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -23.2% (sing-box better) | +9.6% (honk better) | +11.2% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +3.6% (honk better) | +11.2% (honk better) | -49.0% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +156.1% (honk better) | +63.0% (honk better) | -59.8% (honk better) |
| Direct (honk TUN vs concord TUN system) | +1.1% (honk better) | +2.3% (honk better) | +95.5% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +91.1% (honk better) | +65.7% (honk better) | -41.1% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +59.3% (honk better) | +12.5% (honk better) | -43.5% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +60.9% (honk better) | +18.7% (honk better) | -38.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +68.4% (honk better) | +15.6% (honk better) | -48.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +76.0% (honk better) | +21.3% (honk better) | -39.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +66.6% (honk better) | +9.2% (honk better) | -39.4% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +66.2% (honk better) | +15.0% (honk better) | -32.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +48.7% (honk better) | +10.0% (honk better) | -24.5% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +50.4% (honk better) | +16.0% (honk better) | -16.7% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +44.3% (honk better) | +8.5% (honk better) | -32.2% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +44.5% (honk better) | +13.0% (honk better) | -24.4% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +85.5% (honk better) | +11.6% (honk better) | -25.6% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +80.1% (honk better) | +16.6% (honk better) | -17.8% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +96.3% (honk better) | +52.3% (honk better) | +76.7% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +151.6% (honk better) | +54.6% (honk better) | +3.5% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +60.1% (honk better) | +1.8% (honk better) | +125.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +118.2% (honk better) | +10.0% (honk better) | -1.3% (honk better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +65.9% (honk better) | +4.3% (honk better) | +116.5% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +114.0% (honk better) | +11.9% (honk better) | -2.7% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +5.8% (honk better) | -0.3% (concord better) | +143.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +58.1% (honk better) | +8.1% (honk better) | -6.9% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -5.5% (concord better) | -0.1% (concord better) | +185.5% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +58.1% (honk better) | +8.4% (honk better) | +16.0% (concord better) |
| Snell v6 (honk eBPF vs concord TProxy) | +5.1% (honk better) | +6.7% (honk better) | +146.5% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +52.7% (honk better) | +13.3% (honk better) | -0.3% (honk better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +84.1% (honk better) | +2.5% (honk better) | +89.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +115.6% (honk better) | +15.2% (honk better) | +6.3% (concord better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Gbps" 0 --> 158
  bar [126.127, 50.694, 68.399, 66.505, 68.996, 66.006, 19.798, 64.265, 50.133, 29.476, 18.506, 18.32, 18.408, 13.506, 29.311, 17.406, 16.65, 17.67, 13.694, 29.629, 17.789, 17.829, 28.0, 18.744, 30.351, 20.406, 20.183, 32.118, 19.196, 22.838, 15.822, 15.805, 21.728, 14.961, 6.682, 3.602, 3.71, 3.629, 3.099, 30.0, 18.453, 18.645, 18.397, 13.541, 20.255, 16.927, 16.506, 23.052, 18.774, 17.966, 5.277, 3.591, 3.594, 15.571, 14.352, 4.555]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "MiB" 0 --> 292
  bar [49.7, 93.86, 43.04, 41.53, 114.5, 84.38, 233.64, 28.13, 48.0, 61.2, 108.33, 99.0, 27.13, 62.03, 58.4, 113.94, 96.94, 26.98, 60.04, 54.16, 89.34, 79.82, 22.25, 58.2, 67.61, 89.59, 81.15, 23.68, 58.26, 58.68, 86.54, 77.62, 23.81, 58.88, 83.73, 112.55, 101.8, 44.25, 78.8, 57.18, 107.43, 104.59, 26.53, 59.27, 61.79, 108.79, 97.21, 67.68, 94.43, 86.58, 87.28, 109.63, 104.05, 66.05, 56.34, 129.39]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic", "honk_naive", "honk_trusttunnel_h2", "honk_trusttunnel_h3"]
  y-axis "Req/sec" 0 --> 226752
  bar [188960.7, 125051.4, 126888.8, 133420.6, 122451.9, 114060.7, 76696.2, 124036.7, 122243.5, 88339.3, 78529.2, 74394.4, 86760.5, 80332.9, 88099.1, 76204.0, 72606.4, 84487.0, 78744.9, 85847.8, 78583.6, 74677.6, 86066.0, 79414.0, 86112.9, 78308.0, 74254.7, 86233.8, 79432.8, 65657.2, 60508.7, 58083.8, 61510.2, 57974.1, 77463.0, 69411.6, 66458.7, 75575.3, 67220.8, 88469.6, 79110.2, 74703.5, 86911.2, 79920.3, 82387.3, 76589.4, 72310.7, 87425.6, 72537.3, 68769.6, 79585.4, 68865.1, 66204.0, 88766.5, 85294.8, 75837.9]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1495 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 656 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1306, `ns_proxy.Tcp.RetransSegs` 20096 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 368, `ns_proxy.Tcp.RetransSegs` 8 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1066, `ns_proxy.Tcp.RetransSegs` 25248, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 791, `ns_proxy.Tcp.RetransSegs` 8369 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1360, `ns_proxy.Tcp.RetransSegs` 16888, `ns_upstream.TcpExt.PruneCalled` 7 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4188 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2177 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1118 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 38253, `ns_proxy.Tcp.RetransSegs` 33059, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 485 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 361, `ns_proxy.Tcp.RetransSegs` 7 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 48 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6130, `ns_proxy.Tcp.RetransSegs` 1338, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 467 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6823, `ns_proxy.Tcp.RetransSegs` 1028, `ns_upstream.Tcp.RetransSegs` 5037, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 625 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3057, `ns_proxy.Tcp.RetransSegs` 1810, `ns_upstream.Tcp.RetransSegs` 7316, `ns_upstream.TcpExt.PruneCalled` 1 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2935, `ns_proxy.Tcp.RetransSegs` 171, `ns_upstream.Tcp.RetransSegs` 60 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3450, `ns_proxy.Tcp.RetransSegs` 65, `ns_upstream.Tcp.RetransSegs` 41 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5705, `ns_proxy.Tcp.RetransSegs` 1345, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 325 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7560, `ns_proxy.Tcp.RetransSegs` 1214, `ns_upstream.Tcp.RetransSegs` 5668, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 325 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2388, `ns_proxy.Tcp.RetransSegs` 2303, `ns_upstream.Tcp.RetransSegs` 4686 |
| `concord_tproxy_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3607, `ns_proxy.Tcp.RetransSegs` 128, `ns_upstream.Tcp.RetransSegs` 56 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 36 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4745, `ns_proxy.Tcp.RetransSegs` 67, `ns_upstream.Tcp.RetransSegs` 19 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 12 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5877, `ns_proxy.Tcp.RetransSegs` 986, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 187 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3529, `ns_proxy.Tcp.RetransSegs` 1128, `ns_upstream.Tcp.RetransSegs` 7394 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 327 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1978, `ns_proxy.Tcp.RetransSegs` 1049, `ns_upstream.Tcp.RetransSegs` 5051, `ns_upstream.TcpExt.PruneCalled` 5 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 83 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4687, `ns_proxy.Tcp.RetransSegs` 717, `ns_upstream.Tcp.RetransSegs` 37 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 58 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 8822, `ns_proxy.Tcp.RetransSegs` 84, `ns_upstream.Tcp.RetransSegs` 82 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5502, `ns_proxy.Tcp.RetransSegs` 1171, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 83 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6961, `ns_proxy.Tcp.RetransSegs` 1340, `ns_upstream.Tcp.RetransSegs` 4905 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 160 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3533, `ns_proxy.Tcp.RetransSegs` 1836, `ns_upstream.Tcp.RetransSegs` 4208 |
| `concord_tproxy_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 14 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6264, `ns_proxy.Tcp.RetransSegs` 1322, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7206, `ns_proxy.Tcp.RetransSegs` 72, `ns_upstream.Tcp.RetransSegs` 27 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4826, `ns_proxy.Tcp.RetransSegs` 940, `ns_upstream.Tcp.RetransSegs` 6 |
| `singbox_ebpf_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 5 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5994, `ns_proxy.Tcp.RetransSegs` 282, `ns_upstream.Tcp.RetransSegs` 60 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 18, `ns_upstream.Tcp.RetransSegs` 1 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3593, `ns_proxy.Tcp.RetransSegs` 260, `ns_upstream.Tcp.RetransSegs` 56 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 6 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4012, `ns_proxy.Tcp.RetransSegs` 783, `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4668, `ns_proxy.Tcp.RetransSegs` 126, `ns_upstream.Tcp.RetransSegs` 35 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 303 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4013 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 19 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 456, `ns_upstream.Tcp.RetransSegs` 23 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3443 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 147, `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_trojan` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1, `ns_upstream.Tcp.RetransSegs` 77 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5902, `ns_proxy.Tcp.RetransSegs` 862, `ns_upstream.Tcp.RetransSegs` 26 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 472 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7263, `ns_proxy.Tcp.RetransSegs` 2251, `ns_upstream.Tcp.RetransSegs` 6291, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 9, `ns_upstream.Tcp.RetransSegs` 469 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3458, `ns_proxy.Tcp.RetransSegs` 2034, `ns_upstream.Tcp.RetransSegs` 6252, `ns_upstream.TcpExt.PruneCalled` 7 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3, `ns_upstream.Tcp.RetransSegs` 1 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3211, `ns_proxy.Tcp.RetransSegs` 177, `ns_upstream.Tcp.RetransSegs` 44 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3548, `ns_proxy.Tcp.RetransSegs` 58, `ns_upstream.Tcp.RetransSegs` 48 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 565 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3155, `ns_proxy.Tcp.RetransSegs` 609, `ns_upstream.Tcp.RetransSegs` 781, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 361 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6426, `ns_proxy.Tcp.RetransSegs` 1013, `ns_upstream.Tcp.RetransSegs` 6933, `ns_upstream.TcpExt.PruneCalled` 19 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 326 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3590, `ns_proxy.Tcp.RetransSegs` 950, `ns_upstream.Tcp.RetransSegs` 6866, `ns_upstream.TcpExt.PruneCalled` 4 |
| `honk_anytls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5002, `ns_proxy.Tcp.RetransSegs` 829, `ns_upstream.Tcp.RetransSegs` 22 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 47 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7148, `ns_proxy.Tcp.RetransSegs` 2206, `ns_upstream.Tcp.RetransSegs` 266 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2786, `ns_proxy.Tcp.RetransSegs` 1494, `ns_upstream.Tcp.RetransSegs` 300 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 143, `ns_upstream.Tcp.RetransSegs` 264 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4267 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 23 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 18 |
| `honk_naive` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 8 |
| `honk_naive` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 267 |
| `honk_trusttunnel_h2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `honk_trusttunnel_h2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 271, `ns_upstream.Tcp.RetransSegs` 23 |
| `honk_trusttunnel_h3` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 809 |
| `honk_trusttunnel_h3` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4491, `ns_upstream.Tcp.RetransSegs` 62 |
