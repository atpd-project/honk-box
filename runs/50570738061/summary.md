# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.20 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 93.3 | 47.45 | 47.64 | 128.468 | 0.1 | 190993.6 / 2.86 | 28407.3 | 57791.8 / 0.805 | 0.1 | 87764.9 (0.844) | 39.97 |
| `honk_tun_direct` | 35.9 | 35.92 | 91.16 | 41.039 | 211.5 | 124693.4 / 2.63 | 32403.7 | 54671.9 / 0.878 | 53.7 | 68351.7 (0.963) | 61.83 |
| `honk_tun_redirect_direct` | 62.8 | 35.61 | 43.51 | 69.181 | 79.8 | 127635.4 / 2.35 | 20064.0 | 55963.8 / 0.869 | 53.3 | 66643.8 (1.002) | 43.51 |
| `honk_tproxy_direct` | 37.6 | 32.38 | 59.88 | 69.556 | 74.4 | 134152.9 / 2.2 | 20019.6 | 54204.0 / 0.835 | 44.2 | 73805.8 (0.569) | 58.78 |
| `singbox_ebpf_socket_assign_direct` | 145.4 | 65.95 | 116.61 | 69.935 | 82.1 | 124563.8 / 2.81 | 7730.6 | 73383.2 / 0.927 | 145.4 | 38319.3 (1.019) | 106.53 |
| `singbox_tun_go_direct` | 160.1 | 62.02 | 87.97 | 66.793 | 86.4 | 115431.7 / 2.91 | 6015.6 | 68313.8 / 1.114 | 47.6 | 36736.8 (0.737) | 87.97 |
| `singbox_tun_go_pure_direct` | 49.4 | 61.47 | 235.6 | 20.267 | 101.2 | 78466.3 / 2.41 | 8783.6 | 64140.2 / 0.997 | 42.4 | 71965.2 (0.741) | 90.7 |
| `concord_tproxy_direct` | 22.8 | 17.94 | 27.47 | 65.586 | 76.2 | 125485.2 / 2.42 | 11974.3 | 54938.4 / 0.872 | 50.3 | 71038.0 (0.619) | 19.57 |
| `concord_tun_system_direct` | 23.7 | 18.95 | 48.12 | 54.852 | 157.9 | 123213.4 / 3.39 | 20729.1 | 55131.3 / 0.897 | 56.3 | 67986.6 (0.7) | 25.04 |
| `honk_vless_tls` | 87.2 | 61.22 | 61.4 | 30.866 | 139.3 | 88331.7 / 3.37 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 147.1 | 66.12 | 107.2 | 19.196 | 124.1 | 80285.9 / 3.91 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 132.0 | 63.12 | 101.45 | 18.985 | 126.1 | 76016.7 / 4.02 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.3 | 20.9 | 27.1 | 19.275 | 182.2 | 88395.7 / 3.16 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.3 | 22.16 | 59.41 | 14.2 | 195.1 | 81591.6 / 3.18 | - | - | - | - | - |
| `honk_vless_vision` | 80.4 | 54.59 | 57.83 | 26.494 | 153.5 | 84459.6 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 147.1 | 66.65 | 114.88 | 18.015 | 136.8 | 78746.4 / 3.94 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 131.9 | 62.99 | 104.23 | 18.344 | 135.2 | 75370.1 / 4.06 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.1 | 20.66 | 27.2 | 19.05 | 180.5 | 86471.0 / 3.16 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.8 | 22.27 | 60.14 | 14.02 | 195.3 | 79759.6 / 3.28 | - | - | - | - | - |
| `honk_ss_aead` | 83.6 | 46.39 | 48.23 | 31.686 | 137.9 | 85577.3 / 3.2 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 145.1 | 65.54 | 88.58 | 18.391 | 123.6 | 80069.2 / 3.75 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 131.7 | 61.08 | 79.57 | 18.925 | 121.7 | 75903.3 / 3.9 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.5 | 19.21 | 22.4 | 29.68 | 150.7 | 86764.4 / 3.23 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 22.5 | 20.68 | 59.04 | 19.742 | 182.1 | 80195.4 / 3.26 | - | - | - | - | - |
| `honk_ss_2022` | 92.5 | 52.08 | 52.38 | 32.654 | 136.7 | 85581.4 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 133.3 | 65.24 | 88.99 | 21.063 | 125.4 | 79721.4 / 3.7 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 131.4 | 62.62 | 80.68 | 20.983 | 127.4 | 75248.2 / 3.97 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 24.2 | 19.34 | 23.56 | 33.692 | 139.0 | 86510.8 / 3.3 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.0 | 20.82 | 58.34 | 19.756 | 183.4 | 79798.7 / 3.29 | - | - | - | - | - |
| `honk_snell_v6` | 86.9 | 56.16 | 66.43 | 23.343 | 149.8 | 65297.4 / 4.05 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 145.7 | 65.63 | 86.76 | 15.997 | 179.1 | 60782.4 / 5.01 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 143.2 | 62.65 | 77.46 | 16.054 | 179.9 | 58392.5 / 5.26 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 22.4 | 19.06 | 23.59 | 22.251 | 156.5 | 61877.9 / 4.48 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.2 | 20.64 | 58.04 | 15.086 | 180.8 | 58230.8 / 4.7 | - | - | - | - | - |
| `honk_hy2` | 86.4 | 47.38 | 77.8 | 6.714 | 117.8 | 79080.0 / 3.09 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 147.4 | 68.64 | 111.37 | 3.677 | 126.9 | 69562.2 / 3.71 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 133.5 | 65.89 | 102.9 | 3.639 | 129.2 | 67292.4 / 3.82 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.0 | 21.95 | 43.96 | 3.642 | 118.7 | 77217.1 / 3.17 | - | - | - | - | - |
| `concord_tun_system_hy2` | 24.3 | 23.09 | 79.4 | 3.266 | 129.8 | 68970.9 / 3.43 | - | - | - | - | - |
| `honk_trojan` | 91.1 | 47.74 | 55.94 | 31.256 | 138.9 | 88397.3 / 3.31 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 133.8 | 66.14 | 110.66 | 18.909 | 124.5 | 79962.3 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 132.4 | 63.42 | 101.18 | 19.3 | 125.4 | 76538.5 / 4.03 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.0 | 20.87 | 26.37 | 19.145 | 182.3 | 88352.5 / 3.19 | - | - | - | - | - |
| `concord_tun_system_trojan` | 23.2 | 22.15 | 59.85 | 14.232 | 194.9 | 81301.4 / 3.18 | - | - | - | - | - |
| `honk_vmess` | 85.0 | 59.99 | 59.99 | 20.944 | 140.2 | 82142.1 / 3.17 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 145.3 | 65.86 | 106.98 | 17.783 | 118.0 | 77945.4 / 3.84 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 117.7 | 62.77 | 94.73 | 17.609 | 120.9 | 74060.5 / 4.01 | - | - | - | - | - |
| `honk_anytls` | 86.8 | 47.79 | 65.09 | 23.847 | 152.5 | 86299.0 / 3.23 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 146.1 | 66.01 | 91.67 | 19.554 | 144.9 | 73613.4 / 4.14 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 118.3 | 63.24 | 84.19 | 19.344 | 147.5 | 70485.4 / 4.38 | - | - | - | - | - |
| `honk_tuic` | 86.0 | 53.52 | 80.4 | 5.682 | 110.0 | 80295.0 / 3.06 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 159.5 | 67.54 | 113.11 | 3.631 | 125.7 | 69895.5 / 3.67 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 132.8 | 64.76 | 100.38 | 3.7 | 128.5 | 67155.9 / 3.85 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 128.47G / 191.0k / 47.6M | 69.94G / 124.6k / 116.6M | 66.79G / 115.4k / 88.0M | 65.59G / 125.5k / 27.5M | 54.85G / 123.2k / 48.1M |
| **VLESS+TLS** | 30.87G / 88.3k / 61.4M | 19.20G / 80.3k / 107.2M | 18.98G / 76.0k / 101.5M | 19.27G / 88.4k / 27.1M | 14.20G / 81.6k / 59.4M |
| **VLESS+Vision** | 26.49G / 84.5k / 57.8M | 18.02G / 78.7k / 114.9M | 18.34G / 75.4k / 104.2M | 19.05G / 86.5k / 27.2M | 14.02G / 79.8k / 60.1M |
| **SS AEAD** | 31.69G / 85.6k / 48.2M | 18.39G / 80.1k / 88.6M | 18.93G / 75.9k / 79.6M | 29.68G / 86.8k / 22.4M | 19.74G / 80.2k / 59.0M |
| **SS-2022** | 32.65G / 85.6k / 52.4M | 21.06G / 79.7k / 89.0M | 20.98G / 75.2k / 80.7M | 33.69G / 86.5k / 23.6M | 19.76G / 79.8k / 58.3M |
| **Snell v6** | 23.34G / 65.3k / 66.4M | 16.00G / 60.8k / 86.8M | 16.05G / 58.4k / 77.5M | 22.25G / 61.9k / 23.6M | 15.09G / 58.2k / 58.0M |
| **Hysteria2** | 6.71G / 79.1k / 77.8M | 3.68G / 69.6k / 111.4M | 3.64G / 67.3k / 102.9M | 3.64G / 77.2k / 44.0M | 3.27G / 69.0k / 79.4M |
| **Trojan+TLS** | 31.26G / 88.4k / 55.9M | 18.91G / 80.0k / 110.7M | 19.30G / 76.5k / 101.2M | 19.14G / 88.4k / 26.4M | 14.23G / 81.3k / 59.9M |
| **VMess** | 20.94G / 82.1k / 60.0M | 17.78G / 77.9k / 107.0M | 17.61G / 74.1k / 94.7M | - | - |
| **AnyTLS** | 23.85G / 86.3k / 65.1M | 19.55G / 73.6k / 91.7M | 19.34G / 70.5k / 84.2M | - | - |
| **TUIC** | 5.68G / 80.3k / 80.4M | 3.63G / 69.9k / 113.1M | 3.70G / 67.2k / 100.4M | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +83.7% (honk better) | +53.3% (honk better) | -59.1% (honk better) |
| Direct (honk eBPF vs honk TUN) | +213.0% (honk better) | +53.2% (honk better) | -47.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | +6.1% (honk better) | +6.9% (honk better) | +118.0% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -38.6% (sing-box better) | +8.0% (honk better) | +3.6% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +3.6% (honk better) | +10.6% (honk better) | -50.5% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +102.5% (honk better) | +58.9% (honk better) | -61.3% (honk better) |
| Direct (honk TUN vs concord TUN system) | -25.2% (concord better) | +1.2% (honk better) | +89.4% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +92.3% (honk better) | +65.5% (honk better) | -45.8% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +60.8% (honk better) | +10.0% (honk better) | -42.7% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +62.6% (honk better) | +16.2% (honk better) | -39.5% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +47.1% (honk better) | +7.3% (honk better) | -49.7% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +44.4% (honk better) | +12.1% (honk better) | -44.5% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +72.3% (honk better) | +6.9% (honk better) | -45.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +67.4% (honk better) | +12.7% (honk better) | -39.4% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +55.0% (honk better) | +7.4% (honk better) | -41.1% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +55.6% (honk better) | +13.7% (honk better) | -35.1% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +45.9% (honk better) | +7.4% (honk better) | -23.4% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +45.4% (honk better) | +11.8% (honk better) | -14.2% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +82.6% (honk better) | +13.7% (honk better) | -30.1% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +84.5% (honk better) | +17.5% (honk better) | -24.4% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +95.9% (honk better) | +52.2% (honk better) | +73.4% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +134.2% (honk better) | +55.0% (honk better) | -1.0% (honk better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +60.1% (honk better) | -0.1% (concord better) | +126.6% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +117.4% (honk better) | +8.3% (honk better) | +3.3% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +39.1% (honk better) | -2.3% (concord better) | +112.6% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +89.0% (honk better) | +5.9% (honk better) | -3.8% (honk better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +6.8% (honk better) | -1.4% (concord better) | +115.3% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +60.5% (honk better) | +6.7% (honk better) | -18.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -3.1% (concord better) | -1.1% (concord better) | +122.3% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +65.3% (honk better) | +7.2% (honk better) | -10.2% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +4.9% (honk better) | +5.5% (honk better) | +181.6% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +54.7% (honk better) | +12.1% (honk better) | +14.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +84.3% (honk better) | +2.4% (honk better) | +77.0% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +105.6% (honk better) | +14.7% (honk better) | -2.0% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Gbps" 0 --> 161
  bar [128.468, 41.039, 69.181, 69.556, 69.935, 66.793, 20.267, 65.586, 54.852, 30.866, 19.196, 18.985, 19.275, 14.2, 26.494, 18.015, 18.344, 19.05, 14.02, 31.686, 18.391, 18.925, 29.68, 19.742, 32.654, 21.063, 20.983, 33.692, 19.756, 23.343, 15.997, 16.054, 22.251, 15.086, 6.714, 3.677, 3.639, 3.642, 3.266, 31.256, 18.909, 19.3, 19.145, 14.232, 20.944, 17.783, 17.609, 23.847, 19.554, 19.344, 5.682, 3.631, 3.7]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "MiB" 0 --> 294
  bar [47.64, 91.16, 43.51, 59.88, 116.61, 87.97, 235.6, 27.47, 48.12, 61.4, 107.2, 101.45, 27.1, 59.41, 57.83, 114.88, 104.23, 27.2, 60.14, 48.23, 88.58, 79.57, 22.4, 59.04, 52.38, 88.99, 80.68, 23.56, 58.34, 66.43, 86.76, 77.46, 23.59, 58.04, 77.8, 111.37, 102.9, 43.96, 79.4, 55.94, 110.66, 101.18, 26.37, 59.85, 59.99, 106.98, 94.73, 65.09, 91.67, 84.19, 80.4, 113.11, 100.38]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Req/sec" 0 --> 229192
  bar [190993.6, 124693.4, 127635.4, 134152.9, 124563.8, 115431.7, 78466.3, 125485.2, 123213.4, 88331.7, 80285.9, 76016.7, 88395.7, 81591.6, 84459.6, 78746.4, 75370.1, 86471.0, 79759.6, 85577.3, 80069.2, 75903.3, 86764.4, 80195.4, 85581.4, 79721.4, 75248.2, 86510.8, 79798.7, 65297.4, 60782.4, 58392.5, 61877.9, 58230.8, 79080.0, 69562.2, 67292.4, 77217.1, 68970.9, 88397.3, 79962.3, 76538.5, 88352.5, 81301.4, 82142.1, 77945.4, 74060.5, 86299.0, 73613.4, 70485.4, 80295.0, 69895.5, 67155.9]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 38 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 39 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3123, `ns_proxy.Tcp.RetransSegs` 11 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1259, `ns_proxy.Tcp.RetransSegs` 26698, `ns_upstream.TcpExt.PruneCalled` 2 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 694 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 848, `ns_proxy.Tcp.RetransSegs` 22280, `ns_upstream.TcpExt.PruneCalled` 6 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 14440, `ns_proxy.Tcp.RetransSegs` 3 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 723, `ns_proxy.Tcp.RetransSegs` 5601 |
| `singbox_tun_go_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1238 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3578, `ns_proxy.Tcp.RetransSegs` 20567, `ns_upstream.TcpExt.PruneCalled` 3, `ns_upstream.TcpExt.RcvPruned` 1, `ns_upstream.TcpExt.TCPRcvQDrop` 1 |
| `singbox_tun_go_pure_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 193 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2325 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 2055 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 950, `ns_proxy.Tcp.RetransSegs` 25586 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 296, `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6716, `ns_proxy.Tcp.RetransSegs` 1621, `ns_upstream.Tcp.RetransSegs` 41 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 506 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5847, `ns_proxy.Tcp.RetransSegs` 2224, `ns_upstream.Tcp.RetransSegs` 7693 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 54, `ns_upstream.Tcp.RetransSegs` 458 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3239, `ns_proxy.Tcp.RetransSegs` 1158, `ns_upstream.Tcp.RetransSegs` 6359, `ns_upstream.TcpExt.PruneCalled` 2 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 18, `ns_upstream.Tcp.RetransSegs` 5 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4243, `ns_proxy.Tcp.RetransSegs` 135, `ns_upstream.Tcp.RetransSegs` 20 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4812, `ns_proxy.Tcp.RetransSegs` 69, `ns_upstream.Tcp.RetransSegs` 18 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 64 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7305, `ns_proxy.Tcp.RetransSegs` 288, `ns_upstream.Tcp.RetransSegs` 73 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 632 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7424, `ns_proxy.Tcp.RetransSegs` 1906, `ns_upstream.Tcp.RetransSegs` 4910 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 316 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2559, `ns_proxy.Tcp.RetransSegs` 1382, `ns_upstream.Tcp.RetransSegs` 6427 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2849, `ns_proxy.Tcp.RetransSegs` 157, `ns_upstream.Tcp.RetransSegs` 12 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3595, `ns_proxy.Tcp.RetransSegs` 62, `ns_upstream.Tcp.RetransSegs` 22 |
| `honk_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 45 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6419, `ns_proxy.Tcp.RetransSegs` 1987, `ns_upstream.Tcp.RetransSegs` 15 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 304 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3291, `ns_proxy.Tcp.RetransSegs` 1165, `ns_upstream.Tcp.RetransSegs` 7646 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 39, `ns_upstream.Tcp.RetransSegs` 231 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2004, `ns_proxy.Tcp.RetransSegs` 876, `ns_upstream.Tcp.RetransSegs` 6863, `ns_upstream.TcpExt.PruneCalled` 5 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 13, `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4856, `ns_proxy.Tcp.RetransSegs` 638, `ns_upstream.Tcp.RetransSegs` 77 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 720, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7300, `ns_proxy.Tcp.RetransSegs` 54, `ns_upstream.Tcp.RetransSegs` 86 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7092, `ns_proxy.Tcp.RetransSegs` 1455, `ns_upstream.Tcp.RetransSegs` 16 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 192 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6566, `ns_proxy.Tcp.RetransSegs` 2008, `ns_upstream.Tcp.RetransSegs` 3927, `ns_upstream.TcpExt.PruneCalled` 4 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 4, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3222, `ns_proxy.Tcp.RetransSegs` 1582, `ns_upstream.Tcp.RetransSegs` 4098, `ns_upstream.TcpExt.PruneCalled` 3 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6252, `ns_proxy.Tcp.RetransSegs` 1136, `ns_upstream.Tcp.RetransSegs` 38 |
| `concord_tun_system_ss_2022` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 142 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5560, `ns_proxy.Tcp.RetransSegs` 77, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4958, `ns_proxy.Tcp.RetransSegs` 858, `ns_upstream.Tcp.RetransSegs` 13 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5927, `ns_proxy.Tcp.RetransSegs` 287, `ns_upstream.Tcp.RetransSegs` 29 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3540, `ns_proxy.Tcp.RetransSegs` 223, `ns_upstream.Tcp.RetransSegs` 54 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4115, `ns_proxy.Tcp.RetransSegs` 800, `ns_upstream.Tcp.RetransSegs` 18 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 19 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5943, `ns_proxy.Tcp.RetransSegs` 128, `ns_upstream.Tcp.RetransSegs` 52 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 353 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5747 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 11 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 468, `ns_upstream.Tcp.RetransSegs` 26 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1814 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1786, `ns_upstream.Tcp.RetransSegs` 30 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 15 |
| `honk_trojan` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 1 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6734, `ns_proxy.Tcp.RetransSegs` 1244, `ns_upstream.Tcp.RetransSegs` 24 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 348 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7072, `ns_proxy.Tcp.RetransSegs` 2119, `ns_upstream.Tcp.RetransSegs` 7612, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 144, `ns_upstream.Tcp.RetransSegs` 541 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2905, `ns_proxy.Tcp.RetransSegs` 1675, `ns_upstream.Tcp.RetransSegs` 6487 |
| `concord_tproxy_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 48 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4904, `ns_proxy.Tcp.RetransSegs` 166, `ns_upstream.Tcp.RetransSegs` 8 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 469 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5103, `ns_proxy.Tcp.RetransSegs` 80, `ns_upstream.Tcp.RetransSegs` 38 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 799 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5523, `ns_proxy.Tcp.RetransSegs` 455, `ns_upstream.Tcp.RetransSegs` 258, `ns_upstream.TcpExt.PruneCalled` 10 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 364 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7415, `ns_proxy.Tcp.RetransSegs` 1197, `ns_upstream.Tcp.RetransSegs` 7665, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 298 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3641, `ns_proxy.Tcp.RetransSegs` 1565, `ns_upstream.Tcp.RetransSegs` 7759 |
| `honk_anytls` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 5 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6765, `ns_proxy.Tcp.RetransSegs` 1148, `ns_upstream.Tcp.RetransSegs` 34 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6901, `ns_proxy.Tcp.RetransSegs` 1446, `ns_upstream.Tcp.RetransSegs` 902 |
| `singbox_tun_go_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2601, `ns_proxy.Tcp.RetransSegs` 1522, `ns_upstream.Tcp.RetransSegs` 542 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 576, `ns_upstream.Tcp.RetransSegs` 357 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5211 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 16 |
