# honk vs sing-box vs concord Benchmark Comparison

- **honk-core binary**: `32.20 MiB` | **sing-box binary**: `87.36 MiB` (`sing-box version testing-ebpf-feea104`) | **concord binary**: `36.00 MiB` (`main-0b9ec3d`)
- **Kernel**: `7.0.0-1018-aws` | **Workload**: `12s` per stage, `128` HTTP conns, `1000` hold conns
- **Upstream Mode**: `dual-end (honk↔honk vs sing-box↔sing-box; snell_v6→honk)`

## Overview Matrix

| Scenario | Cold Start (ms) | Idle RSS (MiB) | Peak HWM (MiB) | TCP 8-stream (Gbps) | TCP CPU% | HTTP KeepAlive (RPS / P99 ms) | HTTP CPS (RPS) | UDP 64B (PPS / P99 ms) | UDP CPU% | DNS QPS (P99 ms) | Post-12s RSS (MiB) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `honk_direct` | 91.5 | 47.48 | 53.42 | 132.742 | 0.1 | 190475.6 / 2.77 | 31224.1 | 59011.7 / 0.794 | 0.2 | 85911.8 (0.795) | 39.98 |
| `honk_tun_direct` | 36.1 | 35.43 | 96.53 | 40.051 | 210.6 | 124316.2 / 2.64 | 31975.1 | 56007.8 / 0.876 | 54.5 | 69878.8 (0.946) | 61.32 |
| `honk_tun_redirect_direct` | 64.2 | 35.63 | 43.84 | 66.448 | 77.1 | 127242.1 / 2.37 | 19518.2 | 57949.8 / 0.877 | 54.4 | 79641.3 (0.5) | 43.81 |
| `honk_tproxy_direct` | 37.9 | 33.02 | 59.48 | 65.967 | 72.1 | 132362.7 / 2.31 | 20412.8 | 55119.3 / 0.821 | 45.1 | 73631.8 (0.68) | 58.57 |
| `singbox_ebpf_socket_assign_direct` | 147.9 | 65.01 | 115.28 | 65.858 | 82.8 | 122454.3 / 2.84 | 7890.5 | 71476.6 / 1.026 | 145.9 | 38550.1 (1.114) | 104.74 |
| `singbox_tun_go_direct` | 174.3 | 62.18 | 88.96 | 65.093 | 84.1 | 114870.5 / 3.06 | 6332.0 | 71025.7 / 1.177 | 49.0 | 36538.3 (0.756) | 88.96 |
| `singbox_tun_go_pure_direct` | 50.4 | 61.07 | 235.25 | 19.917 | 101.3 | 77683.4 / 2.43 | 8731.6 | 65751.1 / 0.983 | 42.8 | 68616.7 (0.832) | 88.95 |
| `concord_tproxy_direct` | 22.6 | 17.69 | 28.26 | 66.134 | 81.1 | 127443.7 / 2.32 | 12126.3 | 56687.5 / 0.858 | 50.8 | 72595.1 (0.584) | 21.09 |
| `concord_tun_system_direct` | 23.2 | 18.76 | 48.07 | 54.587 | 157.8 | 123165.5 / 3.35 | 20909.5 | 57988.1 / 0.871 | 57.9 | 69140.2 (0.647) | 24.7 |
| `honk_vless_tls` | 97.6 | 59.82 | 60.38 | 30.592 | 139.3 | 88119.8 / 3.33 | - | - | - | - | - |
| `singbox_ebpf_vless_tls` | 148.1 | 66.45 | 105.93 | 18.754 | 123.8 | 79228.1 / 3.99 | - | - | - | - | - |
| `singbox_tun_go_vless_tls` | 132.8 | 62.79 | 100.27 | 18.304 | 125.7 | 75355.6 / 4.1 | - | - | - | - | - |
| `concord_tproxy_vless_tls` | 23.2 | 20.79 | 26.78 | 18.571 | 181.5 | 87608.5 / 3.26 | - | - | - | - | - |
| `concord_tun_system_vless_tls` | 24.4 | 22.48 | 59.79 | 13.444 | 194.8 | 81211.9 / 3.26 | - | - | - | - | - |
| `honk_vless_vision` | 85.5 | 51.66 | 63.82 | 25.639 | 153.0 | 83594.8 / 3.34 | - | - | - | - | - |
| `singbox_ebpf_vless_vision` | 134.6 | 66.33 | 116.37 | 18.019 | 137.0 | 78293.6 / 3.94 | - | - | - | - | - |
| `singbox_tun_go_vless_vision` | 133.7 | 62.87 | 100.05 | 17.512 | 137.9 | 74357.4 / 4.11 | - | - | - | - | - |
| `concord_tproxy_vless_vision` | 23.5 | 21.07 | 26.46 | 18.186 | 180.7 | 84017.9 / 3.49 | - | - | - | - | - |
| `concord_tun_system_vless_vision` | 23.9 | 22.22 | 60.0 | 13.242 | 193.6 | 78080.6 / 3.67 | - | - | - | - | - |
| `honk_ss_aead` | 84.8 | 44.95 | 52.04 | 30.198 | 138.2 | 84087.4 / 3.49 | - | - | - | - | - |
| `singbox_ebpf_ss_aead` | 133.1 | 65.94 | 90.59 | 17.776 | 125.1 | 78398.6 / 3.86 | - | - | - | - | - |
| `singbox_tun_go_ss_aead` | 133.1 | 62.98 | 80.38 | 17.289 | 121.9 | 74648.1 / 4.0 | - | - | - | - | - |
| `concord_tproxy_ss_aead` | 22.9 | 19.22 | 22.27 | 27.817 | 149.5 | 85973.5 / 3.26 | - | - | - | - | - |
| `concord_tun_system_ss_aead` | 22.9 | 20.84 | 58.26 | 18.332 | 184.0 | 79553.1 / 3.25 | - | - | - | - | - |
| `honk_ss_2022` | 86.4 | 51.7 | 55.0 | 30.808 | 137.4 | 84777.0 / 3.24 | - | - | - | - | - |
| `singbox_ebpf_ss_2022` | 148.1 | 65.84 | 89.72 | 19.912 | 124.2 | 78671.2 / 3.77 | - | - | - | - | - |
| `singbox_tun_go_ss_2022` | 145.8 | 61.66 | 79.15 | 19.645 | 125.0 | 74011.2 / 4.05 | - | - | - | - | - |
| `concord_tproxy_ss_2022` | 22.7 | 19.25 | 23.46 | 31.329 | 139.1 | 85393.6 / 3.28 | - | - | - | - | - |
| `concord_tun_system_ss_2022` | 23.6 | 20.75 | 58.39 | 18.413 | 183.5 | 79411.4 / 3.3 | - | - | - | - | - |
| `honk_snell_v6` | 84.8 | 53.12 | 59.31 | 21.924 | 147.7 | 64028.4 / 4.19 | - | - | - | - | - |
| `singbox_ebpf_snell_v6` | 147.4 | 66.22 | 86.9 | 15.661 | 178.1 | 59862.8 / 5.06 | - | - | - | - | - |
| `singbox_tun_go_snell_v6` | 146.5 | 62.39 | 77.32 | 15.185 | 177.4 | 56885.0 / 5.45 | - | - | - | - | - |
| `concord_tproxy_snell_v6` | 23.5 | 19.27 | 23.62 | 20.153 | 154.6 | 60113.8 / 4.52 | - | - | - | - | - |
| `concord_tun_system_snell_v6` | 23.5 | 20.48 | 57.84 | 14.101 | 181.2 | 57568.7 / 4.82 | - | - | - | - | - |
| `honk_hy2` | 85.1 | 53.36 | 78.2 | 6.065 | 118.1 | 77046.6 / 3.21 | - | - | - | - | - |
| `singbox_ebpf_hy2` | 151.5 | 69.25 | 114.97 | 3.643 | 128.0 | 68963.2 / 3.78 | - | - | - | - | - |
| `singbox_tun_go_hy2` | 134.8 | 66.15 | 99.67 | 3.697 | 128.5 | 66358.6 / 3.9 | - | - | - | - | - |
| `concord_tproxy_hy2` | 25.0 | 22.07 | 43.64 | 3.483 | 118.8 | 77402.0 / 3.19 | - | - | - | - | - |
| `concord_tun_system_hy2` | 25.4 | 23.09 | 79.22 | 3.049 | 130.2 | 68177.6 / 3.48 | - | - | - | - | - |
| `honk_trojan` | 100.5 | 58.73 | 61.83 | 29.459 | 137.8 | 87718.6 / 3.29 | - | - | - | - | - |
| `singbox_ebpf_trojan` | 135.3 | 66.15 | 107.51 | 18.17 | 123.6 | 79251.4 / 3.92 | - | - | - | - | - |
| `singbox_tun_go_trojan` | 134.3 | 63.42 | 100.61 | 17.841 | 124.4 | 75423.2 / 4.19 | - | - | - | - | - |
| `concord_tproxy_trojan` | 23.8 | 21.11 | 27.09 | 17.806 | 180.7 | 86854.6 / 3.26 | - | - | - | - | - |
| `concord_tun_system_trojan` | 25.4 | 22.11 | 59.38 | 13.322 | 194.5 | 80309.1 / 3.25 | - | - | - | - | - |
| `honk_vmess` | 99.0 | 55.09 | 64.46 | 19.686 | 142.8 | 80788.9 / 3.27 | - | - | - | - | - |
| `singbox_ebpf_vmess` | 148.7 | 65.71 | 112.22 | 16.818 | 117.0 | 76466.1 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_vmess` | 133.6 | 61.68 | 97.52 | 15.826 | 120.1 | 72984.9 / 4.12 | - | - | - | - | - |
| `honk_anytls` | 83.2 | 48.34 | 60.31 | 22.182 | 154.0 | 85655.6 / 3.26 | - | - | - | - | - |
| `singbox_ebpf_anytls` | 148.1 | 66.35 | 95.52 | 18.831 | 142.3 | 72079.0 / 4.37 | - | - | - | - | - |
| `singbox_tun_go_anytls` | 133.1 | 62.97 | 83.09 | 17.461 | 144.9 | 68765.3 / 4.57 | - | - | - | - | - |
| `honk_tuic` | 98.7 | 46.55 | 75.54 | 5.478 | 110.6 | 79269.4 / 3.2 | - | - | - | - | - |
| `singbox_ebpf_tuic` | 148.1 | 67.65 | 110.41 | 3.684 | 128.2 | 68157.3 / 3.93 | - | - | - | - | - |
| `singbox_tun_go_tuic` | 147.4 | 64.65 | 102.11 | 3.578 | 125.5 | 65352.1 / 4.02 | - | - | - | - | - |

## Protocol Summary (`TCP 8s / HTTP RPS / Peak HWM`)

| Protocol | `honk` eBPF | `sing-box` eBPF | `sing-box` TUN Go | `concord` TProxy | `concord` TUN sys |
|---|---:|---:|---:|---:|---:|
| **Direct** | 132.74G / 190.5k / 53.4M | 65.86G / 122.5k / 115.3M | 65.09G / 114.9k / 89.0M | 66.13G / 127.4k / 28.3M | 54.59G / 123.2k / 48.1M |
| **VLESS+TLS** | 30.59G / 88.1k / 60.4M | 18.75G / 79.2k / 105.9M | 18.30G / 75.4k / 100.3M | 18.57G / 87.6k / 26.8M | 13.44G / 81.2k / 59.8M |
| **VLESS+Vision** | 25.64G / 83.6k / 63.8M | 18.02G / 78.3k / 116.4M | 17.51G / 74.4k / 100.0M | 18.19G / 84.0k / 26.5M | 13.24G / 78.1k / 60.0M |
| **SS AEAD** | 30.20G / 84.1k / 52.0M | 17.78G / 78.4k / 90.6M | 17.29G / 74.6k / 80.4M | 27.82G / 86.0k / 22.3M | 18.33G / 79.6k / 58.3M |
| **SS-2022** | 30.81G / 84.8k / 55.0M | 19.91G / 78.7k / 89.7M | 19.64G / 74.0k / 79.2M | 31.33G / 85.4k / 23.5M | 18.41G / 79.4k / 58.4M |
| **Snell v6** | 21.92G / 64.0k / 59.3M | 15.66G / 59.9k / 86.9M | 15.19G / 56.9k / 77.3M | 20.15G / 60.1k / 23.6M | 14.10G / 57.6k / 57.8M |
| **Hysteria2** | 6.07G / 77.0k / 78.2M | 3.64G / 69.0k / 115.0M | 3.70G / 66.4k / 99.7M | 3.48G / 77.4k / 43.6M | 3.05G / 68.2k / 79.2M |
| **Trojan+TLS** | 29.46G / 87.7k / 61.8M | 18.17G / 79.3k / 107.5M | 17.84G / 75.4k / 100.6M | 17.81G / 86.9k / 27.1M | 13.32G / 80.3k / 59.4M |
| **VMess** | 19.69G / 80.8k / 64.5M | 16.82G / 76.5k / 112.2M | 15.83G / 73.0k / 97.5M | - | - |
| **AnyTLS** | 22.18G / 85.7k / 60.3M | 18.83G / 72.1k / 95.5M | 17.46G / 68.8k / 83.1M | - | - |
| **TUIC** | 5.48G / 79.3k / 75.5M | 3.68G / 68.2k / 110.4M | 3.58G / 65.4k / 102.1M | - | - |

## Pairwise Delta (`honk` vs `sing-box`)

| Comparison | TCP 8-stream Δ | HTTP RPS Δ | Peak HWM Δ |
|---|---:|---:|---:|
| Direct (honk eBPF vs sing-box eBPF socket_assign) | +101.6% (honk better) | +55.5% (honk better) | -53.7% (honk better) |
| Direct (honk eBPF vs honk TUN) | +231.4% (honk better) | +53.2% (honk better) | -44.7% (honk better) |
| Direct (honk TProxy vs concord TProxy) | -0.3% (concord better) | +3.9% (honk better) | +110.5% (concord better) |
| Direct (honk TUN vs sing-box TUN Go stack) | -38.5% (sing-box better) | +8.2% (honk better) | +8.5% (sing-box better) |
| Direct (honk TUN+redirect vs sing-box TUN Go stack) | +2.1% (honk better) | +10.8% (honk better) | -50.7% (honk better) |
| Direct (honk TUN vs sing-box TUN Go pure) | +101.1% (honk better) | +60.0% (honk better) | -59.0% (honk better) |
| Direct (honk TUN vs concord TUN system) | -26.6% (concord better) | +0.9% (honk better) | +100.8% (concord better) |
| Direct (honk eBPF vs sing-box TUN Go stack) | +103.9% (honk better) | +65.8% (honk better) | -40.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box eBPF) | +63.1% (honk better) | +11.2% (honk better) | -43.0% (honk better) |
| VLESS+TLS (honk eBPF vs sing-box TUN Go stack) | +67.1% (honk better) | +16.9% (honk better) | -39.8% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box eBPF) | +42.3% (honk better) | +6.8% (honk better) | -45.2% (honk better) |
| VLESS+Vision (honk eBPF vs sing-box TUN Go stack) | +46.4% (honk better) | +12.4% (honk better) | -36.2% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box eBPF) | +69.9% (honk better) | +7.3% (honk better) | -42.6% (honk better) |
| Shadowsocks AEAD (honk eBPF vs sing-box TUN Go stack) | +74.7% (honk better) | +12.6% (honk better) | -35.3% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box eBPF) | +54.7% (honk better) | +7.8% (honk better) | -38.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs sing-box TUN Go stack) | +56.8% (honk better) | +14.5% (honk better) | -30.5% (honk better) |
| Snell v6 (honk eBPF vs sing-box eBPF) | +40.0% (honk better) | +7.0% (honk better) | -31.7% (honk better) |
| Snell v6 (honk eBPF vs sing-box TUN Go stack) | +44.4% (honk better) | +12.6% (honk better) | -23.3% (honk better) |
| Hysteria2 (honk eBPF vs sing-box eBPF) | +66.5% (honk better) | +11.7% (honk better) | -32.0% (honk better) |
| Hysteria2 (honk eBPF vs sing-box TUN Go stack) | +64.1% (honk better) | +16.1% (honk better) | -21.5% (honk better) |
| Direct (honk eBPF vs concord TProxy) | +100.7% (honk better) | +49.5% (honk better) | +89.0% (concord better) |
| Direct (honk eBPF vs concord TUN system) | +143.2% (honk better) | +54.7% (honk better) | +11.1% (concord better) |
| VLESS+TLS (honk eBPF vs concord TProxy) | +64.7% (honk better) | +0.6% (honk better) | +125.5% (concord better) |
| VLESS+TLS (honk eBPF vs concord TUN system) | +127.6% (honk better) | +8.5% (honk better) | +1.0% (concord better) |
| VLESS+Vision (honk eBPF vs concord TProxy) | +41.0% (honk better) | -0.5% (concord better) | +141.2% (concord better) |
| VLESS+Vision (honk eBPF vs concord TUN system) | +93.6% (honk better) | +7.1% (honk better) | +6.4% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TProxy) | +8.6% (honk better) | -2.2% (concord better) | +133.7% (concord better) |
| Shadowsocks AEAD (honk eBPF vs concord TUN system) | +64.7% (honk better) | +5.7% (honk better) | -10.7% (honk better) |
| Shadowsocks 2022 (honk eBPF vs concord TProxy) | -1.7% (concord better) | -0.7% (concord better) | +134.4% (concord better) |
| Shadowsocks 2022 (honk eBPF vs concord TUN system) | +67.3% (honk better) | +6.8% (honk better) | -5.8% (honk better) |
| Snell v6 (honk eBPF vs concord TProxy) | +8.8% (honk better) | +6.5% (honk better) | +151.1% (concord better) |
| Snell v6 (honk eBPF vs concord TUN system) | +55.5% (honk better) | +11.2% (honk better) | +2.5% (concord better) |
| Hysteria2 (honk eBPF vs concord TProxy) | +74.1% (honk better) | -0.5% (concord better) | +79.2% (concord better) |
| Hysteria2 (honk eBPF vs concord TUN system) | +98.9% (honk better) | +13.0% (honk better) | -1.3% (honk better) |

## Visual Charts

```mermaid
xychart-beta horizontal
  title "8-Stream TCP Throughput (Gbps, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Gbps" 0 --> 166
  bar [132.742, 40.051, 66.448, 65.967, 65.858, 65.093, 19.917, 66.134, 54.587, 30.592, 18.754, 18.304, 18.571, 13.444, 25.639, 18.019, 17.512, 18.186, 13.242, 30.198, 17.776, 17.289, 27.817, 18.332, 30.808, 19.912, 19.645, 31.329, 18.413, 21.924, 15.661, 15.185, 20.153, 14.101, 6.065, 3.643, 3.697, 3.483, 3.049, 29.459, 18.17, 17.841, 17.806, 13.322, 19.686, 16.818, 15.826, 22.182, 18.831, 17.461, 5.478, 3.684, 3.578]
```

```mermaid
xychart-beta horizontal
  title "Peak Physical Memory VmHWM (MiB, lower is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "MiB" 0 --> 294
  bar [53.42, 96.53, 43.84, 59.48, 115.28, 88.96, 235.25, 28.26, 48.07, 60.38, 105.93, 100.27, 26.78, 59.79, 63.82, 116.37, 100.05, 26.46, 60.0, 52.04, 90.59, 80.38, 22.27, 58.26, 55.0, 89.72, 79.15, 23.46, 58.39, 59.31, 86.9, 77.32, 23.62, 57.84, 78.2, 114.97, 99.67, 43.64, 79.22, 61.83, 107.51, 100.61, 27.09, 59.38, 64.46, 112.22, 97.52, 60.31, 95.52, 83.09, 75.54, 110.41, 102.11]
```

```mermaid
xychart-beta horizontal
  title "HTTP Keep-Alive Throughput (Req/sec, higher is better)"
  x-axis ["honk direct", "honk tun direct", "honk tun+redir", "honk tp direct", "sb sock direct", "sb tun direct", "sb tun pure", "concord tp direct", "concord tun direct", "honk vless", "sb ebpf vless", "sb tun vless", "concord tp vless", "concord tun vless", "honk vision", "sb ebpf vision", "sb tun vision", "concord tp vision", "concord tun vision", "honk ss", "sb ebpf ss", "sb tun ss", "concord tp ss", "concord tun ss", "honk ss2022", "sb ebpf ss2022", "sb tun ss2022", "concord tp ss2022", "concord tun ss2022", "honk snell6", "sb ebpf snell6", "sb tun snell6", "concord tp snell6", "concord tun snell6", "honk hy2", "sb ebpf hy2", "sb tun hy2", "concord tp hy2", "concord tun hy2", "honk_trojan", "singbox_ebpf_trojan", "singbox_tun_go_trojan", "concord_tproxy_trojan", "concord_tun_system_trojan", "honk_vmess", "singbox_ebpf_vmess", "singbox_tun_go_vmess", "honk_anytls", "singbox_ebpf_anytls", "singbox_tun_go_anytls", "honk_tuic", "singbox_ebpf_tuic", "singbox_tun_go_tuic"]
  y-axis "Req/sec" 0 --> 228570
  bar [190475.6, 124316.2, 127242.1, 132362.7, 122454.3, 114870.5, 77683.4, 127443.7, 123165.5, 88119.8, 79228.1, 75355.6, 87608.5, 81211.9, 83594.8, 78293.6, 74357.4, 84017.9, 78080.6, 84087.4, 78398.6, 74648.1, 85973.5, 79553.1, 84777.0, 78671.2, 74011.2, 85393.6, 79411.4, 64028.4, 59862.8, 56885.0, 60113.8, 57568.7, 77046.6, 68963.2, 66358.6, 77402.0, 68177.6, 87718.6, 79251.4, 75423.2, 86854.6, 80309.1, 80788.9, 76466.1, 72984.9, 85655.6, 72079.0, 68765.3, 79269.4, 68157.3, 65352.1]
```

## Kernel Drop Counters (delta per iperf run)

| Scenario | Test | Non-zero counters |
|---|---|---|
| `honk_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6881 |
| `honk_tun_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1641 |
| `honk_tun_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4750, `ns_proxy.Tcp.RetransSegs` 12 |
| `honk_tun_redirect_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 46 |
| `honk_tun_redirect_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1207, `ns_proxy.Tcp.RetransSegs` 33600 |
| `honk_tproxy_direct` | `tcp_1stream` | `ns_proxy.Tcp.RetransSegs` 47 |
| `honk_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 952, `ns_proxy.Tcp.RetransSegs` 40398, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_ebpf_socket_assign_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 3253 |
| `singbox_ebpf_socket_assign_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 42884, `ns_proxy.Tcp.RetransSegs` 3201 |
| `singbox_tun_go_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 884, `ns_proxy.Tcp.RetransSegs` 28812, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_pure_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1419 |
| `concord_tproxy_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 488, `ns_proxy.Tcp.RetransSegs` 483 |
| `concord_tproxy_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 10509, `ns_proxy.Tcp.RetransSegs` 14511, `ns_upstream.TcpExt.PruneCalled` 11 |
| `concord_tun_system_direct` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1106 |
| `concord_tun_system_direct` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2, `ns_proxy.Tcp.RetransSegs` 2 |
| `honk_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 64 |
| `honk_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6613, `ns_proxy.Tcp.RetransSegs` 1362, `ns_upstream.Tcp.RetransSegs` 43 |
| `singbox_ebpf_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 207, `ns_upstream.TcpExt.PruneCalled` 12 |
| `singbox_ebpf_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6817, `ns_proxy.Tcp.RetransSegs` 1296, `ns_upstream.Tcp.RetransSegs` 7015, `ns_upstream.TcpExt.PruneCalled` 5 |
| `singbox_tun_go_vless_tls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 565 |
| `singbox_tun_go_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3029, `ns_proxy.Tcp.RetransSegs` 1785, `ns_upstream.Tcp.RetransSegs` 5467, `ns_upstream.TcpExt.PruneCalled` 21 |
| `concord_tproxy_vless_tls` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1 |
| `concord_tproxy_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4219, `ns_proxy.Tcp.RetransSegs` 157, `ns_upstream.Tcp.RetransSegs` 61 |
| `concord_tun_system_vless_tls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3719, `ns_proxy.Tcp.RetransSegs` 64, `ns_upstream.Tcp.RetransSegs` 24 |
| `honk_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 20 |
| `honk_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7461, `ns_proxy.Tcp.RetransSegs` 473, `ns_upstream.Tcp.RetransSegs` 74 |
| `singbox_ebpf_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 404 |
| `singbox_ebpf_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7584, `ns_proxy.Tcp.RetransSegs` 2575, `ns_upstream.Tcp.RetransSegs` 7047 |
| `singbox_tun_go_vless_vision` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 433 |
| `singbox_tun_go_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2860, `ns_proxy.Tcp.RetransSegs` 2091, `ns_upstream.Tcp.RetransSegs` 6349 |
| `concord_tproxy_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3434, `ns_proxy.Tcp.RetransSegs` 199, `ns_upstream.Tcp.RetransSegs` 25 |
| `concord_tun_system_vless_vision` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 210 |
| `concord_tun_system_vless_vision` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2709, `ns_proxy.Tcp.RetransSegs` 75, `ns_upstream.Tcp.RetransSegs` 49 |
| `honk_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7139, `ns_proxy.Tcp.RetransSegs` 1793, `ns_upstream.Tcp.RetransSegs` 28 |
| `singbox_ebpf_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 170 |
| `singbox_ebpf_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3404, `ns_proxy.Tcp.RetransSegs` 1464, `ns_upstream.Tcp.RetransSegs` 5957 |
| `singbox_tun_go_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 234 |
| `singbox_tun_go_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1935, `ns_proxy.Tcp.RetransSegs` 1249, `ns_upstream.Tcp.RetransSegs` 6200 |
| `concord_tproxy_ss_aead` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 50 |
| `concord_tproxy_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5091, `ns_proxy.Tcp.RetransSegs` 731, `ns_upstream.Tcp.RetransSegs` 32 |
| `concord_tun_system_ss_aead` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 1397, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tun_system_ss_aead` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6880, `ns_proxy.Tcp.RetransSegs` 49, `ns_upstream.Tcp.RetransSegs` 51 |
| `honk_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6925, `ns_proxy.Tcp.RetransSegs` 1580, `ns_upstream.Tcp.RetransSegs` 25 |
| `singbox_ebpf_ss_2022` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 190 |
| `singbox_ebpf_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6796, `ns_proxy.Tcp.RetransSegs` 1426, `ns_upstream.Tcp.RetransSegs` 2666, `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_2022` | `tcp_1stream` | `ns_upstream.TcpExt.PruneCalled` 3 |
| `singbox_tun_go_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3641, `ns_proxy.Tcp.RetransSegs` 1191, `ns_upstream.Tcp.RetransSegs` 3416 |
| `concord_tproxy_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6903, `ns_proxy.Tcp.RetransSegs` 1248, `ns_upstream.Tcp.RetransSegs` 27 |
| `concord_tun_system_ss_2022` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4933, `ns_proxy.Tcp.RetransSegs` 79, `ns_upstream.Tcp.RetransSegs` 37 |
| `honk_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5961, `ns_proxy.Tcp.RetransSegs` 667, `ns_upstream.Tcp.RetransSegs` 11 |
| `singbox_ebpf_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6106, `ns_proxy.Tcp.RetransSegs` 254, `ns_upstream.Tcp.RetransSegs` 63 |
| `singbox_tun_go_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 12, `ns_upstream.Tcp.RetransSegs` 2 |
| `singbox_tun_go_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3374, `ns_proxy.Tcp.RetransSegs` 292, `ns_upstream.Tcp.RetransSegs` 40 |
| `concord_tproxy_snell_v6` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 4, `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tproxy_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5548, `ns_proxy.Tcp.RetransSegs` 806, `ns_upstream.Tcp.RetransSegs` 13 |
| `concord_tun_system_snell_v6` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_snell_v6` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2053, `ns_proxy.Tcp.RetransSegs` 126, `ns_upstream.Tcp.RetransSegs` 33 |
| `honk_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 357, `ns_upstream.Tcp.RetransSegs` 7 |
| `honk_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5413 |
| `singbox_ebpf_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3 |
| `concord_tproxy_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 486, `ns_upstream.Tcp.RetransSegs` 25 |
| `concord_tproxy_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 1825 |
| `concord_tun_system_hy2` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 127, `ns_upstream.Tcp.RetransSegs` 7 |
| `concord_tun_system_hy2` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 13 |
| `honk_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 2 |
| `honk_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6383, `ns_proxy.Tcp.RetransSegs` 737, `ns_upstream.Tcp.RetransSegs` 32, `ns_upstream.TcpExt.PruneCalled` 1 |
| `singbox_ebpf_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 290 |
| `singbox_ebpf_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6886, `ns_proxy.Tcp.RetransSegs` 1795, `ns_upstream.Tcp.RetransSegs` 5683, `ns_upstream.TcpExt.PruneCalled` 18 |
| `singbox_tun_go_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 507 |
| `singbox_tun_go_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3180, `ns_proxy.Tcp.RetransSegs` 1290, `ns_upstream.Tcp.RetransSegs` 5978 |
| `concord_tproxy_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 4199, `ns_proxy.Tcp.RetransSegs` 184, `ns_upstream.Tcp.RetransSegs` 15 |
| `concord_tun_system_trojan` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 3 |
| `concord_tun_system_trojan` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3523, `ns_proxy.Tcp.RetransSegs` 65, `ns_upstream.Tcp.RetransSegs` 11 |
| `honk_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 1213 |
| `honk_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5699, `ns_proxy.Tcp.RetransSegs` 485, `ns_upstream.Tcp.RetransSegs` 233 |
| `singbox_ebpf_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 339 |
| `singbox_ebpf_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7135, `ns_proxy.Tcp.RetransSegs` 898, `ns_upstream.Tcp.RetransSegs` 6658, `ns_upstream.TcpExt.PruneCalled` 2 |
| `singbox_tun_go_vmess` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 389 |
| `singbox_tun_go_vmess` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 3443, `ns_proxy.Tcp.RetransSegs` 1059, `ns_upstream.Tcp.RetransSegs` 5904, `ns_upstream.TcpExt.PruneCalled` 15 |
| `honk_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 6705, `ns_proxy.Tcp.RetransSegs` 838, `ns_upstream.Tcp.RetransSegs` 84 |
| `singbox_ebpf_anytls` | `tcp_1stream` | `ns_upstream.Tcp.RetransSegs` 18 |
| `singbox_ebpf_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 7222, `ns_proxy.Tcp.RetransSegs` 2200, `ns_upstream.Tcp.RetransSegs` 243 |
| `singbox_tun_go_anytls` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 2723, `ns_proxy.Tcp.RetransSegs` 1805, `ns_upstream.Tcp.RetransSegs` 179 |
| `honk_tuic` | `tcp_1stream` | `ns_client.Tcp.RetransSegs` 555, `ns_upstream.Tcp.RetransSegs` 477 |
| `honk_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 5501 |
| `singbox_ebpf_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 9 |
| `singbox_tun_go_tuic` | `tcp_8stream` | `ns_client.Tcp.RetransSegs` 26 |
